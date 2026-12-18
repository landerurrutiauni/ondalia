//! Motor de vídeo integrado: libVLC 3 cargada en tiempo de ejecución.
//!
//! No se enlaza con VLC al compilar. Al reproducir se busca `libvlc` en una
//! carpeta `vlc` junto al programa (versión portátil) o en la instalación de
//! VLC del sistema. Si no está, la aplicación sigue funcionando con un
//! reproductor externo.
//!
//! VLC decodifica y reproduce el audio por su cuenta; los fotogramas de vídeo
//! llegan por los callbacks de «vmem» a un búfer en memoria y desde ahí se
//! suben a una textura de egui.

use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};

/// Lado máximo del vídeo que se pide a VLC. Por encima de 1080p solo
/// aumentaría el trabajo de copia sin que se note en la ventana.
const MAX_W: u32 = 1920;
const MAX_H: u32 = 1080;

type Instance = c_void;
type Media = c_void;
type MediaPlayer = c_void;

type FormatCb = unsafe extern "C" fn(
    *mut *mut c_void,
    *mut c_char,
    *mut c_uint,
    *mut c_uint,
    *mut c_uint,
    *mut c_uint,
) -> c_uint;
type CleanupCb = unsafe extern "C" fn(*mut c_void);
type LockCb = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void;
type UnlockCb = unsafe extern "C" fn(*mut c_void, *mut c_void, *const *mut c_void);
type DisplayCb = unsafe extern "C" fn(*mut c_void, *mut c_void);

/// Funciones de libVLC 3 que se usan.
struct Api {
    new: unsafe extern "C" fn(c_int, *const *const c_char) -> *mut Instance,
    get_version: unsafe extern "C" fn() -> *const c_char,
    media_new_location: unsafe extern "C" fn(*mut Instance, *const c_char) -> *mut Media,
    media_add_option: unsafe extern "C" fn(*mut Media, *const c_char),
    media_release: unsafe extern "C" fn(*mut Media),
    player_new_from_media: unsafe extern "C" fn(*mut Media) -> *mut MediaPlayer,
    player_release: unsafe extern "C" fn(*mut MediaPlayer),
    player_play: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    player_stop: unsafe extern "C" fn(*mut MediaPlayer),
    player_set_pause: unsafe extern "C" fn(*mut MediaPlayer, c_int),
    player_get_state: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    player_get_time: unsafe extern "C" fn(*mut MediaPlayer) -> i64,
    player_get_length: unsafe extern "C" fn(*mut MediaPlayer) -> i64,
    player_set_time: unsafe extern "C" fn(*mut MediaPlayer, i64),
    player_is_seekable: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    audio_set_volume: unsafe extern "C" fn(*mut MediaPlayer, c_int) -> c_int,
    audio_set_mute: unsafe extern "C" fn(*mut MediaPlayer, c_int),
    video_set_callbacks: unsafe extern "C" fn(
        *mut MediaPlayer,
        Option<LockCb>,
        Option<UnlockCb>,
        Option<DisplayCb>,
        *mut c_void,
    ),
    video_set_format_callbacks:
        unsafe extern "C" fn(*mut MediaPlayer, Option<FormatCb>, Option<CleanupCb>),
}

/// libVLC cargada y una instancia lista para crear reproductores.
pub struct Engine {
    api: Api,
    instance: *mut Instance,
    pub version: String,
    pub dir: PathBuf,
    // Mantiene la DLL cargada mientras vivan los punteros de `api`.
    _lib: libloading::Library,
}

// libVLC es segura entre hilos para las llamadas que se hacen aquí, y la
// instancia vive hasta que termina el programa.
unsafe impl Send for Engine {}
unsafe impl Sync for Engine {}

static ENGINE: OnceLock<Result<Engine, String>> = OnceLock::new();

/// Carga libVLC la primera vez (y recuerda el resultado, bueno o malo).
pub fn engine(vlc_exe: Option<&Path>) -> Result<&'static Engine, &'static str> {
    ENGINE
        .get_or_init(|| Engine::load(&candidate_dirs(vlc_exe)))
        .as_ref()
        .map_err(String::as_str)
}

fn candidate_dirs(vlc_exe: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        dirs.push(dir.join("vlc"));
    }
    if let Some(dir) = vlc_exe.and_then(Path::parent) {
        dirs.push(dir.to_path_buf());
    }
    dirs
}

fn library_name() -> &'static str {
    if cfg!(windows) {
        "libvlc.dll"
    } else if cfg!(target_os = "macos") {
        "libvlc.dylib"
    } else {
        "libvlc.so.5"
    }
}

