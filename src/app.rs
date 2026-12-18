//! Interfaz de la aplicación (egui / eframe).

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Key, Layout, Margin, Rect, RichText, Sense, Stroke,
    StrokeKind, TextureId, Vec2, load::TexturePoll, pos2, vec2,
};
use serde::{Deserialize, Serialize};

use crate::dev::{self, DevOptions};
use crate::icons::{self, Icon};
use crate::model::{Item, Kind, Library, StreamHeaders};
use crate::playback::{self, Layout as PlayerLayout, Playback};
use crate::player::{self, Detected, PlayerChoice};
use crate::theme::{self, Palette};
use crate::util::{decode_text, fold, now_unix, thousands};
use crate::widgets::{self, CONTROL_H, Tone};
use crate::xtream::{self, Account, Creds, EpgEntry, Season};
use crate::{m3u, net, vlc};

// ---------------------------------------------------------------------------
// Configuración persistente
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SourceKind {
    M3u {
        location: String,
    },
    Xtream {
        server: String,
        username: String,
        password: String,
        output: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub kind: SourceKind,
}

impl Source {
    fn creds(&self) -> Option<Creds> {
        match &self.kind {
            SourceKind::Xtream {
                server,
                username,
                password,
                output,
            } => Some(Creds::new(server, username, password, output)),
            SourceKind::M3u { .. } => None,
        }
    }

    fn badge(&self) -> &'static str {
        match self.kind {
            SourceKind::M3u { .. } => "M3U",
            SourceKind::Xtream { .. } => "Xtream",
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    sources: Vec<Source>,
    active: Option<String>,
    player: PlayerChoice,
    player_path: String,
    user_agent: String,
    /// Favoritos por fuente (id de fuente -> ids de elementos).
    favorites: HashMap<String, BTreeSet<String>>,
    dark: bool,
    show_logos: bool,
    volume: u8,
    muted: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            active: None,
            player: PlayerChoice::Auto,
            player_path: String::new(),
            user_agent: net::DEFAULT_USER_AGENT.to_owned(),
            favorites: HashMap::new(),
            dark: true,
            show_logos: true,
            volume: 80,
            muted: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Estado de ejecución
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq)]
enum GroupSel {
    All,
    Favorites,
    Named(String),
}

struct Loaded {
    library: Library,
    account: Option<Account>,
    warnings: Vec<String>,
}

enum Msg {
    Loaded {
        generation: u64,
        result: Result<Loaded, String>,
    },
    Series {
        item_id: String,
        result: Result<Vec<Season>, String>,
    },
    Epg {
        item_id: String,
        result: Result<Vec<EpgEntry>, String>,
    },
}

enum LoadState {
    Idle,
    Loading,
    Failed(String),
}

/// Datos de detalle que se piden al seleccionar (EPG o episodios).
struct Detail<T> {
    item_id: String,
    data: Option<Result<T, String>>,
}

#[derive(Default)]
struct SourceForm {
    editing: Option<String>,
    name: String,
    xtream: bool,
    location: String,
    server: String,
    username: String,
    password: String,
    m3u8: bool,
    error: Option<String>,
}

/// Limita cuántos logos decodificados se guardan en memoria: con listas de
/// miles de canales, egui los cachearía todos.
#[derive(Default)]
struct LogoCache {
    order: VecDeque<String>,
    set: HashSet<String>,
}

impl LogoCache {
    const MAX: usize = 300;

    fn touch(&mut self, ctx: &egui::Context, uri: &str) {
        if self.set.contains(uri) {
            return;
        }
        self.set.insert(uri.to_owned());
        self.order.push_back(uri.to_owned());
        while self.order.len() > Self::MAX {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
                ctx.forget_image(&old);
            }
        }
    }

    fn clear(&mut self, ctx: &egui::Context) {
        for uri in self.order.drain(..) {
            ctx.forget_image(&uri);
        }
        self.set.clear();
    }
}

/// Acciones recogidas mientras se dibuja y aplicadas después (evita
/// conflictos de préstamos con `self`).
enum Action {
    Select(usize),
    Play(usize),
    ToggleFav(String),
    CopyUrl(usize),
    PlayUrl { title: String, url: String },
}

pub struct IptvApp {
    s: Settings,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    detected: Detected,

    library: Option<Library>,
    account: Option<Account>,
    load: LoadState,
    generation: u64,

    tab: Kind,
    group: GroupSel,
    search: String,
    filtered: Vec<usize>,
    fav_count: usize,
    dirty: bool,
    selected: Option<usize>,
    scroll_to_row: Option<usize>,
    list_view: (f32, f32),

    series: Option<Detail<Vec<Season>>>,
    epg: Option<Detail<Vec<EpgEntry>>>,

    form: Option<SourceForm>,
    show_settings: bool,
    confirm_delete: Option<String>,
    status: Option<(String, bool)>,
    focus_search: bool,
    /// Columnas de la cuadrícula de pósters en el último fotograma.
    grid_cols: usize,
    logos: LogoCache,
    brand: egui::TextureHandle,
    /// Reproducción integrada en curso.
    playback: Option<Playback>,
    /// La ventana estaba maximizada antes de pasar a pantalla completa.
    maximized_before_full: bool,
    /// Peticiones de los controles del vídeo, aplicadas al final del fotograma.
    player_requests: Vec<playback::Request>,
    dev: DevOptions,
    dev_frames: u32,
}

const ROW_H: f32 = 52.0;

