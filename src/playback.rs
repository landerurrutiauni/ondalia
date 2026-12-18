//! Reproducción dentro de la ventana: estado, errores y controles.
//!
//! El vídeo se ve en tres tamaños: en la «pantalla» del panel de detalles
//! (para zapear mientras se navega), en grande ocupando la ventana, o a
//! pantalla completa. Si un canal falla, el motivo se explica aquí mismo.

use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Id, Rect, Sense, Stroke, UiBuilder, epaint::Mesh, pos2, vec2,
};

use crate::icons::{self, Icon};
use crate::model::StreamHeaders;
use crate::net;
use crate::theme::{self, Palette};
use crate::vlc::{self, State};
use crate::widgets::{self, Tone};

/// Tiempo máximo esperando la primera imagen antes de dar el canal por caído.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(25);
/// Los controles se ocultan tras este tiempo sin mover el ratón.
const CONTROLS_IDLE: Duration = Duration::from_millis(2500);
const UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// En la pantalla del panel de detalles.
    Mini,
    /// Ocupa la ventana (con barra superior y de estado).
    Large,
    /// Pantalla completa, solo el vídeo.
    Full,
}

/// Lo que se va a reproducir.
pub struct Media {
    pub title: String,
    pub subtitle: String,
    pub number: Option<u32>,
    pub live: bool,
    /// Elemento de la biblioteca (para zapear y marcar el que suena).
    pub item: Option<usize>,
    pub url: String,
    pub headers: StreamHeaders,
}

enum Phase {
    Connecting,
    Playing,
    Ended,
    Failed { message: String, checking: bool },
}

/// Peticiones que resuelve la aplicación.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Close,
    Retry,
    External,
    SetLayout(Layout),
}

pub struct Playback {
    pub media: Media,
    pub layout: Layout,
    /// Tamaño al que se vuelve al salir de pantalla completa.
    pub before_full: Layout,
    user_agent: String,
    engine: &'static vlc::Engine,
    player: Option<vlc::Player>,
    phase: Phase,
    started: Instant,
    probe: Option<Receiver<String>>,
    last_motion: Instant,
    paused: bool,
    volume_applied: bool,
    seek_drag: Option<f32>,
    /// Modo captura: los controles siempre visibles.
    pub force_controls: bool,
}

impl Playback {
    pub fn new(
        engine: &'static vlc::Engine,
        media: Media,
        user_agent: &str,
        layout: Layout,
        ctx: &egui::Context,
    ) -> Self {
        let mut pb = Self {
            media,
            layout,
            before_full: if layout == Layout::Full {
                Layout::Large
            } else {
                layout
            },
            user_agent: user_agent.to_owned(),
            engine,
            player: None,
            phase: Phase::Connecting,
            started: Instant::now(),
            probe: None,
            last_motion: Instant::now(),
            paused: false,
            volume_applied: false,
            seek_drag: None,
            force_controls: false,
        };
        pb.start(ctx);
        pb
    }

    fn start(&mut self, ctx: &egui::Context) {
        let h = &self.media.headers;
        let ua = h
            .user_agent
            .clone()
            .unwrap_or_else(|| self.user_agent.clone());
        let mut options = Vec::new();
        if !ua.trim().is_empty() {
            options.push(format!(":http-user-agent={ua}"));
        }
        if let Some(r) = &h.referrer {
            options.push(format!(":http-referrer={r}"));
        }
        self.started = Instant::now();
        self.volume_applied = false;
        self.paused = false;
        self.phase = Phase::Connecting;
        match self.engine.play(&self.media.url, &options, ctx) {
            Ok(player) => self.player = Some(player),
            Err(e) => {
                self.phase = Phase::Failed {
                    message: e,
                    checking: false,
                }
            }
        }
    }

    pub fn retry(&mut self, ctx: &egui::Context) {
        self.player = None;
        self.probe = None;
        self.start(ctx);
    }