unsafe fn open_library(path: &Path) -> Result<libloading::Library, libloading::Error> {
    #[cfg(windows)]
    {
        // Así libvlccore.dll se busca junto a libvlc.dll y no en el PATH.
        use libloading::os::windows;
        unsafe { windows::Library::load_with_flags(path, windows::LOAD_WITH_ALTERED_SEARCH_PATH) }
            .map(Into::into)
    }
    #[cfg(not(windows))]
    {
        unsafe { libloading::Library::new(path) }
    }
}

/// Busca una función en la DLL. `T` es el tipo del puntero a función.
unsafe fn symbol<T: Copy>(lib: &libloading::Library, name: &str) -> Result<T, String> {
    let mut c_name = name.as_bytes().to_vec();
    c_name.push(0);
    unsafe { lib.get::<T>(&c_name) }
        .map(|s| *s)
        .map_err(|e| format!("La versión de VLC no es compatible ({name}): {e}"))
}

impl Engine {
    fn load(dirs: &[PathBuf]) -> Result<Engine, String> {
        let mut last_err = None;
        for dir in dirs {
            let path = dir.join(library_name());
            if !path.is_file() {
                continue;
            }
            match unsafe { open_library(&path) } {
                Ok(lib) => return unsafe { Self::init(lib, dir) },
                Err(e) => last_err = Some(format!("{}: {e}", path.display())),
            }
        }
        Err(match last_err {
            // Lo habitual: VLC de 32 bits en un Windows de 64.
            Some(e) => format!(
                "No se pudo cargar el motor de VLC ({e}). El reproductor integrado necesita \
                 VLC 3 de 64 bits."
            ),
            None => "No encuentro VLC. El reproductor integrado usa el motor de VLC 3 de 64 \
                     bits: instálalo desde videolan.org."
                .into(),
        })
    }

    unsafe fn init(lib: libloading::Library, dir: &Path) -> Result<Engine, String> {
        macro_rules! sym {
            ($name:literal) => {
                unsafe { symbol(&lib, $name) }?
            };
        }
        let api = Api {
            new: sym!("libvlc_new"),
            get_version: sym!("libvlc_get_version"),
            media_new_location: sym!("libvlc_media_new_location"),
            media_add_option: sym!("libvlc_media_add_option"),
            media_release: sym!("libvlc_media_release"),
            player_new_from_media: sym!("libvlc_media_player_new_from_media"),
            player_release: sym!("libvlc_media_player_release"),
            player_play: sym!("libvlc_media_player_play"),
            player_stop: sym!("libvlc_media_player_stop"),
            player_set_pause: sym!("libvlc_media_player_set_pause"),
            player_get_state: sym!("libvlc_media_player_get_state"),
            player_get_time: sym!("libvlc_media_player_get_time"),
            player_get_length: sym!("libvlc_media_player_get_length"),
            player_set_time: sym!("libvlc_media_player_set_time"),
            player_is_seekable: sym!("libvlc_media_player_is_seekable"),
            audio_set_volume: sym!("libvlc_audio_set_volume"),
            audio_set_mute: sym!("libvlc_audio_set_mute"),
            video_set_callbacks: sym!("libvlc_video_set_callbacks"),
            video_set_format_callbacks: sym!("libvlc_video_set_format_callbacks"),
        };

        let version = unsafe { CStr::from_ptr((api.get_version)()) }
            .to_string_lossy()
            .into_owned();
        // La API de VLC 4 cambia varias firmas: solo se admite la 3.
        if !version.starts_with("3.") {
            return Err(format!(
                "El reproductor integrado necesita VLC 3 y está instalado VLC {version}."
            ));
        }

        let args: Vec<CString> = [
            "--quiet",
            "--no-video-title-show",
            "--no-osd",
            "--no-snapshot-preview",
            "--no-sub-autodetect-file",
            // Las emisiones IPTV se cortan a menudo: que VLC reconecte solo.
            "--http-reconnect",
            "--network-caching=1500",
        ]
        .iter()
        .map(|a| CString::new(*a).expect("argumento sin NUL"))
        .collect();
        let argv: Vec<*const c_char> = args.iter().map(|a| a.as_ptr()).collect();
        let instance = unsafe { (api.new)(argv.len() as c_int, argv.as_ptr()) };
        if instance.is_null() {
            return Err("El motor de VLC no arrancó (¿falta la carpeta plugins?).".into());
        }
        Ok(Engine {
            api,
            instance,
            version,
            dir: dir.to_path_buf(),
            _lib: lib,
        })
    }