impl IptvApp {
    pub fn new(cc: &eframe::CreationContext<'_>, dev: DevOptions) -> Self {
        // Si se cerró viendo un vídeo a pantalla completa, eframe restaura la
        // ventana así; sin vídeo no tiene sentido.
        cc.egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::install_fonts(&cc.egui_ctx);

        let mut s: Settings = cc
            .storage
            .and_then(|st| eframe::get_value(st, eframe::APP_KEY))
            .unwrap_or_default();
        if let Some(demo) = &dev.demo {
            // Modo demo: configuración temporal, nunca se guarda.
            s = Settings {
                sources: vec![Source {
                    id: "demo".into(),
                    name: "Lista de demostración".into(),
                    kind: SourceKind::M3u {
                        location: demo.clone(),
                    },
                }],
                active: Some("demo".into()),
                dark: !dev.light,
                ..Default::default()
            };
        }
        if dev.play.is_some() {
            // Las pruebas automáticas no deben sonar por los altavoces.
            s.muted = true;
        }
        if dev.view.as_deref() == Some("welcome") {
            s.sources.clear();
        }
        theme::apply(&cc.egui_ctx, s.dark);

        // La 0.1.0 usaba «iptv-rs/x.y.z», que algunos proveedores rechazan.
        if s.user_agent.trim().is_empty() || s.user_agent.starts_with("iptv-rs/") {
            s.user_agent = net::DEFAULT_USER_AGENT.to_owned();
        }

        if s.active
            .as_ref()
            .is_none_or(|id| !s.sources.iter().any(|x| &x.id == id))
        {
            s.active = s.sources.first().map(|x| x.id.clone());
        }

        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            s,
            tx,
            rx,
            detected: Detected::scan(),
            library: None,
            account: None,
            load: LoadState::Idle,
            generation: 0,
            tab: Kind::Live,
            group: GroupSel::All,
            search: String::new(),
            filtered: Vec::new(),
            fav_count: 0,
            dirty: true,
            selected: None,
            scroll_to_row: None,
            list_view: (0.0, 0.0),
            series: None,
            epg: None,
            form: None,
            show_settings: false,
            confirm_delete: None,
            status: None,
            focus_search: false,
            grid_cols: 1,
            logos: LogoCache::default(),
            brand: widgets::brand_texture(&cc.egui_ctx),
            dev,
            playback: None,
            maximized_before_full: false,
            player_requests: Vec::new(),
            dev_frames: 0,
        };
        app.start_load(&cc.egui_ctx);
        app
    }

    fn active_source(&self) -> Option<&Source> {
        let id = self.s.active.as_ref()?;
        self.s.sources.iter().find(|x| &x.id == id)
    }

    fn favorites(&self) -> Option<&BTreeSet<String>> {
        self.s.favorites.get(self.s.active.as_ref()?)
    }

    fn is_fav(&self, item_id: &str) -> bool {
        self.favorites().is_some_and(|f| f.contains(item_id))
    }

    // ---------------------------------------------------------------- carga

    fn start_load(&mut self, ctx: &egui::Context) {
        let Some(src) = self.active_source().cloned() else {
            return;
        };
        self.generation += 1;
        let generation = self.generation;
        self.load = LoadState::Loading;
        self.library = None;
        self.account = None;
        self.selected = None;
        self.series = None;
        self.epg = None;
        self.filtered.clear();
        self.group = GroupSel::All;
        self.logos.clear(ctx);
        if let Some(pb) = &mut self.playback {
            // Los índices de la biblioteca cambian al recargar.
            pb.media.item = None;
        }

        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let ua = self.s.user_agent.clone();
        std::thread::spawn(move || {
            let result = guarded(|| load_source(&src, &ua));
            let _ = tx.send(Msg::Loaded { generation, result });
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Loaded { generation, result } => {
                    if generation != self.generation {
                        continue; // resultado de una carga anterior
                    }
                    match result {
                        Ok(loaded) => {
                            let lib = loaded.library;
                            let summary = summary(lib.counts);
                            if lib.counts[self.tab.idx()] == 0 {
                                self.tab = Kind::ALL
                                    .into_iter()
                                    .find(|k| lib.counts[k.idx()] > 0)
                                    .unwrap_or(Kind::Live);
                            }
                            self.library = Some(lib);
                            self.account = loaded.account;
                            self.load = LoadState::Idle;
                            self.dirty = true;
                            self.status = Some(if loaded.warnings.is_empty() {
                                (format!("Cargado: {summary}"), false)
                            } else {
                                (
                                    format!(
                                        "Cargado: {summary}. Avisos: {}",
                                        loaded.warnings.join("; ")
                                    ),
                                    true,
                                )
                            });
                        }
                        Err(e) => self.load = LoadState::Failed(e),
                    }
                }
                Msg::Series { item_id, result } => {
                    if let Some(d) = self.series.as_mut().filter(|d| d.item_id == item_id) {
                        d.data = Some(result);
                    }
                }
                Msg::Epg { item_id, result } => {
                    if let Some(d) = self.epg.as_mut().filter(|d| d.item_id == item_id) {
                        d.data = Some(result);
                    }
                }
            }
        }
    }

    fn refilter(&mut self) {
        self.dirty = false;
        self.filtered.clear();
        self.fav_count = 0;
        let Some(lib) = &self.library else { return };
        let empty = BTreeSet::new();
        let favs = self
            .s
            .active
            .as_ref()
            .and_then(|id| self.s.favorites.get(id))
            .unwrap_or(&empty);
        let query = fold(self.search.trim());
        let terms: Vec<&str> = query.split_whitespace().collect();

        for (i, it) in lib.items.iter().enumerate() {
            if it.kind != self.tab {
                continue;
            }
            let fav = favs.contains(&it.id);
            if fav {
                self.fav_count += 1;
            }
            let in_group = match &self.group {
                GroupSel::All => true,
                GroupSel::Favorites => fav,
                GroupSel::Named(g) => &it.group == g,
            };
            if in_group && terms.iter().all(|t| it.name_lc.contains(t)) {
                self.filtered.push(i);
            }
        }
    }

    // ------------------------------------------------------------ acciones

    fn select(&mut self, idx: usize, ctx: &egui::Context) {
        if self.selected == Some(idx) {
            return;
        }
        self.selected = Some(idx);
        self.series = None;
        self.epg = None;

        let creds = self.active_source().and_then(Source::creds);
        let Some(item) = self.library.as_ref().and_then(|l| l.items.get(idx)) else {
            return;
        };
        let (Some(creds), Some(xid)) = (creds, item.xtream_id.clone()) else {
            return;
        };
        let item_id = item.id.clone();
        let kind = item.kind;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let ua = self.s.user_agent.clone();

        match kind {
            Kind::Series => {
                self.series = Some(Detail {
                    item_id: item_id.clone(),
                    data: None,
                });
                std::thread::spawn(move || {
                    let result = guarded(|| xtream::series_info(&net::agent(&ua), &creds, &xid));
                    let _ = tx.send(Msg::Series { item_id, result });
                    ctx.request_repaint();
                });
            }
            Kind::Live => {
                self.epg = Some(Detail {
                    item_id: item_id.clone(),
                    data: None,
                });
                std::thread::spawn(move || {
                    let result = guarded(|| xtream::short_epg(&net::agent(&ua), &creds, &xid));
                    let _ = tx.send(Msg::Epg { item_id, result });
                    ctx.request_repaint();
                });
            }
            Kind::Movie => {}
        }
    }

    /// Reproduce dentro de la app si se puede; si no, en un programa aparte.
    fn play(&mut self, media: playback::Media, ctx: &egui::Context) {
        if self.s.player == PlayerChoice::Auto {
            match vlc::engine(self.detected.vlc.as_deref()) {
                Ok(engine) => {
                    let (layout, before_full) = match &self.playback {
                        Some(pb) => (pb.layout, pb.before_full),
                        None if media.live => (PlayerLayout::Mini, PlayerLayout::Mini),
                        None => (PlayerLayout::Large, PlayerLayout::Large),
                    };
                    self.status = Some((format!("Reproduciendo «{}»", media.title), false));
                    let mut pb = Playback::new(engine, media, &self.s.user_agent, layout, ctx);
                    pb.before_full = before_full;
                    pb.force_controls = self.dev.play.is_some();
                    self.playback = Some(pb);
                    return;
                }
                Err(e) if self.detected.mpv.is_none() && self.detected.vlc.is_none() => {
                    self.status = Some((e.to_owned(), true));
                    return;
                }
                // Sin motor integrado: se abre mpv o VLC aparte.
                Err(_) => {}
            }
        }
        self.close_playback(ctx);
        self.play_external(&media.title, &media.url, &media.headers);
    }

    fn play_external(&mut self, title: &str, url: &str, headers: &StreamHeaders) {
        self.status = Some(
            match player::play(
                self.s.player,
                &self.s.player_path,
                &self.detected,
                url,
                title,
                headers,
            ) {
                Ok(name) => (format!("Reproduciendo «{title}» en {name}"), false),
                Err(e) => (e, true),
            },
        );
    }

    fn play_item(&mut self, idx: usize, ctx: &egui::Context) {
        let Some(item) = self.library.as_ref().and_then(|l| l.items.get(idx)) else {
            return;
        };
        match item.url.clone() {
            Some(url) => {
                let media = playback::Media {
                    title: item.name.clone(),
                    subtitle: item.group.clone(),
                    number: Some(item.num),
                    live: item.kind == Kind::Live,
                    item: Some(idx),
                    url,
                    headers: item.headers.clone(),
                };
                self.play(media, ctx);
            }
            None => {
                self.status = Some(("Elige un episodio en el panel de la derecha.".into(), false));
            }
        }
    }

    fn toggle_fav(&mut self, item_id: String) {
        let Some(src) = self.s.active.clone() else {
            return;
        };
        let set = self.s.favorites.entry(src).or_default();
        if !set.remove(&item_id) {
            set.insert(item_id);
        }
        self.dirty = true;
    }

    fn apply(&mut self, actions: Vec<Action>, ctx: &egui::Context) {
        for a in actions {
            match a {
                Action::Select(i) => self.select(i, ctx),
                Action::Play(i) => {
                    self.select(i, ctx);
                    self.play_item(i, ctx);
                }
                Action::ToggleFav(id) => self.toggle_fav(id),
                Action::CopyUrl(i) => {
                    if let Some(url) = self
                        .library
                        .as_ref()
                        .and_then(|l| l.items.get(i))
                        .and_then(|it| it.url.clone())
                    {
                        ctx.copy_text(url);
                        self.status = Some(("URL copiada al portapapeles".into(), false));
                    }
                }
                Action::PlayUrl { title, url } => {
                    let series = self
                        .selected
                        .and_then(|i| self.library.as_ref().and_then(|l| l.items.get(i)))
                        .map(|it| it.name.clone())
                        .unwrap_or_default();
                    let media = playback::Media {
                        title,
                        subtitle: series,
                        number: None,
                        live: false,
                        item: self.selected,
                        url,
                        headers: StreamHeaders::default(),
                    };
                    self.play(media, ctx);
                }
            }
        }
    }

    /// Modo captura (`IPTV_SCREENSHOT`): selecciona un canal y guarda la ventana.
    fn dev_tick(&mut self, ctx: &egui::Context) {
        let Some(out) = self.dev.screenshot.clone() else {
            return;
        };
        ctx.request_repaint();
        let ready = self.library.is_some()
            || matches!(self.load, LoadState::Failed(_))
            || self.s.sources.is_empty();
        if !ready {
            return;
        }
        self.dev_frames += 1;
        if self.dev_frames == 3 {
            match self.dev.view.as_deref() {
                Some("form") => {
                    self.form = Some(SourceForm {
                        xtream: true,
                        server: "http://proveedor.example:8080".into(),
                        username: "usuario".into(),
                        password: "secreto".into(),
                        ..Default::default()
                    })
                }
                Some("settings") => self.show_settings = true,
                Some("movies") => self.tab = Kind::Movie,
                Some("series") => self.tab = Kind::Series,
                _ => {}
            }
            self.dirty = true;
        }
        if self.dev_frames == 5
            && let Some(&idx) = self.filtered.get(1).or(self.filtered.first())
        {
            self.select(idx, ctx);
            self.toggle_fav(
                self.library
                    .as_ref()
                    .map(|l| l.items[idx].id.clone())
                    .unwrap_or_default(),
            );
        }
        if let Some(mode) = self.dev.play.clone() {
            if self.dev_frames == 8
                && let Some(idx) = self.selected
            {
                self.play_item(idx, ctx);
                let layout = match mode.as_str() {
                    "large" => PlayerLayout::Large,
                    "full" => PlayerLayout::Full,
                    _ => PlayerLayout::Mini,
                };
                self.set_player_layout(layout, ctx);
            }
            // Espera a tener imagen o un error definitivo (máx. ~60 s).
            let settled = self.playback.as_ref().is_some_and(Playback::settled);
            if self.dev_frames > 8 && (settled || self.dev_frames > 3600) {
                self.dev.play = None;
                self.dev_frames = 140;
            }
            return;
        }
        if self.dev_frames == 150 {
            dev::capture(ctx, out);
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (find, down, up, left, right, enter, esc) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(Key::F),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Escape),
            )
        });
        if self.form.is_some() || self.show_settings || self.confirm_delete.is_some() {
            return;
        }
        if self.player_keys(ctx, (up, down, left, right, esc)) {
            return;
        }
        if find {
            self.focus_search = true;
        }
        if esc && !self.search.is_empty() {
            self.search.clear();
            self.dirty = true;
        }
        // En la cuadrícula, ↑↓ saltan una fila y ←→ un póster (salvo si se
        // está escribiendo, para no robar las flechas al cuadro de texto).
        let grid = self.tab != Kind::Live;
        let cols = if grid { self.grid_cols.max(1) } else { 1 };
        let typing = ctx.text_edit_focused();
        let delta: isize = if down {
            cols as isize
        } else if up {
            -(cols as isize)
        } else if grid && right && !typing {
            1
        } else if grid && left && !typing {
            -1
        } else {
            0
        };
        let n = self.filtered.len();
        if n > 0 && delta != 0 {
            let cur = self
                .selected
                .and_then(|idx| self.filtered.iter().position(|&i| i == idx));
            let next = match cur {
                None => 0,
                Some(c) => (c as isize + delta).clamp(0, n as isize - 1) as usize,
            };
            self.select(self.filtered[next], ctx);
            self.scroll_to_row = Some(next / cols);
        }
        if enter && let Some(i) = self.selected {
            self.play_item(i, ctx);
        }
    }
}

impl IptvApp {
    // ------------------------------------------------------------ reproductor

    /// Teclas del reproductor. Devuelve `true` si se han usado (en grande o a
    /// pantalla completa las flechas son del vídeo, no de la lista).
    fn player_keys(
        &mut self,
        ctx: &egui::Context,
        (up, down, left, right, esc): (bool, bool, bool, bool, bool),
    ) -> bool {
        if ctx.text_edit_focused() {
            return false;
        }
        let Some(pb) = &mut self.playback else {
            return false;
        };
        let (space, f, m) = ctx.input(|i| {
            (
                i.key_pressed(Key::Space),
                i.key_pressed(Key::F) && !i.modifiers.command,
                i.key_pressed(Key::M) && !i.modifiers.command,
            )
        });
        let layout = pb.layout;
        if space {
            pb.toggle_pause();
        }
        if m {
            self.s.muted = !self.s.muted;
            pb.apply_audio(self.s.volume, self.s.muted);
        }
        if f {
            let target = if layout == PlayerLayout::Full {
                pb.before_full
            } else {
                PlayerLayout::Full
            };
            self.player_requests
                .push(playback::Request::SetLayout(target));
        }
        if layout == PlayerLayout::Mini {
            return space || f || m;
        }
        if esc {
            let target = if layout == PlayerLayout::Full {
                pb.before_full
            } else {
                PlayerLayout::Mini
            };
            self.player_requests
                .push(playback::Request::SetLayout(target));
        }
        if pb.media.live {
            // Como con un mando: arriba y abajo cambian de canal.
            if up || down {
                self.zap(if down { 1 } else { -1 }, ctx);
            }
        } else {
            if left || right {
                pb.seek_by(if right { 10_000 } else { -10_000 });
            }
            if up || down {
                let v = i16::from(self.s.volume) + if up { 5 } else { -5 };
                self.s.volume = v.clamp(0, 100) as u8;
                self.s.muted = false;
                pb.apply_audio(self.s.volume, self.s.muted);
            }
        }
        true
    }