    /// El reproductor ha fallado: se suelta y se comprueba el enlace para
    /// dar un motivo concreto.
    fn fail(&mut self, ctx: &egui::Context, fallback: &str) {
        self.player = None;
        self.phase = Phase::Failed {
            message: fallback.to_owned(),
            checking: true,
        };
        let (tx, rx) = mpsc::channel();
        let (url, ua, fallback) = (
            self.media.url.clone(),
            self.media
                .headers
                .user_agent
                .clone()
                .unwrap_or_else(|| self.user_agent.clone()),
            fallback.to_owned(),
        );
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(net::probe(&url, &ua, &fallback));
            ctx.request_repaint();
        });
        self.probe = Some(rx);
    }

    /// Mensaje de error, si lo hay (también se muestra en la barra de estado).
    pub fn error(&self) -> Option<&str> {
        match &self.phase {
            Phase::Failed { message, .. } => Some(message),
            _ => None,
        }
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.phase, Phase::Playing)
    }

    /// Para el modo captura: ya hay imagen o un error definitivo.
    pub fn settled(&self) -> bool {
        match &self.phase {
            Phase::Playing => self.player.as_ref().is_some_and(|p| p.frames() > 20),
            Phase::Failed { checking, .. } => !checking,
            Phase::Ended => true,
            Phase::Connecting => false,
        }
    }

    /// Actualiza el estado a partir de VLC. Se llama en cada fotograma.
    pub fn tick(&mut self, ctx: &egui::Context, volume: u8, muted: bool) {
        if let Some(rx) = &self.probe
            && let Ok(message) = rx.try_recv()
        {
            self.phase = Phase::Failed {
                message,
                checking: false,
            };
            self.probe = None;
        }
        let Some(player) = &self.player else {
            return;
        };
        let state = player.state();
        let frames = player.frames();
        match state {
            State::Playing => {
                if !self.volume_applied {
                    player.set_volume(volume, muted);
                    self.volume_applied = true;
                }
                self.paused = false;
                self.phase = Phase::Playing;
            }
            State::Paused => self.paused = true,
            State::Opening | State::Buffering => {
                if frames == 0 && self.started.elapsed() > CONNECT_TIMEOUT {
                    self.fail(
                        ctx,
                        "El canal no envía imagen. Puede estar caído o saturado; prueba más tarde.",
                    );
                    return;
                }
            }
            State::Error => {
                self.fail(
                    ctx,
                    "El canal responde, pero no se pudo abrir el vídeo. Si es una cuenta Xtream, \
                     prueba el otro formato (HLS o MPEG-TS) en «Editar la fuente».",
                );
                return;
            }
            State::Ended => {
                // VLC también da por «terminado» lo que no ha llegado a abrir.
                if frames == 0 {
                    self.fail(ctx, "No se pudo abrir el vídeo.");
                } else if self.media.live {
                    self.fail(ctx, "La emisión se ha cortado.");
                } else {
                    self.player = None;
                    self.phase = Phase::Ended;
                }
                return;
            }
            State::Stopped => {}
        }
        if matches!(self.phase, Phase::Connecting) || state == State::Buffering {
            // Para el indicador de carga y el límite de espera.
            ctx.request_repaint_after(Duration::from_millis(100));
        } else if !self.media.live && self.is_playing() {
            // El reloj de la barra de progreso avanza aunque no llegue imagen.
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    pub fn toggle_pause(&mut self) {
        if let Some(player) = &self.player
            && self.is_playing()
        {
            self.paused = !self.paused;
            player.set_pause(self.paused);
        }
    }

    pub fn seek_by(&self, ms: i64) {
        if let Some(player) = &self.player
            && player.seekable()
        {
            let (t, len) = player.time();
            player.seek((t + ms).clamp(0, len.max(1) - 1));
        }
    }

    pub fn apply_audio(&self, volume: u8, muted: bool) {
        if let Some(player) = &self.player {
            player.set_volume(volume, muted);
        }
    }

    // ------------------------------------------------------------ dibujo

    /// Dibuja el vídeo y sus controles en `rect`.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        p: &Palette,
        volume: &mut u8,
        muted: &mut bool,
        external: Option<&str>,
    ) -> Vec<Request> {
        let mut req = Vec::new();
        let ctx = ui.ctx().clone();
        let radius: u8 = if self.layout == Layout::Mini { 12 } else { 0 };
        ui.painter().rect_filled(rect, radius, Color32::BLACK);

        let surface = ui.interact(rect, Id::unique("video_surface"), Sense::click());
        let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
        if surface.hovered() && moved {
            self.last_motion = Instant::now();
        }
        if surface.double_clicked() {
            req.push(Request::SetLayout(if self.layout == Layout::Full {
                self.before_full
            } else {
                Layout::Full
            }));
        }

        // Imagen.
        let mut has_image = false;
        if let Some(player) = &mut self.player
            && let Some(tex) = player.texture(&ctx)
        {
            let r = widgets::fit(tex.resolution_vec2(), rect);
            let corner = if (r.width() - rect.width()).abs() < 2.0
                && (r.height() - rect.height()).abs() < 2.0
            {
                radius
            } else {
                0
            };
            widgets::rounded_image(ui.painter(), r, corner, tex.id(), UV);
            has_image = true;
        }

        // Estados.
        let compact = self.layout == Layout::Mini;
        match &self.phase {
            Phase::Connecting => {
                self.paint_waiting(ui, rect, "Conectando…");
            }
            Phase::Playing if !has_image => {
                let quiet = self.started.elapsed() > Duration::from_secs(4);
                self.paint_waiting(ui, rect, if quiet { "Sin imagen" } else { "Cargando…" });
            }
            Phase::Playing => {
                let buffering = self
                    .player
                    .as_ref()
                    .is_some_and(|pl| pl.state() == State::Buffering);
                if buffering {
                    spinner(ui, rect.center(), 18.0);
                }
            }
            Phase::Ended => {
                let r = message_card(ui, rect, compact, Icon::Play, "Has llegado al final", "", p);
                if let Some(again) = r.and_then(|ui_rect| {
                    button_row(ui, ui_rect, &[("Volver a ver", Tone::Primary)], p)
                }) && again == 0
                {
                    req.push(Request::Retry);
                }
            }
            Phase::Failed { message, checking } => {
                let title = if *checking {
                    "Comprobando el canal…"
                } else {
                    "No se pudo reproducir"
                };
                let body = if *checking { "" } else { message.as_str() };
                let r = message_card(ui, rect, compact, Icon::Warning, title, body, p);
                if !*checking {
                    let open = external.map(|name| format!("Abrir en {name}"));
                    let mut buttons = vec![("Reintentar", Tone::Primary)];
                    if let Some(open) = &open {
                        buttons.push((open.as_str(), Tone::Secondary));
                    }
                    match r.and_then(|ui_rect| button_row(ui, ui_rect, &buttons, p)) {
                        Some(0) => req.push(Request::Retry),
                        Some(1) => req.push(Request::External),
                        _ => {}
                    }
                } else {
                    spinner(ui, rect.center() + vec2(0.0, 44.0), 12.0);
                }
            }
        }

        // Controles.
        let hovered = ui.rect_contains_pointer(rect);
        let recent = self.last_motion.elapsed() < CONTROLS_IDLE;
        let show = self.force_controls
            || !self.is_playing()
            || self.paused
            || self.seek_drag.is_some()
            || (hovered && (compact || recent));
        if show {
            self.paint_controls(ui, rect, p, volume, muted, &mut req);
            if hovered && !compact {
                ctx.request_repaint_after(CONTROLS_IDLE);
            }
        } else if hovered && self.layout == Layout::Full {
            ctx.set_cursor_icon(CursorIcon::None);
        }
        req
    }

    fn paint_waiting(&self, ui: &egui::Ui, rect: Rect, text: &str) {
        spinner(ui, rect.center() - vec2(0.0, 12.0), 16.0);
        ui.painter().text(
            rect.center() + vec2(0.0, 18.0),
            Align2::CENTER_CENTER,
            text,
            theme::semibold_font(13.0),
            Color32::from_white_alpha(200),
        );
    }

    fn paint_controls(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        p: &Palette,
        volume: &mut u8,
        muted: &mut bool,
        req: &mut Vec<Request>,
    ) {
        let compact = self.layout == Layout::Mini;
        let painter = ui.painter().clone();
        let bar_h = if compact { 46.0 } else { 64.0 };
        let pad = if compact { 8.0 } else { 18.0 };

        // Degradados para que los controles se lean sobre cualquier imagen.
        let top = Rect::from_min_size(
            rect.min,
            vec2(rect.width(), if compact { 44.0 } else { 80.0 }),
        );
        gradient(
            &painter,
            top,
            Color32::from_black_alpha(170),
            Color32::TRANSPARENT,
        );
        let bottom = Rect::from_min_max(pos2(rect.left(), rect.bottom() - bar_h - 26.0), rect.max);
        gradient(
            &painter,
            bottom,
            Color32::TRANSPARENT,
            Color32::from_black_alpha(200),
        );

        // Título arriba a la izquierda (y el número del canal en ámbar).
        let title_font = theme::semibold_font(if compact { 13.0 } else { 17.0 });
        let mut x = rect.left() + pad + 2.0;
        let ty = rect.top() + if compact { 10.0 } else { 18.0 };
        if let Some(n) = self.media.number.filter(|_| self.media.live) {
            let g = widgets::layout(
                ui,
                &format!("{n:03}"),
                theme::display_font(if compact { 15.0 } else { 20.0 }),
            );
            let w = g.size().x;
            painter.galley(pos2(x, ty - 1.0), g, theme::NIGHT.accent_text);
            x += w + 8.0;
        }
        let max_w = rect.right() - pad - x - 8.0;
        let g = widgets::truncated(ui, &self.media.title, title_font, max_w.max(20.0));
        painter.galley(pos2(x, ty), g, Color32::WHITE);
        if !compact && !self.media.subtitle.is_empty() {
            let g = widgets::truncated(
                ui,
                &self.media.subtitle,
                theme::semibold_font(12.0),
                max_w.max(20.0),
            );
            painter.galley(pos2(x, ty + 24.0), g, Color32::from_white_alpha(170));
        }

        // Barra inferior.
        let row = Rect::from_min_max(
            pos2(
                rect.left() + pad,
                rect.bottom() - bar_h + if compact { 6.0 } else { 14.0 },
            ),
            pos2(
                rect.right() - pad,
                rect.bottom() - if compact { 6.0 } else { 12.0 },
            ),
        );
        let size = if compact { 30.0 } else { 38.0 };
        let cy = row.center().y;
        let mut left = row.left();
        let mut right = row.right();
        let mut slot_left = |w: f32| {
            let r = Rect::from_center_size(pos2(left + w / 2.0, cy), vec2(w, size));
            left += w + 4.0;
            r
        };

        if self.is_playing() {
            let (icon, tip) = if self.paused {
                (Icon::Play, "Reanudar (Espacio)")
            } else {
                (Icon::Pause, "Pausa (Espacio)")
            };
            if control(ui, slot_left(size), icon, tip, "pause").clicked() {
                self.toggle_pause();
            }
        }

        // Derecha: cerrar, tamaño, volumen.
        let mut slot_right = |w: f32| {
            let r = Rect::from_center_size(pos2(right - w / 2.0, cy), vec2(w, size));
            right -= w + 4.0;
            r
        };
        if control(
            ui,
            slot_right(size),
            Icon::Close,
            "Cerrar el reproductor",
            "close",
        )
        .clicked()
        {
            req.push(Request::Close);
        }
        let layout_buttons: &[(Icon, &str, Layout)] = match self.layout {
            Layout::Mini => &[
                (Icon::Expand, "Pantalla completa (F)", Layout::Full),
                (Icon::Theater, "Ver en grande", Layout::Large),
            ],
            Layout::Large => &[
                (Icon::Expand, "Pantalla completa (F)", Layout::Full),
                (Icon::Mini, "Volver al panel (Esc)", Layout::Mini),
            ],
            Layout::Full => &[(
                Icon::Shrink,
                "Salir de pantalla completa (Esc)",
                self.before_full,
            )],
        };
        for &(icon, tip, target) in layout_buttons {
            if control(ui, slot_right(size), icon, tip, tip).clicked() {
                req.push(Request::SetLayout(target));
            }
        }
        if !compact {
            let slider = slot_right(84.0);
            if let Some(v) = slider_bar(ui, slider, f32::from(*volume) / 100.0, "volume", p) {
                *volume = (v * 100.0).round() as u8;
                *muted = false;
                self.apply_audio(*volume, *muted);
            }
        }
        let (icon, tip) = if *muted || *volume == 0 {
            (Icon::Muted, "Activar el sonido (M)")
        } else {
            (Icon::Volume, "Silenciar (M)")
        };
        if control(ui, slot_right(size), icon, tip, "mute").clicked() {
            *muted = !*muted;
            self.apply_audio(*volume, *muted);
        }

        // Centro: progreso (vídeo bajo demanda) o «En directo».
        let middle = Rect::from_min_max(
            pos2(left + 6.0, row.top()),
            pos2(right - 10.0, row.bottom()),
        );
        if self.media.live {
            if self.is_playing() {
                widgets::paint_tag(
                    ui,
                    &painter,
                    pos2(middle.left(), cy - 11.0),
                    "En directo",
                    Some(p.on_live),
                    p.on_live,
                    p.live,
                );
            }
        } else if let Some(player) = &self.player {
            let (t, len) = player.time();
            if len > 0 && middle.width() > 120.0 {
                let shown = self.seek_drag.map_or(t, |f| (f * len as f32) as i64);
                let label = format!("{} / {}", clock(shown), clock(len));
                let g = widgets::layout(ui, &label, theme::semibold_font(12.0));
                let lw = g.size().x;
                painter.galley(
                    pos2(middle.left(), cy - g.size().y / 2.0),
                    g,
                    Color32::from_white_alpha(220),
                );
                let bar =
                    Rect::from_min_max(pos2(middle.left() + lw + 12.0, middle.top()), middle.max);
                let frac = shown as f32 / len as f32;
                let resp = seek_track(ui, bar, frac, "seek", p);
                if let Some(f) = resp.0 {
                    self.seek_drag = Some(f);
                }
                if resp.1
                    && let Some(f) = self.seek_drag.take()
                {
                    player.seek((f * len as f32) as i64);
                }
            }
        }
    }
}

