//! Sesión de reproducción: estado, errores y lo que se cuenta a la interfaz.
//!
//! Si un canal falla, se comprueba el enlace para explicar el motivo
//! concreto (servidor caído, acceso rechazado, suscripción caducada...) en el
//! propio reproductor.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::model::StreamHeaders;
use crate::vlc::{self, State};
use crate::{net, tr};

/// Tiempo máximo esperando la primera imagen antes de dar el canal por caído.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(25);

/// Lo que se va a reproducir.
#[derive(Clone, Debug)]
pub struct Media {
    pub title: String,
    pub live: bool,
    /// Elemento de la biblioteca (para zapear y marcar el que suena).
    pub item_id: Option<String>,
    pub url: String,
    pub headers: StreamHeaders,
    /// Empezar en este punto (milisegundos), para seguir por donde se dejó.
    pub start_ms: Option<i64>,
}

enum Phase {
    Connecting,
    Playing,
    Ended,
    Failed { message: String, checking: bool },
}

/// Estado que se envía a la interfaz con el evento `player`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// `connecting`, `playing`, `ended` o `failed`.
    pub phase: &'static str,
    pub message: Option<String>,
    /// En `failed`: todavía se está comprobando el enlace.
    pub checking: bool,
    pub time: i64,
    pub length: i64,
    pub seekable: bool,
    pub paused: bool,
    pub buffering: bool,
    pub item_id: Option<String>,
    /// Subtítulos del vídeo y el elegido (-1: desactivados).
    pub subtitles: Vec<vlc::Track>,
    pub subtitle: i32,
    /// Pistas de audio (idiomas) y la que suena.
    pub audio_tracks: Vec<vlc::Track>,
    pub audio_track: i32,
}

pub struct Session {
    pub media: Media,
    engine: &'static vlc::Engine,
    user_agent: String,
    hwnd: isize,
    player: Option<vlc::Player>,
    /// Reproductor pedido al hilo de VLC que aún no ha llegado.
    pending: Option<Receiver<Result<vlc::Player, String>>>,
    /// Se marca al cambiar de canal o reintentar: si el reproductor pedido
    /// aún no se ha creado, ya no se crea.
    cancelled: Arc<AtomicBool>,
    phase: Phase,
    started: Instant,
    probe: Option<Receiver<String>>,
    paused: bool,
    volume_applied: bool,
    /// Último salto pedido: los saltos seguidos se suman a este y no a la
    /// posición, que tarda un momento en ponerse al día.
    last_seek: Option<(Instant, i64)>,
}

/// Un único hilo crea y suelta los reproductores, de uno en uno y en orden.
///
/// VLC no deja que dos reproductores dibujen en la misma ventana: si al
/// cambiar de canal el anterior aún no se ha soltado cuando el nuevo saca la
/// primera imagen, el nuevo abre una ventana suya («VLC (Direct3D11
/// output)») fuera de la app, y no se puede cerrar. En orden, el anterior
/// siempre está suelto antes de que empiece el siguiente. Y como el trabajo
/// se hace aquí, la interfaz no espera aunque VLC tarde en cerrar una
/// conexión que no responde.
fn vlc_thread() -> &'static Sender<Box<dyn FnOnce() + Send>> {
    static JOBS: OnceLock<Sender<Box<dyn FnOnce() + Send>>> = OnceLock::new();
    JOBS.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        std::thread::Builder::new()
            .name("vlc".into())
            .spawn(move || {
                for job in rx {
                    job();
                }
            })
            .expect("no se pudo crear el hilo de VLC");
        tx
    })
}

/// Para y libera un reproductor sin bloquear a quien llama.
pub fn release(player: vlc::Player) {
    // El hilo vive lo que la app: el envío no falla.
    let _ = vlc_thread().send(Box::new(move || drop(player)));
}

impl Session {
    pub fn new(
        engine: &'static vlc::Engine,
        media: Media,
        user_agent: &str,
        hwnd: *mut c_void,
    ) -> Self {
        let mut s = Self {
            media,
            engine,
            user_agent: user_agent.to_owned(),
            hwnd: hwnd as isize,
            player: None,
            pending: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            phase: Phase::Connecting,
            started: Instant::now(),
            probe: None,
            paused: false,
            volume_applied: false,
            last_seek: None,
        };
        s.start();
        s
    }