    /// Canal anterior o siguiente de la lista visible.
    fn zap(&mut self, delta: isize, ctx: &egui::Context) {
        let Some(cur) = self.playback.as_ref().and_then(|pb| pb.media.item) else {
            return;
        };
        let Some(pos) = self.filtered.iter().position(|&i| i == cur) else {
            return;
        };
        let next = (pos as isize + delta).clamp(0, self.filtered.len() as isize - 1) as usize;
        if next != pos {
            let idx = self.filtered[next];
            self.select(idx, ctx);
            self.scroll_to_row = Some(next);
            self.play_item(idx, ctx);
        }
    }

    /// Dibuja el vídeo en `rect` y guarda lo que pidan sus controles.
    fn player_view(&mut self, ui: &mut egui::Ui, rect: Rect, p: &Palette) {
        // El mismo orden que usa `player::play` en modo automático.
        let external = if self.detected.mpv.is_some() {
            Some("mpv")
        } else if self.detected.vlc.is_some() {
            Some("VLC")
        } else {
            None
        };
        if let Some(pb) = &mut self.playback {
            let req = pb.ui(ui, rect, p, &mut self.s.volume, &mut self.s.muted, external);
            self.player_requests.extend(req);
        }
    }

    fn handle_player_requests(&mut self, ctx: &egui::Context) {
        for r in std::mem::take(&mut self.player_requests) {
            match r {
                playback::Request::Close => self.close_playback(ctx),
                playback::Request::Retry => {
                    if let Some(pb) = &mut self.playback {
                        pb.retry(ctx);
                    }
                }
                playback::Request::External => {
                    if let Some(pb) = &self.playback {
                        let (title, url, headers) = (
                            pb.media.title.clone(),
                            pb.media.url.clone(),
                            pb.media.headers.clone(),
                        );
                        self.close_playback(ctx);
                        self.play_external(&title, &url, &headers);
                    }
                }
                playback::Request::SetLayout(l) => self.set_player_layout(l, ctx),
            }
        }
    }

    fn set_player_layout(&mut self, layout: PlayerLayout, ctx: &egui::Context) {
        let Some(pb) = &mut self.playback else {
            return;
        };
        if pb.layout == layout {
            return;
        }
        let was_full = pb.layout == PlayerLayout::Full;
        if layout == PlayerLayout::Full {
            pb.before_full = pb.layout;
        }
        pb.layout = layout;
        if layout == PlayerLayout::Full {
            self.maximized_before_full = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        } else if was_full {
            self.leave_fullscreen(ctx);
        }
    }

    fn leave_fullscreen(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        if self.maximized_before_full {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }

    fn close_playback(&mut self, ctx: &egui::Context) {
        let Some(pb) = self.playback.take() else {
            return;
        };
        if pb.layout == PlayerLayout::Full {
            self.leave_fullscreen(ctx);
        }
        self.status = None;
    }
}

fn load_source(src: &Source, user_agent: &str) -> Result<Loaded, String> {
    let agent = net::agent(user_agent);
    match &src.kind {
        SourceKind::M3u { location } => {
            let loc = location.trim();
            let text = if loc.starts_with("http://") || loc.starts_with("https://") {
                net::get_text(&agent, loc)?
            } else {
                let bytes =
                    std::fs::read(loc).map_err(|e| format!("No se pudo abrir «{loc}»: {e}"))?;
                decode_text(&bytes)
            };
            // Una M3U nunca empieza por «<» (página web) ni por «{»/«[» (JSON).
            if text.trim_start().starts_with(['<', '{', '[']) {
                return Err(not_a_playlist(&text));
            }
            let playlist = m3u::parse(&text);
            if playlist.items.is_empty() {
                return Err(not_a_playlist(&text));
            }
            Ok(Loaded {
                library: Library::build(playlist.items, Default::default()),
                account: None,
                warnings: Vec::new(),
            })
        }
        SourceKind::Xtream { .. } => {
            let creds = src.creds().expect("fuente Xtream");
            let x = xtream::load(&agent, &creds)?;
            Ok(Loaded {
                library: Library::build(x.items, x.category_order),
                account: Some(x.account),
                warnings: x.warnings,
            })
        }
    }
}

/// Explica por qué un enlace no devolvió canales, según lo que devolvió.
fn not_a_playlist(text: &str) -> String {
    let start = text.trim_start();
    let lower: String = start.chars().take(200).collect::<String>().to_lowercase();
    if start.is_empty() {
        "El enlace no devolvió nada. Comprueba que la suscripción siga activa.".into()
    } else if lower.starts_with('<') || lower.contains("<html") {
        "El enlace abre una página web, no una lista M3U. Revisa el enlace.".into()
    } else if lower.starts_with('{') || lower.starts_with('[') {
        "El enlace devuelve datos de un servidor, no una lista M3U. Si tienes usuario y \
         contraseña, añádela como cuenta Xtream Codes."
            .into()
    } else {
        "La lista no contiene canales. ¿Es un fichero M3U válido?".into()
    }
}

/// Ejecuta trabajo de fondo sin dejar la interfaz esperando para siempre:
/// si algo entra en pánico, se convierte en un error visible.
fn guarded<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| {
        Err(match crate::error_log() {
            Some(path) => format!(
                "Error inesperado al leer la fuente. Los detalles están en {}.",
                path.display()
            ),
            None => "Error inesperado al leer la fuente.".into(),
        })
    })
}

// ---------------------------------------------------------------------------
// Dibujo
// ---------------------------------------------------------------------------

impl eframe::App for IptvApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll();
        self.handle_keys(&ctx);
        if self.dirty {
            self.refilter();
        }
        if let Some(pb) = &mut self.playback {
            pb.tick(&ctx, self.s.volume, self.s.muted);
        }
        let p = theme::palette(self.s.dark);
        let has_library = self.library.is_some();
        let layout = self.playback.as_ref().map(|pb| pb.layout);

        if layout == Some(PlayerLayout::Full) {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(Color32::BLACK))
                .show(ui, |ui| {
                    let rect = ui.max_rect();
                    self.player_view(ui, rect, &p);
                });
            self.handle_player_requests(&ctx);
            self.dev_tick(&ctx);
            return;
        }

        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(Margin {
                        left: 16,
                        right: 16,
                        top: 10,
                        bottom: if has_library { 0 } else { 10 },
                    })
                    .stroke(Stroke::new(1.0, p.stroke)),
            )
            .show(ui, |ui| self.top_bar(ui, &p));

        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(Margin::symmetric(16, 7))
                    .stroke(Stroke::new(1.0, p.stroke)),
            )
            .show(ui, |ui| self.status_bar(ui, &p));

        if layout == Some(PlayerLayout::Large) {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(Color32::BLACK))
                .show(ui, |ui| {
                    let rect = ui.max_rect();
                    self.player_view(ui, rect, &p);
                });
        } else if has_library {
            egui::Panel::left("groups")
                .resizable(true)
                .default_size(244.0)
                .size_range(180.0..=420.0)
                .frame(
                    egui::Frame::new()
                        .fill(p.panel)
                        .inner_margin(Margin::symmetric(10, 14))
                        .stroke(Stroke::new(1.0, p.stroke)),
                )
                .show(ui, |ui| self.groups_panel(ui, &p));

            egui::Panel::right("details")
                .resizable(true)
                .default_size(360.0)
                .size_range(300.0..=620.0)
                .frame(
                    egui::Frame::new()
                        .fill(p.panel)
                        .inner_margin(Margin::same(18))
                        .stroke(Stroke::new(1.0, p.stroke)),
                )
                .show(ui, |ui| self.details_panel(ui, &p));
        }

        if layout != Some(PlayerLayout::Large) {
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(p.bg)
                        .inner_margin(Margin::symmetric(16, 14)),
                )
                .show(ui, |ui| self.center(ui, &p));
        }

        self.source_dialog(&ctx, &p);
        self.settings_dialog(&ctx, &p);
        self.delete_dialog(&ctx, &p);
        self.handle_player_requests(&ctx);
        self.dev_tick(&ctx);
    }

    fn persist_egui_memory(&self) -> bool {
        !self.dev.active()
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.dev.active() {
            return;
        }
        eframe::set_value(storage, eframe::APP_KEY, &self.s);
    }
}

impl IptvApp {
    // ------------------------------------------------------------ barra superior

    fn top_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.set_min_height(CONTROL_H);
            // Marca: el mismo dibujo que el icono del programa.
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            widgets::rounded_image(ui.painter(), rect, 0, self.brand.id(), FULL_UV);
            ui.label(
                RichText::new("IPTV")
                    .font(theme::display_font(20.0))
                    .color(p.text),
            );
            ui.add_space(18.0);

            self.source_picker(ui, p, &ctx);