/// Indicador de carga: un arco que gira.
fn spinner(ui: &egui::Ui, center: egui::Pos2, r: f32) {
    let t = ui.input(|i| i.time) as f32;
    let a0 = t * 5.0;
    let pts: Vec<egui::Pos2> = (0..=24)
        .map(|i| {
            let a = a0 + i as f32 / 24.0 * 4.2;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    ui.painter().add(egui::Shape::line(
        pts,
        Stroke::new(2.5, Color32::from_white_alpha(220)),
    ));
    ui.ctx().request_repaint();
}

/// Degradado vertical.
fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(mesh);
}

/// Botón redondo sobre el vídeo.
fn control(ui: &mut egui::Ui, rect: Rect, icon: Icon, tip: &str, salt: &str) -> egui::Response {
    let resp = ui
        .interact(rect, Id::unique(("video_control", salt)), Sense::click())
        .on_hover_text(tip);
    let painter = ui.painter();
    if resp.hovered() {
        painter.circle_filled(
            rect.center(),
            rect.height() / 2.0,
            Color32::from_white_alpha(38),
        );
    }
    let icon_rect = Rect::from_center_size(rect.center(), vec2(18.0, 18.0) * rect.height() / 34.0);
    icons::paint(painter, icon_rect, icon, Color32::from_white_alpha(235));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    resp
}

/// Barra de progreso. Devuelve (fracción mientras se arrastra, si se soltó).
fn seek_track(
    ui: &mut egui::Ui,
    rect: Rect,
    frac: f32,
    salt: &str,
    p: &Palette,
) -> (Option<f32>, bool) {
    let hit = Rect::from_center_size(rect.center(), vec2(rect.width(), 22.0));
    let resp = ui.interact(
        hit,
        Id::unique(("video_track", salt)),
        Sense::click_and_drag(),
    );
    let active = resp.hovered() || resp.dragged();
    let h = if active { 6.0 } else { 4.0 };
    let track = Rect::from_center_size(rect.center(), vec2(rect.width(), h));
    let painter = ui.painter();
    painter.rect_filled(track, 3, Color32::from_white_alpha(70));
    let mut f = frac.clamp(0.0, 1.0);
    let mut dragging = None;
    if (resp.dragged() || resp.is_pointer_button_down_on())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        f = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
        dragging = Some(f);
    }
    let filled = Rect::from_min_max(
        track.min,
        pos2(track.left() + track.width() * f, track.bottom()),
    );
    painter.rect_filled(filled, 3, p.accent);
    if active {
        painter.circle_filled(pos2(filled.right(), track.center().y), 7.0, p.accent);
    }
    let released = resp.drag_stopped() || resp.clicked();
    (dragging, released)
}