    fn user_agent(&self) -> String {
        self.media
            .headers
            .user_agent
            .clone()
            .unwrap_or_else(|| self.user_agent.clone())
    }

    fn start(&mut self) {
        let ua = self.user_agent();
        let mut options = Vec::new();
        if !ua.trim().is_empty() {
            options.push(format!(":http-user-agent={ua}"));
        }
        if let Some(r) = &self.media.headers.referrer {
            options.push(format!(":http-referrer={r}"));
        }
        if let Some(ms) = self.media.start_ms.filter(|ms| *ms > 0 && !self.media.live) {
            options.push(format!(":start-time={:.3}", ms as f64 / 1000.0));
        }
        self.started = Instant::now();
        self.volume_applied = false;
        self.paused = false;
        self.phase = Phase::Connecting;
        // El reproductor lo crea el hilo de VLC, después de soltar los
        // anteriores; llega en `tick`.
        self.discard();
        self.cancelled = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::clone(&self.cancelled);
        let (tx, rx) = mpsc::channel();
        let (engine, url, hwnd) = (self.engine, self.media.url.clone(), self.hwnd);
        let _ = vlc_thread().send(Box::new(move || {
            if cancelled.load(Ordering::Relaxed) {
                return;
            }
            // Si ya nadie lo espera, el envío falla y el reproductor se
            // suelta aquí mismo, antes del siguiente trabajo.
            let _ = tx.send(engine.play(&url, &options, hwnd as *mut c_void));
        }));
        self.pending = Some(rx);
    }

    pub fn retry(&mut self) {
        self.probe = None;
        self.start();
    }

    /// Suelta el reproductor (al cerrar o cambiar de canal).
    pub fn stop(self) {
        // Lo hace `Drop`.
    }

    /// Suelta el reproductor actual y el que se haya pedido.
    fn discard(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
        if let Some(p) = self.player.take() {
            release(p);
        }
        // Un reproductor pedido puede estar ya creado y esperando en el
        // canal: se suelta también en el hilo de VLC, que ya ha terminado de
        // crearlo porque los trabajos van en orden.
        if let Some(rx) = self.pending.take() {
            let _ = vlc_thread().send(Box::new(move || drop(rx)));
        }
    }