            let has_active = self.active_source().is_some();
            let loading = matches!(self.load, LoadState::Loading);
            ui.add_enabled_ui(has_active && !loading, |ui| {
                if widgets::icon_button(ui, Icon::Refresh, "Recargar la fuente", p).clicked() {
                    self.start_load(&ctx);
                }
            });
            ui.add_enabled_ui(has_active, |ui| {
                if widgets::icon_button(ui, Icon::Edit, "Editar la fuente", p).clicked()
                    && let Some(src) = self.active_source()
                {
                    self.form = Some(SourceForm::edit(src));
                }
                if widgets::icon_button(ui, Icon::Trash, "Eliminar la fuente", p).clicked() {
                    self.confirm_delete = self.s.active.clone();
                }
            });
            ui.add_space(4.0);
            if widgets::button(ui, Some(Icon::Plus), "Añadir fuente", Tone::Secondary, p).clicked()
            {
                self.form = Some(SourceForm::default());
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::Settings, "Ajustes", p).clicked() {
                    self.show_settings = true;
                    self.detected = Detected::scan();
                }
                let (icon, tip) = if self.s.dark {
                    (Icon::Sun, "Usar el tema claro")
                } else {
                    (Icon::Moon, "Usar el tema oscuro")
                };
                if widgets::icon_button(ui, icon, tip, p).clicked() {
                    self.s.dark = !self.s.dark;
                    theme::apply(&ctx, self.s.dark);
                }
            });
        });

        let Some(counts) = self.library.as_ref().map(|l| l.counts) else {
            return;
        };
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for kind in Kind::ALL {
                let n = counts[kind.idx()];
                if n == 0 && kind != Kind::Live {
                    continue;
                }
                let resp = widgets::tab(
                    ui,
                    kind_icon(kind),
                    kind.label(),
                    &thousands(n),
                    self.tab == kind,
                    p,
                );
                if resp.clicked() && self.tab != kind {
                    self.tab = kind;
                    self.group = GroupSel::All;
                    self.dirty = true;
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let width = ui.available_width().clamp(160.0, 340.0);
                let hint = match self.tab {
                    Kind::Live => "Buscar canales",
                    Kind::Movie => "Buscar películas",
                    Kind::Series => "Buscar series",
                };
                let focus = std::mem::take(&mut self.focus_search);
                if widgets::search_field(ui, &mut self.search, hint, width, focus, p) {
                    self.dirty = true;
                }
            });
        });
    }

    /// Selector de fuente: botón con menú desplegable.
    fn source_picker(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        let (name, badge) = match self.active_source() {
            Some(s) => (s.name.clone(), s.badge()),
            None => ("Sin fuentes".to_owned(), ""),
        };
        let (rect, resp) = ui.allocate_exact_size(vec2(260.0, CONTROL_H), Sense::click());
        let hot = resp.hovered() || resp.has_focus();
        let painter = ui.painter();
        painter.rect(
            rect,
            widgets::RADIUS,
            if hot { p.surface_hover } else { p.surface },
            Stroke::new(1.0, if hot { p.text_faint } else { p.stroke }),
            StrokeKind::Inside,
        );
        let cy = rect.center().y;
        icons::paint(
            painter,
            Rect::from_center_size(pos2(rect.left() + 20.0, cy), vec2(16.0, 16.0)),
            Icon::Signal,
            p.text_weak,
        );
        icons::paint(
            painter,
            Rect::from_center_size(pos2(rect.right() - 18.0, cy), vec2(14.0, 14.0)),
            Icon::ChevronDown,
            p.text_weak,
        );
        let badge_g = widgets::layout(ui, badge, FontId::proportional(12.0));
        let badge_x = rect.right() - 34.0 - badge_g.size().x;
        let name_x = rect.left() + 38.0;
        let name_g = widgets::truncated(
            ui,
            &name,
            theme::semibold_font(14.0),
            (badge_x - 10.0 - name_x).max(20.0),
        );
        let painter = ui.painter();
        painter.galley(pos2(name_x, cy - name_g.size().y / 2.0), name_g, p.text);
        painter.galley(
            pos2(badge_x, cy - badge_g.size().y / 2.0),
            badge_g,
            p.text_weak,
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Fuente: {name}"))
        });

        let mut switch_to = None;
        egui::Popup::menu(&resp)
            .width(rect.width())
            .gap(4.0)
            .show(|ui| {
                ui.set_min_width(rect.width() - 12.0);
                if self.s.sources.is_empty() {
                    ui.label(
                        RichText::new("Todavía no has añadido ninguna fuente").color(p.text_weak),
                    );
                }
                for src in &self.s.sources {
                    let selected = self.s.active.as_ref() == Some(&src.id);
                    if menu_row(ui, &src.name, src.badge(), selected, p).clicked() && !selected {
                        switch_to = Some(src.id.clone());
                    }
                }
            });
        if let Some(id) = switch_to {
            self.s.active = Some(id);
            self.start_load(ctx);
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let playback_error = self
                .playback
                .as_ref()
                .and_then(|pb| pb.error())
                .map(|e| (e.to_owned(), true));
            match playback_error.as_ref().or(self.status.as_ref()) {
                Some((msg, true)) => {
                    inline_icon(ui, Icon::Warning, 14.0, p.danger);
                    ui.label(RichText::new(msg).size(12.5).color(p.danger));
                }
                Some((msg, false)) => {
                    ui.label(RichText::new(msg).size(12.5).color(p.text_weak));
                }
                None => {
                    ui.label(RichText::new("Listo").size(12.5).color(p.text_weak));
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                ui.label(
                    RichText::new(format!("Reproductor: {}", self.player_name()))
                        .size(12.5)
                        .color(p.text_weak),
                );
                if let Some(acc) = &self.account {
                    ui.label(
                        RichText::new(format!(
                            "Conexiones: {} de {}",
                            acc.active_cons, acc.max_connections
                        ))
                        .size(12.5)
                        .color(p.text_weak),
                    );
                    if let Some(exp) = &acc.expires {
                        ui.label(
                            RichText::new(format!("Caduca el {exp}"))
                                .size(12.5)
                                .color(p.text_weak),
                        );
                    }
                    let active = acc.status.eq_ignore_ascii_case("active");
                    let (text, color) = if active {
                        ("Cuenta activa".to_owned(), p.ok)
                    } else {
                        (format!("Cuenta: {}", acc.status), p.danger)
                    };
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.label(RichText::new(text).size(12.5).color(color));
                        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.5, color);
                    });
                }
            });
        });
    }

    fn player_name(&self) -> &'static str {
        match self.s.player {
            PlayerChoice::Auto => {
                if self.detected.vlc.is_some() {
                    "integrado"
                } else if self.detected.mpv.is_some() {
                    "mpv"
                } else {
                    "no encontrado"
                }
            }
            PlayerChoice::Mpv => "mpv",
            PlayerChoice::Vlc => "VLC",
            PlayerChoice::Custom => "personalizado",
        }
    }

    // ------------------------------------------------------------- categorías

    fn groups_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(lib) = &self.library else { return };
        let total = lib.counts[self.tab.idx()];
        let mut clicked: Option<GroupSel> = None;

        ui.horizontal(|ui| {
            ui.add_space(8.0);
            widgets::section_label(ui, "Categorías", p);
        });
        egui::ScrollArea::vertical()
            .id_salt(("groups", self.tab.idx()))
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                if widgets::nav_row(
                    ui,
                    Some((Icon::List, p.text_weak)),
                    "Todos",
                    &thousands(total),
                    self.group == GroupSel::All,
                    p,
                )
                .clicked()
                {
                    clicked = Some(GroupSel::All);
                }
                let star = if self.fav_count > 0 {
                    (Icon::StarFilled, p.accent)
                } else {
                    (Icon::Star, p.text_weak)
                };
                if widgets::nav_row(
                    ui,
                    Some(star),
                    "Favoritos",
                    &thousands(self.fav_count),
                    self.group == GroupSel::Favorites,
                    p,
                )
                .clicked()
                {
                    clicked = Some(GroupSel::Favorites);
                }

                ui.add_space(8.0);
                let (line, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().hline(
                    line.x_range().shrink(10.0),
                    line.center().y,
                    Stroke::new(1.0, p.stroke),
                );
                ui.add_space(8.0);

                for (name, count) in &lib.groups[self.tab.idx()] {
                    let sel = matches!(&self.group, GroupSel::Named(g) if g == name);
                    if widgets::nav_row(ui, None, name, &thousands(*count), sel, p).clicked() {
                        clicked = Some(GroupSel::Named(name.clone()));
                    }
                }
            });

        if let Some(g) = clicked
            && g != self.group
        {
            self.group = g;
            self.dirty = true;
        }
    }

    // ---------------------------------------------------------------- centro

    fn center(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if self.s.sources.is_empty() {
            self.welcome(ui, p);
            return;
        }
        let source_name = self
            .active_source()
            .map(|s| s.name.clone())
            .unwrap_or_default();
        match &self.load {
            LoadState::Loading => {
                centered(ui, |ui| {
                    ui.add(egui::Spinner::new().size(34.0).color(p.accent));
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new(format!("Cargando «{source_name}»"))
                            .font(theme::display_font(20.0))
                            .color(p.text),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Las listas grandes pueden tardar unos segundos.")
                            .color(p.text_weak),
                    );
                });
                return;
            }
            LoadState::Failed(err) => {
                let err = err.clone();
                let ctx = ui.ctx().clone();
                centered(ui, |ui| {
                    widgets::empty_state(
                        ui,
                        Icon::Warning,
                        &format!("No se pudo cargar «{source_name}»"),
                        &err,
                        p,
                    );
                    ui.add_space(20.0);
                    centered_row(ui, 2.0 * 180.0 + 8.0, |ui| {
                        if widgets::button_sized(
                            ui,
                            Some(Icon::Refresh),
                            "Reintentar",
                            Tone::Primary,
                            Some(180.0),
                            p,
                        )
                        .clicked()
                        {
                            self.start_load(&ctx);
                        }
                        if widgets::button_sized(
                            ui,
                            Some(Icon::Edit),
                            "Editar la fuente",
                            Tone::Secondary,
                            Some(180.0),
                            p,
                        )
                        .clicked()
                            && let Some(src) = self.active_source()
                        {
                            self.form = Some(SourceForm::edit(src));
                        }
                    });
                });
                return;
            }
            LoadState::Idle => {}
        }
        if self.library.is_none() {
            return;
        }

        // Cabecera
        let title = match &self.group {
            GroupSel::All => self.tab.label().to_owned(),
            GroupSel::Favorites => "Favoritos".to_owned(),
            GroupSel::Named(g) => g.clone(),
        };
        let query = self.search.trim().to_owned();
        let count = if query.is_empty() {
            self.tab.count(self.filtered.len())
        } else if self.filtered.len() == 1 {
            format!("1 resultado para «{query}»")
        } else {
            format!(
                "{} resultados para «{query}»",
                thousands(self.filtered.len())
            )
        };
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(
                RichText::new(title)
                    .font(theme::display_font(22.0))
                    .color(p.text),
            );
            ui.add_space(6.0);
            ui.label(RichText::new(count).color(p.text_weak));
        });
        ui.add_space(10.0);

        if self.filtered.is_empty() {
            self.empty_results(ui, p, &query);
            return;
        }

        let actions = if self.tab == Kind::Live {
            self.channel_list(ui, p)
        } else {
            self.poster_grid(ui, p)
        };
        let ctx = ui.ctx().clone();
        self.apply(actions, &ctx);
    }

    fn empty_results(&mut self, ui: &mut egui::Ui, p: &Palette, query: &str) {
        let noun = match self.tab {
            Kind::Live => "canales",
            Kind::Movie => "películas",
            Kind::Series => "series",
        };
        centered(ui, |ui| {
            if !query.is_empty() {
                widgets::empty_state(
                    ui,
                    Icon::Search,
                    "Sin resultados",
                    &format!("No hay {noun} que contengan «{query}» en esta categoría."),
                    p,
                );
                ui.add_space(20.0);
                centered_row(ui, 190.0, |ui| {
                    if widgets::button_sized(
                        ui,
                        Some(Icon::Close),
                        "Borrar la búsqueda",
                        Tone::Secondary,
                        Some(190.0),
                        p,
                    )
                    .clicked()
                    {
                        self.search.clear();
                        self.dirty = true;
                    }
                });
            } else if self.group == GroupSel::Favorites {
                widgets::empty_state(
                    ui,
                    Icon::Star,
                    "Aún no tienes favoritos",
                    &format!(
                        "Pulsa la estrella de cualquiera de tus {noun} para tenerlo a mano aquí."
                    ),
                    p,
                );
                ui.add_space(20.0);
                centered_row(ui, 190.0, |ui| {
                    if widgets::button_sized(
                        ui,
                        Some(Icon::List),
                        match self.tab {
                            Kind::Live => "Ver todos los canales",
                            Kind::Movie => "Ver todas las películas",
                            Kind::Series => "Ver todas las series",
                        },
                        Tone::Secondary,
                        Some(190.0),
                        p,
                    )
                    .clicked()
                    {
                        self.group = GroupSel::All;
                        self.dirty = true;
                    }
                });
            } else {
                widgets::empty_state(
                    ui,
                    Icon::Folder,
                    "Categoría vacía",
                    &format!("Esta categoría no tiene {noun}."),
                    p,
                );
            }
        });
    }

    fn scroll_target(&mut self, row: usize, row_h: f32, spacing: f32) -> Option<f32> {
        let (offset, height) = self.list_view;
        let top = row as f32 * (row_h + spacing);
        if top < offset {
            Some(top)
        } else if top + row_h > offset + height {
            Some(top + row_h - height)
        } else {
            None
        }
    }

    fn channel_list(&mut self, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
        let mut actions = Vec::new();
        const SPACING: f32 = 2.0;
        let mut area = egui::ScrollArea::vertical()
            .id_salt("channel_list")
            .auto_shrink(false);
        if let Some(row) = self.scroll_to_row.take()
            && let Some(y) = self.scroll_target(row, ROW_H, SPACING)
        {
            area = area.vertical_scroll_offset(y);
        }

        let Some(lib) = &self.library else {
            return actions;
        };
        let empty = BTreeSet::new();
        let favs = self
            .s
            .active
            .as_ref()
            .and_then(|id| self.s.favorites.get(id))
            .unwrap_or(&empty);
        let show_group = !matches!(self.group, GroupSel::Named(_));
        let dark = self.s.dark;
        let show_logos = self.s.show_logos;
        let selected = self.selected;
        let logos = &mut self.logos;
        let filtered = &self.filtered;

        let out = ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = SPACING;
            area.show_rows(ui, ROW_H, filtered.len(), |ui, range| {
                for row in range {
                    let idx = filtered[row];
                    let item = &lib.items[idx];
                    let fav = favs.contains(&item.id);
                    let is_sel = selected == Some(idx);

                    let (rect, resp) = ui.allocate_exact_size(
                        vec2(ui.available_width() - 6.0, ROW_H),
                        Sense::click(),
                    );
                    let hot = resp.hovered();
                    let painter = ui.painter();
                    if is_sel {
                        painter.rect_filled(rect, 10, p.selected);
                    } else if hot {
                        painter.rect_filled(rect, 10, p.surface_hover);
                    }
                    if resp.has_focus() {
                        painter.rect_stroke(
                            rect,
                            10,
                            Stroke::new(1.5, p.accent),
                            StrokeKind::Inside,
                        );
                    }

                    // Número de canal (el elemento que da carácter a la lista).
                    let cy = rect.center().y;
                    painter.text(
                        pos2(rect.left() + 46.0, cy),
                        Align2::RIGHT_CENTER,
                        channel_number(item.num),
                        theme::display_font(16.0),
                        if is_sel { p.accent_text } else { p.text_weak },
                    );

                    let logo_rect =
                        Rect::from_min_size(pos2(rect.left() + 58.0, cy - 18.0), vec2(36.0, 36.0));
                    paint_thumb(ui, logos, logo_rect, item, p, dark, show_logos);

                    // Estrella y reproducir, con su propia zona clicable.
                    let star_rect =
                        Rect::from_center_size(pos2(rect.right() - 22.0, cy), vec2(30.0, 30.0));
                    let star = ui.interact(star_rect, resp.id.with("star"), Sense::click());
                    if fav || hot || is_sel || star.hovered() {
                        if star.hovered() {
                            ui.painter().rect_filled(star_rect, 7, p.surface);
                        }
                        let (icon, color) = if fav {
                            (Icon::StarFilled, p.accent)
                        } else if star.hovered() {
                            (Icon::Star, p.text)
                        } else {
                            (Icon::Star, p.text_weak)
                        };
                        icons::paint(ui.painter(), star_rect.shrink(7.0), icon, color);
                    }
                    if star
                        .on_hover_text(if fav {
                            "Quitar de favoritos"
                        } else {
                            "Añadir a favoritos"
                        })
                        .clicked()
                    {
                        actions.push(Action::ToggleFav(item.id.clone()));
                    }

                    let mut right = star_rect.left() - 4.0;
                    if hot && item.url.is_some() {
                        let play_rect =
                            Rect::from_center_size(pos2(right - 15.0, cy), vec2(30.0, 30.0));
                        let play = ui.interact(play_rect, resp.id.with("play"), Sense::click());
                        let fill = if play.hovered() { p.accent } else { p.surface };
                        let fg = if play.hovered() { p.on_accent } else { p.text };
                        ui.painter().rect_filled(play_rect, 7, fill);
                        icons::paint(ui.painter(), play_rect.shrink(8.0), Icon::Play, fg);
                        if play.on_hover_text("Reproducir").clicked() {
                            actions.push(Action::Play(idx));
                        }
                        right = play_rect.left() - 4.0;
                    }

                    // Nombre y categoría
                    let text_left = logo_rect.right() + 14.0;
                    let text_w = (right - 8.0 - text_left).max(20.0);
                    let name_font = if is_sel {
                        theme::semibold_font(14.5)
                    } else {
                        FontId::proportional(14.5)
                    };
                    let name = widgets::truncated(ui, &item.name, name_font, text_w);
                    let painter = ui.painter();
                    if show_group {
                        let sub =
                            widgets::truncated(ui, &item.group, FontId::proportional(12.5), text_w);
                        let name_h = name.size().y;
                        let y = cy - (name_h + sub.size().y) / 2.0;
                        painter.galley(pos2(text_left, y), name, p.text);
                        painter.galley(pos2(text_left, y + name_h), sub, p.text_weak);
                    } else {
                        painter.galley(pos2(text_left, cy - name.size().y / 2.0), name, p.text);
                    }

                    resp.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::ListItem, true, is_sel, &item.name)
                    });
                    if resp.double_clicked() {
                        actions.push(Action::Play(idx));
                    } else if resp.clicked() {
                        actions.push(Action::Select(idx));
                    }
                    item_menu(&resp, item, idx, fav, &mut actions);
                }
            })
        });
        let out = out.inner;
        self.list_view = (out.state.clamped_offset().y, out.inner_rect.height());
        actions
    }

    /// Películas y series: cuadrícula de pósters.
    fn poster_grid(&mut self, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
        let mut actions = Vec::new();
        const GAP: f32 = 18.0;
        const MIN_W: f32 = 150.0;
        let avail = ui.available_width() - 10.0;
        let cols = (((avail + GAP) / (MIN_W + GAP)).floor() as usize).max(1);
        let card_w = (avail - GAP * (cols - 1) as f32) / cols as f32;
        let poster_h = (card_w * 1.5).round();
        let row_h = poster_h + 50.0;
        let n = self.filtered.len();
        let rows = n.div_ceil(cols);
        self.grid_cols = cols;

        let mut area = egui::ScrollArea::vertical()
            .id_salt(("poster_grid", self.tab.idx()))
            .auto_shrink(false);
        if let Some(row) = self.scroll_to_row.take()
            && let Some(y) = self.scroll_target(row, row_h, GAP)
        {
            area = area.vertical_scroll_offset(y);
        }

        let Some(lib) = &self.library else {
            return actions;
        };
        let empty = BTreeSet::new();
        let favs = self
            .s
            .active
            .as_ref()
            .and_then(|id| self.s.favorites.get(id))
            .unwrap_or(&empty);
        let show_logos = self.s.show_logos;
        let selected = self.selected;
        let logos = &mut self.logos;
        let filtered = &self.filtered;

        let out = ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            area.show_rows(ui, row_h, rows, |ui, range| {
                for r in range {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        for c in 0..cols {
                            let Some(&idx) = filtered.get(r * cols + c) else {
                                break;
                            };
                            let item = &lib.items[idx];
                            let fav = favs.contains(&item.id);
                            let is_sel = selected == Some(idx);
                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(card_w, row_h), Sense::click());
                            let poster = Rect::from_min_size(rect.min, vec2(card_w, poster_h));
                            let hot = resp.hovered();

                            paint_poster(ui, logos, poster, item, p, show_logos);
                            let painter = ui.painter();
                            if hot {
                                painter.rect_filled(poster, 10, Color32::from_black_alpha(80));
                                if item.url.is_some() {
                                    let c = poster.center();
                                    painter.circle_filled(c, 26.0, p.accent);
                                    icons::paint(
                                        painter,
                                        Rect::from_center_size(
                                            c + vec2(2.0, 0.0),
                                            vec2(22.0, 22.0),
                                        ),
                                        Icon::Play,
                                        p.on_accent,
                                    );
                                }
                            }
                            if is_sel {
                                painter.rect_stroke(
                                    poster,
                                    10,
                                    Stroke::new(2.5, p.accent),
                                    StrokeKind::Outside,
                                );
                            } else if resp.has_focus() {
                                painter.rect_stroke(
                                    poster,
                                    10,
                                    Stroke::new(1.5, p.accent),
                                    StrokeKind::Outside,
                                );
                            }

                            // Favorito, arriba a la derecha.
                            let star_rect = Rect::from_center_size(
                                poster.right_top() + vec2(-20.0, 20.0),
                                vec2(30.0, 30.0),
                            );
                            let star = ui.interact(star_rect, resp.id.with("star"), Sense::click());
                            if fav || hot || star.hovered() {
                                let painter = ui.painter();
                                painter.circle_filled(
                                    star_rect.center(),
                                    15.0,
                                    Color32::from_black_alpha(if star.hovered() {
                                        200
                                    } else {
                                        150
                                    }),
                                );
                                let (icon, color) = if fav {
                                    (Icon::StarFilled, p.accent)
                                } else {
                                    (Icon::Star, Color32::WHITE)
                                };
                                icons::paint(painter, star_rect.shrink(8.0), icon, color);
                            }
                            if star
                                .on_hover_text(if fav {
                                    "Quitar de favoritos"
                                } else {
                                    "Añadir a favoritos"
                                })
                                .clicked()
                            {
                                actions.push(Action::ToggleFav(item.id.clone()));
                            }

                            // Título y categoría
                            let title_font = if is_sel {
                                theme::semibold_font(14.0)
                            } else {
                                FontId::proportional(14.0)
                            };
                            let title = widgets::truncated(ui, &item.name, title_font, card_w);
                            let sub = widgets::truncated(
                                ui,
                                &item.group,
                                FontId::proportional(12.5),
                                card_w,
                            );
                            let y = poster.bottom() + 10.0;
                            let title_h = title.size().y;
                            let painter = ui.painter();
                            painter.galley(pos2(rect.left(), y), title, p.text);
                            painter.galley(pos2(rect.left(), y + title_h), sub, p.text_weak);

                            resp.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::Role::ListItem,
                                    true,
                                    is_sel,
                                    &item.name,
                                )
                            });
                            if resp.double_clicked() {
                                actions.push(Action::Play(idx));
                            } else if resp.clicked() {
                                actions.push(Action::Select(idx));
                            }
                            item_menu(&resp, item, idx, fav, &mut actions);
                        }
                    });
                }
            })
        });
        let out = out.inner;
        self.list_view = (out.state.clamped_offset().y, out.inner_rect.height());
        actions
    }

    fn welcome(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let no_player = self.detected.mpv.is_none() && self.detected.vlc.is_none();
        centered(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(88.0, 88.0), Sense::hover());
            widgets::rounded_image(ui.painter(), rect, 0, self.brand.id(), FULL_UV);
            ui.add_space(22.0);
            ui.label(
                RichText::new("Añade tu primera fuente")
                    .font(theme::display_font(28.0))
                    .color(p.text),
            );
            ui.add_space(8.0);
            ui.scope(|ui| {
                ui.set_max_width(460.0);
                ui.label(
                    RichText::new(
                        "Usa el enlace M3U de tu proveedor, un archivo .m3u de tu equipo \
                         o los datos de una cuenta Xtream Codes.",
                    )
                    .size(15.0)
                    .color(p.text_weak),
                );
            });
            ui.add_space(26.0);
            centered_row(ui, 2.0 * 210.0 + 10.0, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if widgets::button_sized(
                    ui,
                    Some(Icon::File),
                    "Añadir lista M3U",
                    Tone::Primary,
                    Some(210.0),
                    p,
                )
                .clicked()
                {
                    self.form = Some(SourceForm::default());
                }
                if widgets::button_sized(
                    ui,
                    Some(Icon::Key),
                    "Añadir cuenta Xtream",
                    Tone::Secondary,
                    Some(210.0),
                    p,
                )
                .clicked()
                {
                    self.form = Some(SourceForm {
                        xtream: true,
                        ..Default::default()
                    });
                }
            });
            ui.add_space(30.0);
            if no_player {
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 470.0).max(0.0) / 2.0);
                    inline_icon(ui, Icon::Warning, 14.0, p.danger);
                    ui.label(
                        RichText::new(
                            "No se ha encontrado mpv ni VLC. Instala uno de los dos para reproducir.",
                        )
                        .size(13.0)
                        .color(p.danger),
                    );
                });
            } else {
                let text = if self.player_name() == "integrado" {
                    "Los canales se verán aquí mismo.".to_owned()
                } else {
                    format!("Los canales se abrirán en {}.", self.player_name())
                };
                ui.label(RichText::new(text).size(13.0).color(p.text_weak));
            }
        });
    }

    // ---------------------------------------------------------------- detalles

    fn details_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(idx) = self.selected else {
            let (icon, title, body) = match self.tab {
                Kind::Live => (
                    Icon::Tv,
                    "Elige un canal",
                    "Aquí verás su información y la guía. Doble clic o Intro para verlo.",
                ),
                Kind::Movie => (
                    Icon::Film,
                    "Elige una película",
                    "Aquí verás su ficha. Doble clic o Intro para verla.",
                ),
                Kind::Series => (
                    Icon::Series,
                    "Elige una serie",
                    "Aquí verás sus temporadas y episodios.",
                ),
            };
            centered(ui, |ui| widgets::empty_state(ui, icon, title, body, p));
            return;
        };
        let Some(item) = self
            .library
            .as_ref()
            .and_then(|l| l.items.get(idx))
            .cloned()
        else {
            return;
        };
        let fav = self.is_fav(&item.id);
        let mut actions = Vec::new();
        let show_logos = self.s.show_logos;

        egui::ScrollArea::vertical()
            .id_salt("details")
            .auto_shrink(false)
            .show(ui, |ui| {
                // "Pantalla": el vídeo si hay algo sonando; si no, el logo o
                // el póster.
                let w = ui.available_width();
                let playing = self.playback.is_some();
                let h = if item.kind == Kind::Live || playing {
                    (w * 9.0 / 16.0).round()
                } else {
                    (w * 0.78).round()
                };
                let (screen, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
                if playing {
                    self.player_view(ui, screen, p);
                } else {
                    paint_screen(ui, &mut self.logos, screen, &item, p, show_logos);
                }

                ui.add_space(16.0);
                ui.label(
                    RichText::new(&item.name)
                        .font(theme::display_font(23.0))
                        .color(p.text),
                );
                ui.add_space(2.0);
                ui.label(RichText::new(&item.group).color(p.text_weak));

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let tools = if item.url.is_some() { 2.0 } else { 1.0 };
                    let play_w = ui.available_width() - tools * (CONTROL_H + 8.0);
                    if item.url.is_some()
                        && widgets::button_sized(
                            ui,
                            Some(Icon::Play),
                            "Reproducir",
                            Tone::Primary,
                            Some(play_w),
                            p,
                        )
                        .clicked()
                    {
                        actions.push(Action::Play(idx));
                    }
                    let (icon, color, tip) = if fav {
                        (Icon::StarFilled, Some(p.accent), "Quitar de favoritos")
                    } else {
                        (Icon::Star, None, "Añadir a favoritos")
                    };
                    if widgets::tool_button(ui, icon, tip, color, p).clicked() {
                        actions.push(Action::ToggleFav(item.id.clone()));
                    }
                    if item.url.is_some()
                        && widgets::tool_button(ui, Icon::Copy, "Copiar la URL del stream", None, p)
                            .clicked()
                    {
                        actions.push(Action::CopyUrl(idx));
                    }
                    if item.url.is_none() {
                        ui.label(RichText::new("Elige un episodio para verlo.").color(p.text_weak));
                    }
                });

                if let Some(info) = &item.info {
                    ui.add_space(14.0);
                    ui.label(RichText::new(info).color(p.text_weak));
                }

                if item.kind == Kind::Live {
                    self.epg_section(ui, p);
                }
                if item.kind == Kind::Series {
                    self.series_section(ui, p, &mut actions);
                }
            });

        let ctx = ui.ctx().clone();
        self.apply(actions, &ctx);
    }

    fn epg_section(&self, ui: &mut egui::Ui, p: &Palette) {
        ui.add_space(24.0);
        widgets::section_label(ui, "Guía de programación", p);
        let Some(epg) = &self.epg else {
            widgets::help_text(
                ui,
                "La guía solo está disponible en las cuentas Xtream Codes por ahora.",
                p,
            );
            return;
        };
        match &epg.data {
            None => {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().color(p.text_weak));
                    ui.label(RichText::new("Cargando la guía…").color(p.text_weak));
                });
            }
            Some(Err(e)) => widgets::help_text(ui, e, p),
            Some(Ok(entries)) if entries.is_empty() => {
                widgets::help_text(ui, "Este canal no tiene guía de programación.", p);
            }
            Some(Ok(entries)) => {
                let now = now_unix();
                for e in entries {
                    let time = format!("{} – {}", e.start, e.end);
                    if let Some(progress) = e.progress(now) {
                        egui::Frame::new()
                            .fill(p.surface)
                            .stroke(Stroke::new(1.0, p.stroke))
                            .corner_radius(10)
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(0.0, 22.0), Sense::hover());
                                    let tag = widgets::paint_tag(
                                        ui,
                                        ui.painter(),
                                        r.left_top(),
                                        "Ahora",
                                        None,
                                        p.on_live,
                                        p.live,
                                    );
                                    ui.add_space(tag.width());
                                    ui.label(
                                        RichText::new(&time)
                                            .font(theme::display_font(14.0))
                                            .color(p.text_weak),
                                    );
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(&e.title)
                                        .font(theme::semibold_font(15.0))
                                        .color(p.text),
                                );
                                ui.add_space(8.0);
                                progress_bar(ui, progress, p);
                                if let Some(end) = e.end_ts {
                                    let mins = ((end - now).max(0) + 59) / 60;
                                    ui.add_space(4.0);
                                    widgets::help_text(ui, &format!("Quedan {mins} min"), p);
                                }
                                if !e.description.is_empty() {
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(&e.description).size(13.0).color(p.text_weak),
                                    );
                                }
                            });
                        ui.add_space(6.0);
                    } else {
                        ui.horizontal(|ui| {
                            ui.add_space(12.0);
                            let (r, _) = ui.allocate_exact_size(vec2(104.0, 26.0), Sense::hover());
                            ui.painter().text(
                                r.left_center(),
                                Align2::LEFT_CENTER,
                                &time,
                                theme::display_font(14.0),
                                p.text_weak,
                            );
                            let g = widgets::truncated(
                                ui,
                                &e.title,
                                FontId::proportional(14.0),
                                ui.available_width(),
                            );
                            let (r, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 26.0),
                                Sense::hover(),
                            );
                            ui.painter().galley(
                                pos2(r.left(), r.center().y - g.size().y / 2.0),
                                g,
                                p.text,
                            );
                        });
                    }
                }
            }
        }
    }

    fn series_section(&self, ui: &mut egui::Ui, p: &Palette, actions: &mut Vec<Action>) {
        let Some(series) = &self.series else { return };
        ui.add_space(24.0);
        widgets::section_label(ui, "Episodios", p);
        match &series.data {
            None => {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().color(p.text_weak));
                    ui.label(RichText::new("Cargando episodios…").color(p.text_weak));
                });
            }
            Some(Err(e)) => widgets::help_text(ui, e, p),
            Some(Ok(seasons)) if seasons.is_empty() => {
                widgets::help_text(ui, "Esta serie todavía no tiene episodios.", p);
            }
            Some(Ok(seasons)) => {
                for (i, season) in seasons.iter().enumerate() {
                    let n = season.episodes.len();
                    let header = format!(
                        "{}   ({} {})",
                        season.name,
                        n,
                        if n == 1 { "episodio" } else { "episodios" }
                    );
                    egui::CollapsingHeader::new(
                        RichText::new(header).font(theme::semibold_font(14.0)),
                    )
                    .id_salt(("season", &series.item_id, i))
                    .default_open(i == 0)
                    .show(ui, |ui| {
                        for ep in &season.episodes {
                            if episode_row(ui, &ep.title, p).clicked() {
                                actions.push(Action::PlayUrl {
                                    title: ep.title.clone(),
                                    url: ep.url.clone(),
                                });
                            }
                        }
                    });
                }
            }
        }
    }

    // ---------------------------------------------------------------- diálogos

    fn source_dialog(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(form) = &mut self.form else { return };
        let mut save = false;
        let mut cancel = false;

        let resp = egui::Modal::new(egui::Id::unique("source_form"))
            .frame(dialog_frame(p))
            .show(ctx, |ui| {
                ui.set_width(480.0);
                dialog_title(
                    ui,
                    if form.editing.is_some() {
                        "Editar fuente"
                    } else {
                        "Añadir fuente"
                    },
                    p,
                );
                ui.add_space(16.0);

                if let Some(i) = widgets::segmented(
                    ui,
                    "source_kind",
                    &[
                        (Some(Icon::File), "Lista M3U"),
                        (Some(Icon::Key), "Cuenta Xtream Codes"),
                    ],
                    usize::from(form.xtream),
                    p,
                ) {
                    form.xtream = i == 1;
                    form.error = None;
                }
                ui.add_space(18.0);

                widgets::field_label(ui, "Nombre", p);
                ui.add(widgets::text_field(
                    &mut form.name,
                    "Opcional, por ejemplo «Casa»",
                    p,
                ));
                ui.add_space(14.0);

                if form.xtream {
                    widgets::field_label(ui, "Servidor", p);
                    let r = ui.add(widgets::text_field(
                        &mut form.server,
                        "http://servidor:puerto",
                        p,
                    ));
                    if r.changed()
                        && form.server.contains("username=")
                        && let Some((s, u, pw)) = xtream::parse_get_php_link(&form.server)
                    {
                        form.server = s;
                        form.username = u;
                        form.password = pw;
                    }
                    ui.add_space(2.0);
                    widgets::help_text(
                        ui,
                        "Si pegas el enlace get.php completo, se rellenan el usuario y la contraseña.",
                        p,
                    );
                    ui.add_space(14.0);
                    ui.columns(2, |cols| {
                        widgets::field_label(&mut cols[0], "Usuario", p);
                        cols[0].add(widgets::text_field(&mut form.username, "", p));
                        widgets::field_label(&mut cols[1], "Contraseña", p);
                        cols[1].add(widgets::text_field(&mut form.password, "", p).password(true));
                    });
                    ui.add_space(14.0);
                    widgets::field_label(ui, "Formato de los canales en directo", p);
                    if let Some(i) = widgets::segmented(
                        ui,
                        "stream_format",
                        &[(None, "MPEG-TS (.ts)"), (None, "HLS (.m3u8)")],
                        usize::from(form.m3u8),
                        p,
                    ) {
                        form.m3u8 = i == 1;
                    }
                    ui.add_space(4.0);
                    widgets::help_text(ui, "Si los canales no se abren, prueba con el otro formato.", p);
                } else {
                    widgets::field_label(ui, "Enlace o archivo", p);
                    ui.horizontal(|ui| {
                        let w = ui.available_width() - 130.0;
                        ui.add(
                            widgets::text_field(&mut form.location, "https://…/lista.m3u", p)
                                .desired_width(w),
                        );
                        if widgets::button_sized(
                            ui,
                            Some(Icon::Folder),
                            "Examinar",
                            Tone::Secondary,
                            Some(ui.available_width()),
                            p,
                        )
                        .clicked()
                            && let Some(path) = rfd::FileDialog::new()
                                .add_filter("Listas M3U", &["m3u", "m3u8"])
                                .pick_file()
                        {
                            form.location = path.display().to_string();
                        }
                    });
                    ui.add_space(2.0);
                    widgets::help_text(
                        ui,
                        "Pega el enlace de tu proveedor o elige un archivo .m3u de tu equipo.",
                        p,
                    );
                }

                if let Some(err) = &form.error {
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        inline_icon(ui, Icon::Warning, 15.0, p.danger);
                        ui.label(RichText::new(err).color(p.danger));
                    });
                }

                ui.add_space(22.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, None, "Guardar y cargar", Tone::Primary, p).clicked() {
                        save = true;
                    }
                    if widgets::button(ui, None, "Cancelar", Tone::Secondary, p).clicked() {
                        cancel = true;
                    }
                });
            });

        if resp.should_close() && !save {
            cancel = true;
        }
        if cancel {
            self.form = None;
        } else if save {
            let form = self.form.take().expect("formulario abierto");
            if let Err(e) = self.apply_form(&form, ctx) {
                self.form = Some(SourceForm {
                    error: Some(e),
                    ..form
                });
            }
        }
    }

    fn apply_form(&mut self, f: &SourceForm, ctx: &egui::Context) -> Result<(), String> {
        let kind = if f.xtream {
            if f.server.trim().is_empty()
                || f.username.trim().is_empty()
                || f.password.trim().is_empty()
            {
                return Err("Rellena el servidor, el usuario y la contraseña.".into());
            }
            SourceKind::Xtream {
                server: xtream::normalize_server(&f.server),
                username: f.username.trim().to_owned(),
                password: f.password.trim().to_owned(),
                output: if f.m3u8 { "m3u8" } else { "ts" }.to_owned(),
            }
        } else {
            if f.location.trim().is_empty() {
                return Err("Indica el enlace o el archivo de la lista.".into());
            }
            SourceKind::M3u {
                location: f.location.trim().to_owned(),
            }
        };
        let name = if f.name.trim().is_empty() {
            default_name(&kind)
        } else {
            f.name.trim().to_owned()
        };

        let id = match &f.editing {
            Some(id) => {
                if let Some(src) = self.s.sources.iter_mut().find(|s| &s.id == id) {
                    src.name = name;
                    src.kind = kind;
                }
                id.clone()
            }
            None => {
                let id = new_id();
                self.s.sources.push(Source {
                    id: id.clone(),
                    name,
                    kind,
                });
                id
            }
        };
        self.s.active = Some(id);
        self.start_load(ctx);
        Ok(())
    }

    fn settings_dialog(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.show_settings {
            return;
        }
        let mut close = false;
        let mut theme_changed = false;

        let resp = egui::Modal::new(egui::Id::unique("settings"))
            .frame(dialog_frame(p))
            .show(ctx, |ui| {
                ui.set_width(500.0);
                dialog_title(ui, "Ajustes", p);
                ui.add_space(18.0);

                widgets::section_label(ui, "Reproductor", p);
                let found = |path: &Option<std::path::PathBuf>| match path {
                    Some(p) => p.display().to_string(),
                    None => "no encontrado".to_owned(),
                };
                ui.spacing_mut().item_spacing.y = 2.0;
                for (choice, name, detail) in [
                    (
                        PlayerChoice::Auto,
                        "Dentro de la app",
                        match vlc::engine(self.detected.vlc.as_deref()) {
                            Ok(engine) => format!(
                                "Motor de VLC {} ({})",
                                engine.version,
                                engine.dir.display()
                            ),
                            Err(_) => "Con el motor de VLC. Si no está, se abre mpv o VLC aparte."
                                .to_owned(),
                        },
                    ),
                    (PlayerChoice::Mpv, "mpv, en otra ventana", found(&self.detected.mpv)),
                    (PlayerChoice::Vlc, "VLC, en otra ventana", found(&self.detected.vlc)),
                    (PlayerChoice::Custom, "Otro programa", String::new()),
                ] {
                    if widgets::radio_row(ui, self.s.player == choice, name, &detail, p).clicked() {
                        self.s.player = choice;
                    }
                }
                ui.spacing_mut().item_spacing.y = 6.0;
                if self.s.player == PlayerChoice::Custom {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let w = ui.available_width() - 130.0;
                        ui.add(
                            widgets::text_field(&mut self.s.player_path, "Ruta al ejecutable", p)
                                .desired_width(w),
                        );
                        if widgets::button_sized(
                            ui,
                            Some(Icon::Folder),
                            "Examinar",
                            Tone::Secondary,
                            Some(ui.available_width()),
                            p,
                        )
                        .clicked()
                            && let Some(path) = rfd::FileDialog::new().pick_file()
                        {
                            self.s.player_path = path.display().to_string();
                        }
                    });
                }
                if self.s.player == PlayerChoice::Auto
                    && self.detected.vlc.is_some()
                    && let Err(e) = vlc::engine(self.detected.vlc.as_deref())
                {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        inline_icon(ui, Icon::Warning, 14.0, p.danger);
                        ui.label(RichText::new(e).size(13.0).color(p.danger));
                    });
                }
                if self.detected.mpv.is_none() && self.detected.vlc.is_none() {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        inline_icon(ui, Icon::Warning, 14.0, p.danger);
                        ui.label(
                            RichText::new("No se ha encontrado mpv ni VLC. Instala uno para reproducir.")
                                .size(13.0)
                                .color(p.danger),
                        );
                    });
                }

                ui.add_space(20.0);
                widgets::section_label(ui, "Apariencia", p);
                if let Some(i) = widgets::segmented(
                    ui,
                    "theme",
                    &[(Some(Icon::Moon), "Oscuro"), (Some(Icon::Sun), "Claro")],
                    usize::from(!self.s.dark),
                    p,
                ) {
                    self.s.dark = i == 0;
                    theme_changed = true;
                }
                ui.add_space(8.0);
                widgets::checkbox(ui, &mut self.s.show_logos, "Mostrar los logos y pósters", p);

                ui.add_space(20.0);
                widgets::section_label(ui, "Red", p);
                widgets::field_label(ui, "User-Agent", p);
                ui.add(widgets::text_field(
                    &mut self.s.user_agent,
                    net::DEFAULT_USER_AGENT,
                    p,
                ));
                ui.add_space(2.0);
                widgets::help_text(
                    ui,
                    "Algunos proveedores solo aceptan ciertos User-Agent. Vacío usa el de VLC. Se aplica al recargar la fuente.",
                    p,
                );

                ui.add_space(22.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, None, "Cerrar", Tone::Secondary, p).clicked() {
                        close = true;
                    }
                });
            });

        if theme_changed {
            theme::apply(ctx, self.s.dark);
        }
        if close || resp.should_close() {
            self.show_settings = false;
        }
    }

    fn delete_dialog(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(id) = self.confirm_delete.clone() else {
            return;
        };
        let name = self
            .s
            .sources
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let mut decision: Option<bool> = None;

        let resp = egui::Modal::new(egui::Id::unique("delete"))
            .frame(dialog_frame(p))
            .show(ctx, |ui| {
                ui.set_width(400.0);
                dialog_title(ui, &format!("¿Eliminar «{name}»?"), p);
                ui.add_space(8.0);
                ui.label(
                    RichText::new("También se borrarán sus favoritos. No se puede deshacer.")
                        .color(p.text_weak),
                );
                ui.add_space(22.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, Some(Icon::Trash), "Eliminar", Tone::Danger, p).clicked()
                    {
                        decision = Some(true);
                    }
                    if widgets::button(ui, None, "Cancelar", Tone::Secondary, p).clicked() {
                        decision = Some(false);
                    }
                });
            });
        if resp.should_close() && decision.is_none() {
            decision = Some(false);
        }

        match decision {
            Some(true) => {
                self.s.sources.retain(|s| s.id != id);
                self.s.favorites.remove(&id);
                self.confirm_delete = None;
                if self.s.active.as_ref() == Some(&id) {
                    self.s.active = self.s.sources.first().map(|s| s.id.clone());
                    self.library = None;
                    self.account = None;
                    self.selected = None;
                    self.load = LoadState::Idle;
                    self.start_load(ctx);
                }
                self.status = Some((format!("Fuente «{name}» eliminada"), false));
            }
            Some(false) => self.confirm_delete = None,
            None => {}
        }
    }
}