    /// Empieza a reproducir `url`. `options` son opciones de VLC por medio,
    /// como `:http-user-agent=...`.
    pub fn play(
        &'static self,
        url: &str,
        options: &[String],
        ctx: &egui::Context,
    ) -> Result<Player, String> {
        let c_url = CString::new(url).map_err(|_| "URL de stream no válida.".to_owned())?;
        let api = &self.api;
        unsafe {
            let media = (api.media_new_location)(self.instance, c_url.as_ptr());
            if media.is_null() {
                return Err("VLC no acepta esta URL.".into());
            }
            for opt in options {
                if let Ok(c) = CString::new(opt.as_str()) {
                    (api.media_add_option)(media, c.as_ptr());
                }
            }
            let mp = (api.player_new_from_media)(media);
            (api.media_release)(media);
            if mp.is_null() {
                return Err("VLC no pudo crear el reproductor.".into());
            }

            let shared = Arc::new(Shared {
                ctx: ctx.clone(),
                buffer: Mutex::new(Buffer::default()),
                latest: Mutex::new(None),
                frames: AtomicU64::new(0),
            });
            // VLC guarda este puntero; se libera al destruir el reproductor.
            let opaque = Arc::into_raw(Arc::clone(&shared)) as *mut c_void;
            (api.video_set_format_callbacks)(mp, Some(on_format), Some(on_cleanup));
            (api.video_set_callbacks)(mp, Some(on_lock), Some(on_unlock), Some(on_display), opaque);

            if (api.player_play)(mp) != 0 {
                destroy(self, mp, opaque);
                return Err("VLC no pudo empezar la reproducción.".into());
            }
            Ok(Player {
                engine: self,
                mp,
                opaque,
                shared,
                texture: None,
                seen: 0,
            })
        }
    }
}

/// Para el reproductor y libera todo. Puede tardar si la red no responde, por
/// eso se llama desde un hilo aparte.
unsafe fn destroy(engine: &Engine, mp: *mut MediaPlayer, opaque: *mut c_void) {
    unsafe {
        (engine.api.player_stop)(mp);
        (engine.api.player_release)(mp);
        // Tras liberar el reproductor, VLC ya no usa los callbacks.
        drop(Arc::from_raw(opaque as *const Shared));
    }
}

// ---------------------------------------------------------------- fotogramas

#[derive(Default)]
struct Buffer {
    data: Vec<u8>,
    width: usize,
    height: usize,
    pitch: usize,
}

struct Shared {
    ctx: egui::Context,
    /// Donde VLC escribe cada fotograma (BGRX, 4 bytes por píxel).
    buffer: Mutex<Buffer>,
    /// Último fotograma ya convertido, pendiente de subir a la GPU.
    latest: Mutex<Option<ColorImage>>,
    frames: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // En un callback de C no se puede entrar en pánico.
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Tamaño que se pide a VLC: el del vídeo, reducido si pasa de 1080p.
fn target_size(w: u32, h: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (MAX_W.min(1280), MAX_H.min(720));
    }
    let scale = (MAX_W as f32 / w as f32)
        .min(MAX_H as f32 / h as f32)
        .min(1.0);
    let even = |v: f32| ((v.round() as u32) & !1).max(2);
    (even(w as f32 * scale), even(h as f32 * scale))
}

unsafe extern "C" fn on_format(
    opaque: *mut *mut c_void,
    chroma: *mut c_char,
    width: *mut c_uint,
    height: *mut c_uint,
    pitches: *mut c_uint,
    lines: *mut c_uint,
) -> c_uint {
    unsafe {
        let shared = &*(*opaque as *const Shared);
        let (w, h) = target_size(*width, *height);
        for (i, b) in b"RV32".iter().enumerate() {
            *chroma.add(i) = *b as c_char;
        }
        *width = w;
        *height = h;
        let pitch = w as usize * 4;
        *pitches = pitch as c_uint;
        *lines = h as c_uint;
        let mut buf = lock(&shared.buffer);
        // Margen por si el decodificador escribe alguna línea de más.
        buf.data = vec![0; pitch * (h as usize + 16)];
        buf.width = w as usize;
        buf.height = h as usize;
        buf.pitch = pitch;
        1
    }
}

unsafe extern "C" fn on_cleanup(_opaque: *mut c_void) {}

unsafe extern "C" fn on_lock(opaque: *mut c_void, planes: *mut *mut c_void) -> *mut c_void {
    unsafe {
        let shared = &*(opaque as *const Shared);
        // El búfer solo se reasigna en `on_format`, que VLC nunca llama a la
        // vez que lock/display, así que el puntero sigue siendo válido.
        *planes = lock(&shared.buffer).data.as_mut_ptr().cast();
    }
    std::ptr::null_mut()
}