    /// El reproductor ha fallado: se suelta y se comprueba el enlace para
    /// dar un motivo concreto.
    fn fail(&mut self, fallback: String) {
        if let Some(p) = self.player.take() {
            release(p);
        }
        self.phase = Phase::Failed {
            message: fallback.clone(),
            checking: true,
        };
        let (tx, rx) = mpsc::channel();
        let (url, ua) = (self.media.url.clone(), self.user_agent());
        std::thread::spawn(move || {
            let _ = tx.send(net::probe(&url, &ua, &fallback));
        });
        self.probe = Some(rx);
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.phase, Phase::Playing)
    }

    /// Actualiza el estado a partir de VLC. Se llama varias veces por
    /// segundo desde un hilo de fondo.
    pub fn tick(&mut self, volume: u8, muted: bool) {
        if let Some(rx) = &self.probe
            && let Ok(message) = rx.try_recv()
        {
            self.phase = Phase::Failed {
                message,
                checking: false,
            };
            self.probe = None;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Ok(player)) => {
                    self.player = Some(player);
                    // La espera por la conexión cuenta desde aquí: antes
                    // pudo tocar esperar a que se soltara el canal anterior.
                    self.started = Instant::now();
                    self.pending = None;
                }
                Ok(Err(message)) => {
                    self.phase = Phase::Failed {
                        message,
                        checking: false,
                    };
                    self.pending = None;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.pending = None,
            }
        }
        let Some(player) = &self.player else {
            return;
        };
        let state = player.state();
        // Ya ha llegado algo: imagen, o al menos el reloj avanza (radio).
        let started = player.has_video() || player.time().0 > 0;
        match state {
            State::Playing => {
                if !self.volume_applied {
                    player.set_volume(volume, muted);
                    self.volume_applied = true;
                }
                self.paused = false;
                if started || self.started.elapsed() > Duration::from_secs(2) {
                    self.phase = Phase::Playing;
                }
            }
            State::Paused => self.paused = true,
            State::Opening | State::Buffering => {
                if !started && self.started.elapsed() > CONNECT_TIMEOUT {
                    self.fail(tr!(
                        "El canal no envía imagen. Puede estar caído o saturado; prueba más tarde.",
                        "The channel isn't sending any picture. It may be down or overloaded; \
                         try again later."
                    ));
                }
            }
            State::Error => {
                self.fail(tr!(
                    "El canal responde, pero no se pudo abrir el vídeo. Si es una cuenta Xtream, \
                     prueba el otro formato (HLS o MPEG-TS) al editar la lista.",
                    "The channel responds, but the video couldn't be opened. If it's an Xtream \
                     account, try the other format (HLS or MPEG-TS) when editing the list."
                ));
            }
            State::Ended => {
                // VLC también da por «terminado» lo que no ha llegado a abrir.
                if !started {
                    self.fail(tr!(
                        "No se pudo abrir el vídeo.",
                        "The video couldn't be opened."
                    ));
                } else if self.media.live {
                    self.fail(tr!(
                        "La emisión se ha cortado.",
                        "The broadcast was interrupted."
                    ));
                } else if let Some(p) = self.player.take() {
                    release(p);
                    self.phase = Phase::Ended;
                }
            }
            State::Stopped => {}
        }
    }

    pub fn status(&self) -> Status {
        let (time, length) = self.player.as_ref().map_or((0, 0), vlc::Player::time);
        let buffering = self
            .player
            .as_ref()
            .is_some_and(|p| p.state() == State::Buffering);
        let (subtitles, subtitle) = self
            .player
            .as_ref()
            .map_or((Vec::new(), -1), vlc::Player::subtitles);
        let (audio_tracks, audio_track) = self
            .player
            .as_ref()
            .map_or((Vec::new(), -1), vlc::Player::audio_tracks);
        let (phase, message, checking) = match &self.phase {
            Phase::Connecting => ("connecting", None, false),
            Phase::Playing => ("playing", None, false),
            Phase::Ended => ("ended", None, false),
            Phase::Failed { message, checking } => ("failed", Some(message.clone()), *checking),
        };
        Status {
            phase,
            message,
            checking,
            time,
            length,
            seekable: !self.media.live && self.player.as_ref().is_some_and(vlc::Player::seekable),
            paused: self.paused,
            buffering,
            item_id: self.media.item_id.clone(),
            subtitles,
            subtitle,
            audio_tracks,
            audio_track,
        }
    }

    pub fn set_subtitle(&self, id: i32) {
        if let Some(player) = &self.player {
            player.set_subtitle(id);
        }
    }

    pub fn set_audio_track(&self, id: i32) {
        if let Some(player) = &self.player {
            player.set_audio_track(id);
        }
    }

    pub fn set_pause(&mut self, pause: bool) {
        if let Some(player) = &self.player
            && self.is_playing()
        {
            self.paused = pause;
            player.set_pause(pause);
        }
    }

    pub fn seek_to(&mut self, ms: i64) {
        if let Some(player) = &self.player
            && player.seekable()
        {
            let (_, len) = player.time();
            let end = if len > 0 { len - 1 } else { i64::MAX };
            let target = ms.clamp(0, end);
            player.seek(target);
            self.last_seek = Some((Instant::now(), target));
        }
    }

    pub fn seek_by(&mut self, ms: i64) {
        let Some(player) = &self.player else { return };
        let base = match self.last_seek {
            Some((at, target)) if at.elapsed() < Duration::from_millis(1500) => target,
            _ => player.time().0,
        };
        self.seek_to(base + ms);
    }

    pub fn apply_audio(&self, volume: u8, muted: bool) {
        if let Some(player) = &self.player {
            player.set_volume(volume, muted);
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.discard();
    }
}