impl SourceForm {
    fn edit(src: &Source) -> Self {
        let mut f = SourceForm {
            editing: Some(src.id.clone()),
            name: src.name.clone(),
            ..Default::default()
        };
        match &src.kind {
            SourceKind::M3u { location } => f.location = location.clone(),
            SourceKind::Xtream {
                server,
                username,
                password,
                output,
            } => {
                f.xtream = true;
                f.server = server.clone();
                f.username = username.clone();
                f.password = password.clone();
                f.m3u8 = output == "m3u8";
            }
        }
        f
    }
}

fn default_name(kind: &SourceKind) -> String {
    match kind {
        SourceKind::Xtream { server, .. } => {
            server.split("://").nth(1).unwrap_or(server).to_owned()
        }
        SourceKind::M3u { location } => {
            let loc = location.trim_end_matches('/');
            if loc.contains("://") {
                loc.split("://")
                    .nth(1)
                    .and_then(|r| r.split('/').next())
                    .unwrap_or(loc)
                    .to_owned()
            } else {
                std::path::Path::new(loc)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Lista M3U".into())
            }
        }
    }
}

fn new_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!("src-{nanos:x}")
}

// ---------------------------------------------------------------------------
// Componentes de esta pantalla
// ---------------------------------------------------------------------------

fn kind_icon(kind: Kind) -> Icon {
    match kind {
        Kind::Live => Icon::Tv,
        Kind::Movie => Icon::Film,
        Kind::Series => Icon::Series,
    }
}