/// Deslizador simple (volumen). Devuelve el valor nuevo si ha cambiado.
fn slider_bar(ui: &mut egui::Ui, rect: Rect, value: f32, salt: &str, p: &Palette) -> Option<f32> {
    let (drag, _) = seek_track(ui, rect, value, salt, p);
    drag.filter(|v| (v - value).abs() > f32::EPSILON)
}

/// Tarjeta centrada con icono, título y texto. Devuelve el hueco para botones.
fn message_card(
    ui: &mut egui::Ui,
    rect: Rect,
    compact: bool,
    icon: Icon,
    title: &str,
    body: &str,
    p: &Palette,
) -> Option<Rect> {
    let painter = ui.painter();
    let radius: u8 = if compact { 12 } else { 0 };
    painter.rect_filled(rect, radius, p.screen);
    let max_w = (rect.width() - if compact { 28.0 } else { 80.0 }).min(520.0);
    let icon_d = if compact { 0.0 } else { 52.0 };
    let title_g = widgets::truncated(
        ui,
        title,
        theme::display_font(if compact { 16.0 } else { 22.0 }),
        max_w,
    );
    let body_g = (!body.is_empty()).then(|| {
        widgets::wrapped(
            ui,
            body,
            theme::semibold_font(if compact { 11.5 } else { 13.5 }),
            max_w,
            if compact { 3 } else { 4 },
        )
    });
    let buttons_h = if compact { 30.0 } else { 34.0 };
    let gap = if compact { 6.0 } else { 12.0 };
    let total = icon_d
        + if icon_d > 0.0 { gap + 4.0 } else { 0.0 }
        + title_g.size().y
        + body_g.as_ref().map_or(0.0, |g| g.size().y + gap)
        + gap
        + buttons_h;
    let mut y = rect.center().y - total / 2.0;
    if icon_d > 0.0 {
        let c = pos2(rect.center().x, y + icon_d / 2.0);
        painter.circle_filled(c, icon_d / 2.0, p.surface);
        icons::paint(
            painter,
            Rect::from_center_size(c, vec2(24.0, 24.0)),
            icon,
            p.text_weak,
        );
        y += icon_d + gap + 4.0;
    }
    let tw = title_g.size().x;
    let th = title_g.size().y;
    painter.galley(pos2(rect.center().x - tw / 2.0, y), title_g, Color32::WHITE);
    y += th;
    if let Some(g) = body_g {
        y += gap;
        let (bw, bh) = (g.size().x, g.size().y);
        painter.galley(
            pos2(rect.center().x - bw / 2.0, y),
            g,
            Color32::from_white_alpha(190),
        );
        y += bh;
    }
    y += gap;
    Some(Rect::from_min_size(
        pos2(rect.left(), y),
        vec2(rect.width(), buttons_h),
    ))
}

/// Fila de botones centrada. Devuelve el índice del pulsado.
fn button_row(
    ui: &mut egui::Ui,
    rect: Rect,
    buttons: &[(&str, Tone)],
    p: &Palette,
) -> Option<usize> {
    let mut clicked = None;
    // Ancho aproximado para centrar la fila.
    let font = theme::semibold_font(14.0);
    let total: f32 = buttons
        .iter()
        .map(|(t, _)| widgets::layout(ui, t, font.clone()).size().x + 32.0)
        .sum::<f32>()
        + 8.0 * (buttons.len().saturating_sub(1)) as f32;
    let inner = Rect::from_center_size(rect.center(), vec2(total + 4.0, rect.height()));
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (i, (text, tone)) in buttons.iter().enumerate() {
                if widgets::button(ui, None, text, *tone, p).clicked() {
                    clicked = Some(i);
                }
            }
        });
    });
    clicked
}

/// 75000 -> "1:15"; 3_725_000 -> "1:02:05"
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_formats_like_a_player() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(75_000), "1:15");
        assert_eq!(clock(3_725_000), "1:02:05");
        assert_eq!(clock(-5), "0:00");
    }
}