unsafe extern "C" fn on_unlock(_: *mut c_void, _: *mut c_void, _: *const *mut c_void) {}

unsafe extern "C" fn on_display(opaque: *mut c_void, _picture: *mut c_void) {
    let shared = unsafe { &*(opaque as *const Shared) };
    let image = {
        let buf = lock(&shared.buffer);
        if buf.width == 0 {
            return;
        }
        let mut pixels = Vec::with_capacity(buf.width * buf.height);
        for row in buf.data.chunks_exact(buf.pitch).take(buf.height) {
            pixels.extend(
                row[..buf.width * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|[b, g, r, _]| Color32::from_rgb(*r, *g, *b)),
            );
        }
        ColorImage::new([buf.width, buf.height], pixels)
    };
    *lock(&shared.latest) = Some(image);
    shared.frames.fetch_add(1, Ordering::Relaxed);
    shared.ctx.request_repaint();
}

// ---------------------------------------------------------------- reproductor

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Opening,
    Buffering,
    Playing,
    Paused,
    Stopped,
    Ended,
    Error,
}

/// Un medio en reproducción. Al soltarlo se detiene en segundo plano.
pub struct Player {
    engine: &'static Engine,
    mp: *mut MediaPlayer,
    opaque: *mut c_void,
    shared: Arc<Shared>,
    texture: Option<TextureHandle>,
    seen: u64,
}

impl Player {
    pub fn state(&self) -> State {
        match unsafe { (self.engine.api.player_get_state)(self.mp) } {
            0 | 1 => State::Opening,
            2 => State::Buffering,
            3 => State::Playing,
            4 => State::Paused,
            5 => State::Stopped,
            6 => State::Ended,
            _ => State::Error,
        }
    }

    /// Fotogramas recibidos desde que empezó.
    pub fn frames(&self) -> u64 {
        self.shared.frames.load(Ordering::Relaxed)
    }

    /// Sube el último fotograma (si hay uno nuevo) y devuelve la textura.
    pub fn texture(&mut self, ctx: &egui::Context) -> Option<&TextureHandle> {
        let frames = self.frames();
        if frames != self.seen
            && let Some(image) = lock(&self.shared.latest).take()
        {
            self.seen = frames;
            match &mut self.texture {
                Some(tex) if tex.resolution() == image.resolution() => {
                    tex.set(image, TextureOptions::LINEAR);
                }
                _ => {
                    self.texture = Some(ctx.load_texture("video", image, TextureOptions::LINEAR));
                }
            }
        }
        self.texture.as_ref()
    }

    pub fn set_pause(&self, pause: bool) {
        unsafe { (self.engine.api.player_set_pause)(self.mp, c_int::from(pause)) }
    }

    /// Posición y duración en milisegundos (la duración es 0 en directo).
    pub fn time(&self) -> (i64, i64) {
        unsafe {
            (
                (self.engine.api.player_get_time)(self.mp).max(0),
                (self.engine.api.player_get_length)(self.mp).max(0),
            )
        }
    }

    pub fn seekable(&self) -> bool {
        unsafe { (self.engine.api.player_is_seekable)(self.mp) != 0 }
    }

    pub fn seek(&self, ms: i64) {
        unsafe { (self.engine.api.player_set_time)(self.mp, ms.max(0)) }
    }

    pub fn set_volume(&self, volume: u8, muted: bool) {
        unsafe {
            (self.engine.api.audio_set_volume)(self.mp, c_int::from(volume.min(100)));
            (self.engine.api.audio_set_mute)(self.mp, c_int::from(muted));
        }
    }
}

/// Puntero que se puede mover a otro hilo para destruir el reproductor.
struct SendPtrs(*mut MediaPlayer, *mut c_void);
unsafe impl Send for SendPtrs {}

impl Drop for Player {
    fn drop(&mut self) {
        let engine = self.engine;
        let ptrs = SendPtrs(self.mp, self.opaque);
        std::thread::spawn(move || {
            let ptrs = ptrs;
            unsafe { destroy(engine, ptrs.0, ptrs.1) }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_size_caps_at_1080p_and_keeps_aspect() {
        assert_eq!(target_size(1280, 720), (1280, 720));
        assert_eq!(target_size(3840, 2160), (1920, 1080));
        assert_eq!(target_size(720, 576), (720, 576));
        // Ancho y alto pares, como piden los decodificadores.
        let (w, h) = target_size(1001, 555);
        assert_eq!((w % 2, h % 2), (0, 0));
        assert_eq!(target_size(0, 0), (1280, 720));
    }
}