/// "007", como en el indicador de canal de un televisor.
fn channel_number(n: u32) -> String {
    format!("{n:03}")
}

/// "20 canales, 2 películas y 2 series".
fn summary(counts: [usize; 3]) -> String {
    let parts: Vec<String> = Kind::ALL
        .into_iter()
        .filter(|k| counts[k.idx()] > 0)
        .map(|k| k.count(counts[k.idx()]))
        .collect();
    match parts.split_last() {
        None => "la lista está vacía".to_owned(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} y {last}", rest.join(", ")),
    }
}

/// Menú contextual común a filas y tarjetas.
fn item_menu(resp: &egui::Response, item: &Item, idx: usize, fav: bool, actions: &mut Vec<Action>) {
    resp.context_menu(|ui| {
        if item.url.is_some() && ui.button("Reproducir").clicked() {
            actions.push(Action::Play(idx));
            ui.close();
        }
        let fav_text = if fav {
            "Quitar de favoritos"
        } else {
            "Añadir a favoritos"
        };
        if ui.button(fav_text).clicked() {
            actions.push(Action::ToggleFav(item.id.clone()));
            ui.close();
        }
        if item.url.is_some() && ui.button("Copiar la URL del stream").clicked() {
            actions.push(Action::CopyUrl(idx));
            ui.close();
        }
    });
}

/// Fila del menú de fuentes.
fn menu_row(
    ui: &mut egui::Ui,
    name: &str,
    badge: &str,
    selected: bool,
    p: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    if selected {
        ui.painter().rect_filled(rect, 6, p.selected);
    } else if hot {
        ui.painter().rect_filled(rect, 6, p.surface_hover);
    }
    let badge_g = widgets::layout(ui, badge, FontId::proportional(12.0));
    let badge_x = rect.right() - 10.0 - badge_g.size().x;
    let font = if selected {
        theme::semibold_font(14.0)
    } else {
        FontId::proportional(14.0)
    };
    let name_g = widgets::truncated(
        ui,
        name,
        font,
        (badge_x - 10.0 - rect.left() - 10.0).max(20.0),
    );
    let cy = rect.center().y;
    ui.painter().galley(
        pos2(rect.left() + 10.0, cy - name_g.size().y / 2.0),
        name_g,
        p.text,
    );
    ui.painter().galley(
        pos2(badge_x, cy - badge_g.size().y / 2.0),
        badge_g,
        p.text_weak,
    );
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::MenuItem, true, selected, name));
    resp
}

/// Fila de episodio: icono de reproducir y título.
fn episode_row(ui: &mut egui::Ui, title: &str, p: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    if hot {
        ui.painter().rect_filled(rect, 8, p.surface_hover);
    }
    let cy = rect.center().y;
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.left() + 16.0, cy), vec2(14.0, 14.0)),
        Icon::Play,
        if hot { p.accent_text } else { p.text_weak },
    );
    let g = widgets::truncated(ui, title, FontId::proportional(14.0), rect.width() - 44.0);
    ui.painter()
        .galley(pos2(rect.left() + 34.0, cy - g.size().y / 2.0), g, p.text);
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Reproducir {title}"))
    });
    resp
}

fn progress_bar(ui: &mut egui::Ui, progress: f32, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
    ui.painter().rect_filled(rect, 2, p.stroke);
    let mut fill = rect;
    fill.set_width(rect.width() * progress.clamp(0.0, 1.0));
    ui.painter().rect_filled(fill, 2, p.accent);
}

fn inline_icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    icons::paint(ui.painter(), rect, icon, color);
}

fn dialog_title(ui: &mut egui::Ui, text: &str, p: &Palette) {
    ui.label(
        RichText::new(text)
            .font(theme::display_font(23.0))
            .color(p.text),
    );
}

/// Fila horizontal de ancho fijo, centrada dentro de un layout vertical centrado.
fn centered_row(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        vec2(width, CONTROL_H),
        Layout::left_to_right(Align::Center),
        add,
    );
}

fn centered(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.add_space((ui.available_height() / 2.0 - 140.0).max(20.0));
        add(ui);
    });
}

fn dialog_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(14)
        .inner_margin(Margin::same(26))
        .shadow(egui::Shadow {
            offset: [0, 16],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(if p.dark { 130 } else { 50 }),
        })
}

const FULL_UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// Devuelve la textura del logo si ya está descargada.
fn logo_texture(
    ui: &egui::Ui,
    logos: &mut LogoCache,
    item: &Item,
    size: Vec2,
    show_logos: bool,
) -> Option<(TextureId, Vec2)> {
    if !show_logos {
        return None;
    }
    let url = item.logo.as_deref().filter(|u| u.starts_with("http"))?;
    logos.touch(ui.ctx(), url);
    match egui::Image::new(url).load_for_size(ui.ctx(), size) {
        Ok(TexturePoll::Ready { texture }) => Some((texture.id, texture.size)),
        _ => None,
    }
}

/// Miniatura de la lista: logo si está disponible; si no, iniciales sobre un color.
fn paint_thumb(
    ui: &egui::Ui,
    logos: &mut LogoCache,
    rect: Rect,
    item: &Item,
    p: &Palette,
    dark: bool,
    show_logos: bool,
) {
    let painter = ui.painter();
    if let Some((tex, size)) = logo_texture(ui, logos, item, rect.size() * 2.0, show_logos) {
        painter.rect_filled(rect, 8, if dark { p.surface } else { p.bg });
        painter.image(
            tex,
            widgets::fit(size, rect.shrink(4.0)),
            FULL_UV,
            Color32::WHITE,
        );
        return;
    }
    painter.rect_filled(rect, 8, theme::color_from_text(&item.name, dark));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        theme::initials(&item.name),
        theme::semibold_font(13.0),
        if dark { Color32::WHITE } else { p.text },
    );
}

/// Póster de la cuadrícula: la imagen recortada o, si no hay, el título.
fn paint_poster(
    ui: &egui::Ui,
    logos: &mut LogoCache,
    rect: Rect,
    item: &Item,
    p: &Palette,
    show_logos: bool,
) {
    if let Some((tex, size)) = logo_texture(ui, logos, item, rect.size(), show_logos) {
        widgets::rounded_image(
            ui.painter(),
            rect,
            10,
            tex,
            widgets::cover_uv(size, rect.size()),
        );
        return;
    }
    let painter = ui.painter();
    painter.rect(
        rect,
        10,
        p.screen,
        Stroke::new(1.0, Color32::from_white_alpha(14)),
        StrokeKind::Inside,
    );
    widgets::glow(
        painter,
        rect.shrink(4.0),
        theme::glow_color(&item.name),
        110,
    );
    let g = widgets::wrapped(
        ui,
        &item.name,
        theme::display_font(18.0),
        rect.width() - 28.0,
        4,
    );
    ui.painter().galley(
        pos2(rect.left() + 14.0, rect.bottom() - 16.0 - g.size().y),
        g,
        Color32::from_white_alpha(235),
    );
    icons::paint(
        ui.painter(),
        Rect::from_min_size(rect.left_top() + vec2(14.0, 14.0), vec2(18.0, 18.0)),
        kind_icon(item.kind),
        Color32::from_white_alpha(150),
    );
}

/// La "pantalla" del panel de detalles: resplandor del canal, logo o póster,
/// y el número de canal en ámbar como en un televisor.
fn paint_screen(
    ui: &egui::Ui,
    logos: &mut LogoCache,
    rect: Rect,
    item: &Item,
    p: &Palette,
    show_logos: bool,
) {
    let painter = ui.painter();
    painter.rect_filled(rect, 12, p.screen);
    if item.kind == Kind::Live {
        widgets::glow(painter, rect.shrink(2.0), theme::glow_color(&item.name), 95);
    } else {
        let h = rect.height() - 36.0;
        let poster = Rect::from_center_size(rect.center(), vec2((h / 1.5).round(), h));
        // Sombra difusa bajo el póster.
        painter.add(
            egui::epaint::RectShape::filled(
                poster.translate(vec2(0.0, 8.0)),
                12,
                Color32::from_black_alpha(140),
            )
            .with_blur_width(24.0),
        );
        paint_poster(ui, logos, poster, item, p, show_logos);
        return;
    }

    let inner = rect.shrink2(vec2(rect.width() * 0.26, rect.height() * 0.24));
    match logo_texture(ui, logos, item, inner.size() * 2.0, show_logos) {
        Some((tex, size)) => {
            let r = widgets::fit(size, inner);
            widgets::rounded_image(ui.painter(), r, 6, tex, FULL_UV);
        }
        None => {
            ui.painter().text(
                inner.center(),
                Align2::CENTER_CENTER,
                theme::initials(&item.name),
                theme::display_font(46.0),
                Color32::from_white_alpha(230),
            );
        }
    }

    // Número de canal, con una sombra suave para que se lea sobre el logo.
    let painter = ui.painter();
    let pos = rect.right_top() + vec2(-16.0, 12.0);
    let number = channel_number(item.num);
    let font = theme::display_font(30.0);
    painter.text(
        pos + vec2(1.0, 1.5),
        Align2::RIGHT_TOP,
        &number,
        font.clone(),
        Color32::from_black_alpha(160),
    );
    painter.text(
        pos,
        Align2::RIGHT_TOP,
        number,
        font,
        theme::NIGHT.accent_text,
    );
    widgets::paint_tag(
        ui,
        painter,
        rect.left_bottom() + vec2(14.0, -36.0),
        "En directo",
        Some(p.on_live),
        p.on_live,
        p.live,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_lists_kinds_in_spanish() {
        assert_eq!(summary([20, 2, 2]), "20 canales, 2 películas y 2 series");
        assert_eq!(summary([1, 0, 0]), "1 canal");
        assert_eq!(summary([0, 3, 1]), "3 películas y 1 serie");
        assert_eq!(summary([0, 0, 0]), "la lista está vacía");
    }

    #[test]
    fn explains_links_that_are_not_playlists() {
        assert!(not_a_playlist("").contains("no devolvió nada"));
        assert!(not_a_playlist("\n<!DOCTYPE html><html>").contains("página web"));
        assert!(not_a_playlist(r#"{"user_info":{}}"#).contains("Xtream Codes"));
        assert!(not_a_playlist("hola").contains("no contiene canales"));
    }

    #[test]
    fn channel_numbers_are_padded() {
        assert_eq!(channel_number(7), "007");
        assert_eq!(channel_number(1234), "1234");
    }
}
