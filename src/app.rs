//! Interfaz de la aplicación (egui / eframe).

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Key, Layout, Margin, Rect, RichText, Sense,
    Stroke, StrokeKind, TextureId, Vec2, load::TexturePoll, pos2, text::LayoutJob,
    text::TextWrapping, vec2,
};
use serde::{Deserialize, Serialize};

use crate::dev::{self, DevOptions};
use crate::model::{Item, Kind, Library, StreamHeaders};
use crate::player::{self, Detected, PlayerChoice};
use crate::theme::{self, Palette};
use crate::util::{fold, now_unix, thousands};
use crate::xtream::{self, Account, Creds, EpgEntry, Season};
use crate::{m3u, net};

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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            active: None,
            player: PlayerChoice::Auto,
            player_path: String::new(),
            user_agent: format!("iptv-rs/{}", env!("CARGO_PKG_VERSION")),
            favorites: HashMap::new(),
            dark: true,
            show_logos: true,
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
    logos: LogoCache,
    dev: DevOptions,
    dev_frames: u32,
}

const ROW_H: f32 = 46.0;

impl IptvApp {
    pub fn new(cc: &eframe::CreationContext<'_>, dev: DevOptions) -> Self {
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
        theme::apply(&cc.egui_ctx, s.dark);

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
            logos: LogoCache::default(),
            dev,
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

        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let ua = self.s.user_agent.clone();
        std::thread::spawn(move || {
            let result = load_source(&src, &ua);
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
                            let total = lib.items.len();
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
                                (format!("{} elementos cargados", thousands(total)), false)
                            } else {
                                (
                                    format!(
                                        "{} elementos cargados · avisos: {}",
                                        thousands(total),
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
                    let result = xtream::series_info(&net::agent(&ua), &creds, &xid);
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
                    let result = xtream::short_epg(&net::agent(&ua), &creds, &xid);
                    let _ = tx.send(Msg::Epg { item_id, result });
                    ctx.request_repaint();
                });
            }
            Kind::Movie => {}
        }
    }

    fn play(&mut self, title: &str, url: &str, headers: &StreamHeaders) {
        self.status = Some(
            match player::play(
                self.s.player,
                &self.s.player_path,
                &self.detected,
                url,
                title,
                headers,
            ) {
                Ok(name) => (format!("►  «{title}» abierto en {name}"), false),
                Err(e) => (e, true),
            },
        );
    }

    fn play_item(&mut self, idx: usize) {
        let Some(item) = self.library.as_ref().and_then(|l| l.items.get(idx)) else {
            return;
        };
        match item.url.clone() {
            Some(url) => {
                let (title, headers) = (item.name.clone(), item.headers.clone());
                self.play(&title, &url, &headers);
            }
            None => {
                self.status = Some(("Elige un episodio en el panel de detalles.".into(), false));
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
                    self.play_item(i);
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
                    self.play(&title, &url, &StreamHeaders::default())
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
        if self.dev_frames == 150 {
            dev::capture(ctx, out);
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (find, down, up, enter, esc) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(Key::F),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Escape),
            )
        });
        if self.form.is_some() || self.show_settings || self.confirm_delete.is_some() {
            return;
        }
        if find {
            self.focus_search = true;
        }
        if esc && !self.search.is_empty() {
            self.search.clear();
            self.dirty = true;
        }
        let n = self.filtered.len();
        if n > 0 && (down || up) {
            let cur = self
                .selected
                .and_then(|idx| self.filtered.iter().position(|&i| i == idx));
            let next = match cur {
                None => 0,
                Some(c) if down => (c + 1).min(n - 1),
                Some(c) => c.saturating_sub(1),
            };
            self.select(self.filtered[next], ctx);
            self.scroll_to_row = Some(next);
        }
        if enter && let Some(i) = self.selected {
            self.play_item(i);
        }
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
                String::from_utf8_lossy(&bytes).into_owned()
            };
            let playlist = m3u::parse(&text);
            if playlist.items.is_empty() {
                return Err("La lista no contiene canales. ¿Es un fichero M3U válido?".into());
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
        let p = theme::palette(self.s.dark);

        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(Margin::symmetric(16, 10))
                    .stroke(Stroke::new(1.0, p.stroke)),
            )
            .show(ui, |ui| self.top_bar(ui, &p));

        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(Margin::symmetric(16, 6))
                    .stroke(Stroke::new(1.0, p.stroke)),
            )
            .show(ui, |ui| self.status_bar(ui, &p));

        if self.library.is_some() {
            egui::Panel::left("groups")
                .resizable(true)
                .default_size(250.0)
                .size_range(170.0..=440.0)
                .frame(
                    egui::Frame::new()
                        .fill(p.panel)
                        .inner_margin(Margin::same(10)),
                )
                .show(ui, |ui| self.groups_panel(ui, &p));

            egui::Panel::right("details")
                .resizable(true)
                .default_size(350.0)
                .size_range(270.0..=600.0)
                .frame(
                    egui::Frame::new()
                        .fill(p.panel)
                        .inner_margin(Margin::same(16)),
                )
                .show(ui, |ui| self.details_panel(ui, &p));
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(14, 12)),
            )
            .show(ui, |ui| self.center(ui, &p));

        self.source_dialog(&ctx, &p);
        self.settings_dialog(&ctx, &p);
        self.delete_dialog(&ctx, &p);
        self.dev_tick(&ctx);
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
            brand(ui, p);
            ui.add_space(12.0);

            // Selector de fuente
            let current = self
                .active_source()
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "Sin fuentes".into());
            let mut switch_to = None;
            egui::ComboBox::from_id_salt("source")
                .selected_text(RichText::new(format!("📡  {current}")).strong())
                .width(240.0)
                .show_ui(ui, |ui| {
                    for src in &self.s.sources {
                        let selected = self.s.active.as_ref() == Some(&src.id);
                        let text = RichText::new(format!("{}   ·  {}", src.name, src.badge()));
                        if ui.selectable_label(selected, text).clicked() && !selected {
                            switch_to = Some(src.id.clone());
                        }
                    }
                    if self.s.sources.is_empty() {
                        ui.weak("Todavía no has añadido ninguna fuente");
                    }
                });
            if let Some(id) = switch_to {
                self.s.active = Some(id);
                self.start_load(&ctx);
            }

            if ui
                .add(theme::primary_button("＋  Añadir fuente", p))
                .clicked()
            {
                self.form = Some(SourceForm::default());
            }

            let has_active = self.active_source().is_some();
            let loading = matches!(self.load, LoadState::Loading);
            ui.add_enabled_ui(has_active, |ui| {
                if ui
                    .add_enabled(!loading, egui::Button::new("⟳"))
                    .on_hover_text("Recargar la fuente")
                    .clicked()
                {
                    self.start_load(&ctx);
                }
                if ui.button("✏").on_hover_text("Editar la fuente").clicked()
                    && let Some(src) = self.active_source()
                {
                    self.form = Some(SourceForm::edit(src));
                }
                if ui.button("🗑").on_hover_text("Eliminar la fuente").clicked() {
                    self.confirm_delete = self.s.active.clone();
                }
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("⚙").on_hover_text("Ajustes").clicked() {
                    self.show_settings = true;
                    self.detected = Detected::scan();
                }
            });
        });

        if self.library.is_none() {
            return;
        }
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            let counts = self.library.as_ref().map(|l| l.counts).unwrap_or_default();
            for kind in Kind::ALL {
                let n = counts[kind.idx()];
                if n == 0 && kind != Kind::Live {
                    continue;
                }
                let text = format!("{}  {}   {}", kind.icon(), kind.label(), thousands(n));
                if pill(ui, self.tab == kind, &text, p).clicked() && self.tab != kind {
                    self.tab = kind;
                    self.group = GroupSel::All;
                    self.dirty = true;
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !self.search.is_empty() && ui.button("✕").on_hover_text("Borrar (Esc)").clicked()
                {
                    self.search.clear();
                    self.dirty = true;
                }
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("🔍  Buscar…   Ctrl+F")
                        .desired_width(300.0)
                        .margin(Margin::symmetric(10, 6)),
                );
                if self.focus_search {
                    resp.request_focus();
                    self.focus_search = false;
                }
                if resp.changed() {
                    self.dirty = true;
                }
            });
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.horizontal(|ui| {
            match &self.status {
                Some((msg, true)) => {
                    ui.label(RichText::new(format!("⚠  {msg}")).small().color(p.danger));
                }
                Some((msg, false)) => {
                    ui.label(RichText::new(msg).small().color(p.text_weak));
                }
                None => {
                    ui.label(RichText::new("Listo").small().color(p.text_weak));
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let player = match self.s.player {
                    PlayerChoice::Auto => {
                        if self.detected.mpv.is_some() {
                            "mpv (auto)"
                        } else if self.detected.vlc.is_some() {
                            "VLC (auto)"
                        } else {
                            "sin reproductor"
                        }
                    }
                    PlayerChoice::Mpv => "mpv",
                    PlayerChoice::Vlc => "VLC",
                    PlayerChoice::Custom => "personalizado",
                };
                ui.label(
                    RichText::new(format!("🎞  {player}"))
                        .small()
                        .color(p.text_weak),
                );

                if let Some(acc) = &self.account {
                    ui.separator();
                    let active = acc.status.eq_ignore_ascii_case("active");
                    let mut text =
                        format!("Conexiones {}/{}", acc.active_cons, acc.max_connections);
                    if let Some(exp) = &acc.expires {
                        text = format!("Caduca {exp}  ·  {text}");
                    }
                    ui.label(RichText::new(text).small().color(p.text_weak));
                    ui.label(
                        RichText::new(format!("● {}", acc.status))
                            .small()
                            .color(if active { p.ok } else { p.danger }),
                    );
                }
            });
        });
    }

    // ------------------------------------------------------------- categorías

    fn groups_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(lib) = &self.library else { return };
        let total = lib.counts[self.tab.idx()];
        let mut clicked: Option<GroupSel> = None;

        section_title(ui, "CATEGORÍAS", p);
        egui::ScrollArea::vertical()
            .id_salt(("groups", self.tab.idx()))
            .auto_shrink(false)
            .show(ui, |ui| {
                if group_row(
                    ui,
                    "≡",
                    "Todos",
                    total,
                    self.group == GroupSel::All,
                    None,
                    p,
                )
                .clicked()
                {
                    clicked = Some(GroupSel::All);
                }
                if group_row(
                    ui,
                    "★",
                    "Favoritos",
                    self.fav_count,
                    self.group == GroupSel::Favorites,
                    Some(p.star),
                    p,
                )
                .clicked()
                {
                    clicked = Some(GroupSel::Favorites);
                }
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
                for (name, count) in &lib.groups[self.tab.idx()] {
                    let sel = matches!(&self.group, GroupSel::Named(g) if g == name);
                    if group_row(ui, "", name, *count, sel, None, p).clicked() {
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
        match &self.load {
            LoadState::Loading => {
                centered(ui, |ui| {
                    ui.add(egui::Spinner::new().size(36.0).color(p.accent));
                    ui.add_space(12.0);
                    ui.label(RichText::new("Cargando la lista…").size(16.0));
                    ui.label(
                        RichText::new("Las listas grandes pueden tardar unos segundos")
                            .small()
                            .color(p.text_weak),
                    );
                });
                return;
            }
            LoadState::Failed(err) => {
                let err = err.clone();
                let ctx = ui.ctx().clone();
                centered(ui, |ui| {
                    ui.label(RichText::new("⚠").size(40.0).color(p.danger));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("No se pudo cargar la fuente")
                            .size(18.0)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.label(RichText::new(&err).color(p.text_weak));
                    ui.add_space(12.0);
                    centered_row(ui, 290.0, |ui| {
                        if ui.add(theme::primary_button("⟳  Reintentar", p)).clicked() {
                            self.start_load(&ctx);
                        }
                        if ui.button("✏  Editar fuente").clicked()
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
            GroupSel::All => format!("Todos · {}", self.tab.label()),
            GroupSel::Favorites => "Favoritos".to_owned(),
            GroupSel::Named(g) => g.clone(),
        };
        ui.horizontal(|ui| {
            ui.heading(title);
            ui.label(
                RichText::new(format!("{} resultados", thousands(self.filtered.len())))
                    .color(p.text_weak),
            );
        });
        ui.add_space(6.0);

        if self.filtered.is_empty() {
            centered(ui, |ui| {
                let (icon, msg) = match self.group {
                    GroupSel::Favorites if self.search.is_empty() => (
                        "☆",
                        "Aún no tienes favoritos aquí. Pulsa la estrella de un canal para añadirlo.",
                    ),
                    _ => ("🔍", "No hay resultados para esta búsqueda."),
                };
                ui.label(RichText::new(icon).size(36.0).color(p.text_weak));
                ui.add_space(6.0);
                ui.label(RichText::new(msg).color(p.text_weak));
            });
            return;
        }

        let actions = self.channel_list(ui, p);
        let ctx = ui.ctx().clone();
        self.apply(actions, &ctx);
    }

    fn channel_list(&mut self, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
        let mut actions = Vec::new();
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
        let spacing = ui.spacing().item_spacing.y;

        let mut area = egui::ScrollArea::vertical()
            .id_salt("channel_list")
            .auto_shrink(false);
        if let Some(row) = self.scroll_to_row.take() {
            let (offset, height) = self.list_view;
            let top = row as f32 * (ROW_H + spacing);
            if top < offset {
                area = area.vertical_scroll_offset(top);
            } else if top + ROW_H > offset + height {
                area = area.vertical_scroll_offset(top + ROW_H - height);
            }
        }

        let dark = self.s.dark;
        let show_logos = self.s.show_logos;
        let selected = self.selected;
        let logos = &mut self.logos;

        let out = area.show_rows(ui, ROW_H, self.filtered.len(), |ui, range| {
            for row in range {
                let idx = self.filtered[row];
                let item = &lib.items[idx];
                let fav = favs.contains(&item.id);
                let is_sel = selected == Some(idx);

                let (rect, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                let painter = ui.painter();

                if is_sel {
                    painter.rect_filled(rect, CornerRadius::same(10), p.selected);
                    let bar = Rect::from_min_size(
                        rect.left_top() + vec2(0.0, 10.0),
                        vec2(3.0, ROW_H - 20.0),
                    );
                    painter.rect_filled(bar, CornerRadius::same(2), p.accent);
                } else if resp.hovered() {
                    painter.rect_filled(rect, CornerRadius::same(10), p.surface_hover);
                }

                // Logo
                let logo_rect =
                    Rect::from_min_size(rect.left_top() + vec2(12.0, 7.0), vec2(32.0, 32.0));
                paint_thumb(ui, logos, logo_rect, item, p, dark, show_logos);

                // Estrella (zona clicable propia, a la derecha)
                let star_rect =
                    Rect::from_center_size(rect.right_center() - vec2(22.0, 0.0), vec2(30.0, 30.0));
                let star = ui.interact(star_rect, resp.id.with("star"), Sense::click());
                let star_color = if fav {
                    p.star
                } else if star.hovered() {
                    p.text
                } else if resp.hovered() || is_sel {
                    p.text_weak
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().text(
                    star_rect.center(),
                    Align2::CENTER_CENTER,
                    if fav { "★" } else { "☆" },
                    FontId::proportional(17.0),
                    star_color,
                );
                if star.clicked() {
                    actions.push(Action::ToggleFav(item.id.clone()));
                }

                // Indicador de directo / play al pasar el ratón
                let right_x = star_rect.left() - 8.0;
                if resp.hovered() && item.url.is_some() {
                    ui.painter().text(
                        pos2(right_x, rect.center().y),
                        Align2::RIGHT_CENTER,
                        "►",
                        FontId::proportional(14.0),
                        p.accent,
                    );
                }

                // Texto
                let text_left = logo_rect.right() + 12.0;
                let text_w = (right_x - 24.0 - text_left).max(20.0);
                let name = truncated(ui, &item.name, FontId::proportional(14.5), p.text, text_w);
                if show_group {
                    let sub = truncated(
                        ui,
                        &item.group,
                        FontId::proportional(12.0),
                        p.text_weak,
                        text_w,
                    );
                    let total_h = name.size().y + sub.size().y + 1.0;
                    let y = rect.center().y - total_h / 2.0;
                    let sub_h = name.size().y;
                    ui.painter().galley(pos2(text_left, y), name, p.text);
                    ui.painter()
                        .galley(pos2(text_left, y + sub_h + 1.0), sub, p.text_weak);
                } else {
                    let y = rect.center().y - name.size().y / 2.0;
                    ui.painter().galley(pos2(text_left, y), name, p.text);
                }

                if resp.double_clicked() {
                    actions.push(Action::Play(idx));
                } else if resp.clicked() {
                    actions.push(Action::Select(idx));
                }
                resp.context_menu(|ui| {
                    if item.url.is_some() && ui.button("►  Reproducir").clicked() {
                        actions.push(Action::Play(idx));
                        ui.close();
                    }
                    let fav_text = if fav {
                        "☆  Quitar de favoritos"
                    } else {
                        "★  Añadir a favoritos"
                    };
                    if ui.button(fav_text).clicked() {
                        actions.push(Action::ToggleFav(item.id.clone()));
                        ui.close();
                    }
                    if item.url.is_some() && ui.button("📋  Copiar URL").clicked() {
                        actions.push(Action::CopyUrl(idx));
                        ui.close();
                    }
                });
            }
        });
        self.list_view = (out.state.clamped_offset().y, out.inner_rect.height());
        actions
    }

    fn welcome(&mut self, ui: &mut egui::Ui, p: &Palette) {
        centered(ui, |ui| {
            ui.label(RichText::new("📡").size(56.0));
            ui.add_space(8.0);
            ui.label(
                RichText::new("Bienvenido a tu reproductor IPTV")
                    .size(24.0)
                    .family(theme::heading_family()),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Añade una lista M3U o una cuenta Xtream Codes para empezar.")
                    .color(p.text_weak),
            );
            ui.add_space(18.0);
            centered_row(ui, 268.0, |ui| {
                if ui.add(theme::primary_button("＋  Lista M3U", p)).clicked() {
                    self.form = Some(SourceForm::default());
                }
                if ui
                    .add(theme::primary_button("＋  Cuenta Xtream", p))
                    .clicked()
                {
                    self.form = Some(SourceForm {
                        xtream: true,
                        ..Default::default()
                    });
                }
            });
        });
    }

    // ---------------------------------------------------------------- detalles

    fn details_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(idx) = self.selected else {
            centered(ui, |ui| {
                ui.label(RichText::new("📺").size(40.0).color(p.text_weak));
                ui.add_space(6.0);
                ui.label(RichText::new("Selecciona un canal").color(p.text_weak));
                ui.label(
                    RichText::new("Doble clic o Enter para reproducir")
                        .small()
                        .color(p.text_weak),
                );
            });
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
        let dark = self.s.dark;
        let show_logos = self.s.show_logos;

        egui::ScrollArea::vertical()
            .id_salt("details")
            .auto_shrink(false)
            .show(ui, |ui| {
                // Imagen
                let w = ui.available_width();
                let h = if item.kind == Kind::Live {
                    120.0
                } else {
                    260.0
                };
                let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(12), p.surface);
                let inner = rect.shrink(if item.kind == Kind::Live { 20.0 } else { 8.0 });
                paint_artwork(ui, &mut self.logos, inner, &item, p, dark, show_logos);

                ui.add_space(12.0);
                ui.label(
                    RichText::new(&item.name)
                        .size(19.0)
                        .family(theme::heading_family())
                        .color(p.text),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let (kind_fg, kind_bg) = match item.kind {
                        Kind::Live => (p.live, p.live.gamma_multiply(0.18)),
                        _ => (p.accent, p.accent.gamma_multiply(0.18)),
                    };
                    let kind_text = match item.kind {
                        Kind::Live => "● EN DIRECTO".to_owned(),
                        k => format!("{} {}", k.icon(), k.label()),
                    };
                    theme::chip(ui, &kind_text, kind_fg, kind_bg);
                    theme::chip(ui, &item.group, p.text_weak, p.surface);
                });

                if let Some(info) = &item.info {
                    ui.add_space(8.0);
                    ui.label(RichText::new(info).color(p.text_weak));
                }

                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if item.url.is_some()
                        && ui
                            .add(
                                theme::primary_button("►  Reproducir", p)
                                    .min_size(vec2(130.0, 34.0)),
                            )
                            .clicked()
                    {
                        actions.push(Action::Play(idx));
                    }
                    let star = if fav {
                        RichText::new("★").color(p.star)
                    } else {
                        RichText::new("☆")
                    };
                    if ui
                        .add(egui::Button::new(star.size(16.0)).min_size(vec2(36.0, 34.0)))
                        .on_hover_text(if fav {
                            "Quitar de favoritos"
                        } else {
                            "Añadir a favoritos"
                        })
                        .clicked()
                    {
                        actions.push(Action::ToggleFav(item.id.clone()));
                    }
                    if item.url.is_some()
                        && ui
                            .add(egui::Button::new("📋").min_size(vec2(36.0, 34.0)))
                            .on_hover_text("Copiar URL del stream")
                            .clicked()
                    {
                        actions.push(Action::CopyUrl(idx));
                    }
                });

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
        let Some(epg) = &self.epg else { return };
        ui.add_space(18.0);
        section_title(ui, "GUÍA DE PROGRAMACIÓN", p);
        match &epg.data {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Cargando guía…").color(p.text_weak));
                });
            }
            Some(Err(e)) => {
                ui.label(RichText::new(e).small().color(p.text_weak));
            }
            Some(Ok(entries)) if entries.is_empty() => {
                ui.label(
                    RichText::new("Sin información de guía para este canal.").color(p.text_weak),
                );
            }
            Some(Ok(entries)) => {
                let now = now_unix();
                for e in entries {
                    let progress = e.progress(now);
                    let frame = egui::Frame::new()
                        .fill(if progress.is_some() {
                            p.surface
                        } else {
                            Color32::TRANSPARENT
                        })
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(10, 8));
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}–{}", e.start, e.end))
                                    .small()
                                    .color(if progress.is_some() {
                                        p.accent
                                    } else {
                                        p.text_weak
                                    }),
                            );
                            if progress.is_some() {
                                theme::chip(ui, "AHORA", p.on_accent, p.live);
                            }
                        });
                        ui.label(RichText::new(&e.title).strong());
                        if let Some(prog) = progress {
                            ui.add(
                                egui::ProgressBar::new(prog)
                                    .desired_height(4.0)
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(2)),
                            );
                            if !e.description.is_empty() {
                                ui.label(RichText::new(&e.description).small().color(p.text_weak));
                            }
                        }
                    });
                }
            }
        }
    }

    fn series_section(&self, ui: &mut egui::Ui, p: &Palette, actions: &mut Vec<Action>) {
        let Some(series) = &self.series else { return };
        ui.add_space(18.0);
        section_title(ui, "EPISODIOS", p);
        match &series.data {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Cargando episodios…").color(p.text_weak));
                });
            }
            Some(Err(e)) => {
                ui.label(RichText::new(e).color(p.text_weak));
            }
            Some(Ok(seasons)) => {
                for (i, season) in seasons.iter().enumerate() {
                    egui::CollapsingHeader::new(
                        RichText::new(format!(
                            "{}  ·  {} episodios",
                            season.name,
                            season.episodes.len()
                        ))
                        .strong(),
                    )
                    .id_salt(("season", &series.item_id, i))
                    .default_open(i == 0)
                    .show(ui, |ui| {
                        for ep in &season.episodes {
                            let resp = ui.add(
                                egui::Button::new(RichText::new(format!("►   {}", ep.title)))
                                    .frame(false)
                                    .min_size(vec2(ui.available_width(), 28.0)),
                            );
                            if resp.clicked() {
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
                ui.set_width(460.0);
                ui.heading(if form.editing.is_some() { "Editar fuente" } else { "Añadir fuente" });
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if pill(ui, !form.xtream, "📄  Lista M3U", p).clicked() {
                        form.xtream = false;
                    }
                    if pill(ui, form.xtream, "🔑  Xtream Codes", p).clicked() {
                        form.xtream = true;
                    }
                });
                ui.add_space(12.0);

                egui::Grid::new("form_grid")
                    .num_columns(2)
                    .spacing([14.0, 10.0])
                    .show(ui, |ui| {
                        ui.label("Nombre");
                        ui.add(
                            egui::TextEdit::singleline(&mut form.name)
                                .hint_text("Opcional")
                                .desired_width(f32::INFINITY),
                        );
                        ui.end_row();

                        if form.xtream {
                            ui.label("Servidor");
                            let r = ui.add(
                                egui::TextEdit::singleline(&mut form.server)
                                    .hint_text("http://servidor:puerto")
                                    .desired_width(f32::INFINITY),
                            );
                            if r.changed() && form.server.contains("username=")
                                && let Some((s, u, pw)) = xtream::parse_get_php_link(&form.server) {
                                    form.server = s;
                                    form.username = u;
                                    form.password = pw;
                                }
                            ui.end_row();
                            ui.label("Usuario");
                            ui.add(egui::TextEdit::singleline(&mut form.username).desired_width(f32::INFINITY));
                            ui.end_row();
                            ui.label("Contraseña");
                            ui.add(
                                egui::TextEdit::singleline(&mut form.password)
                                    .password(true)
                                    .desired_width(f32::INFINITY),
                            );
                            ui.end_row();
                            ui.label("Formato directo");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut form.m3u8, false, "MPEG-TS (.ts)");
                                ui.radio_value(&mut form.m3u8, true, "HLS (.m3u8)");
                            });
                            ui.end_row();
                        } else {
                            ui.label("URL o archivo");
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut form.location)
                                        .hint_text("https://…/lista.m3u")
                                        .desired_width(ui.available_width() - 100.0),
                                );
                                if ui.button("📂 Examinar").clicked()
                                    && let Some(path) = rfd::FileDialog::new()
                                        .add_filter("Listas M3U", &["m3u", "m3u8"])
                                        .pick_file()
                                    {
                                        form.location = path.display().to_string();
                                    }
                            });
                            ui.end_row();
                        }
                    });

                if form.xtream {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Consejo: pega en «Servidor» el enlace get.php completo y se rellenan usuario y contraseña.")
                            .small()
                            .color(p.text_weak),
                    );
                }
                if let Some(err) = &form.error {
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("⚠  {err}")).color(p.danger));
                }

                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(theme::primary_button("Guardar y cargar", p)).clicked() {
                        save = true;
                    }
                    if ui.button("Cancelar").clicked() {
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
                return Err("Rellena servidor, usuario y contraseña.".into());
            }
            SourceKind::Xtream {
                server: xtream::normalize_server(&f.server),
                username: f.username.trim().to_owned(),
                password: f.password.trim().to_owned(),
                output: if f.m3u8 { "m3u8" } else { "ts" }.to_owned(),
            }
        } else {
            if f.location.trim().is_empty() {
                return Err("Indica la URL o el archivo de la lista.".into());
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
                ui.set_width(480.0);
                ui.heading("Ajustes");
                ui.add_space(12.0);

                section_title(ui, "REPRODUCTOR", p);
                let found = |path: &Option<std::path::PathBuf>| match path {
                    Some(p) => p.display().to_string(),
                    None => "no encontrado".to_owned(),
                };
                ui.radio_value(&mut self.s.player, PlayerChoice::Auto, "Automático (mpv y, si no, VLC)");
                ui.radio_value(
                    &mut self.s.player,
                    PlayerChoice::Mpv,
                    format!("mpv  —  {}", found(&self.detected.mpv)),
                );
                ui.radio_value(
                    &mut self.s.player,
                    PlayerChoice::Vlc,
                    format!("VLC  —  {}", found(&self.detected.vlc)),
                );
                ui.radio_value(&mut self.s.player, PlayerChoice::Custom, "Otro programa");
                if self.s.player == PlayerChoice::Custom {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.s.player_path)
                                .hint_text("Ruta al ejecutable")
                                .desired_width(ui.available_width() - 100.0),
                        );
                        if ui.button("📂 Examinar").clicked()
                            && let Some(path) = rfd::FileDialog::new().pick_file() {
                                self.s.player_path = path.display().to_string();
                            }
                    });
                }
                if self.detected.mpv.is_none() && self.detected.vlc.is_none() {
                    ui.label(
                        RichText::new("No se ha encontrado mpv ni VLC. Instala uno de ellos para reproducir.")
                            .small()
                            .color(p.danger),
                    );
                }

                ui.add_space(14.0);
                section_title(ui, "APARIENCIA", p);
                ui.horizontal(|ui| {
                    if pill(ui, self.s.dark, "🌙  Oscuro", p).clicked() && !self.s.dark {
                        self.s.dark = true;
                        theme_changed = true;
                    }
                    if pill(ui, !self.s.dark, "☀  Claro", p).clicked() && self.s.dark {
                        self.s.dark = false;
                        theme_changed = true;
                    }
                });
                ui.checkbox(&mut self.s.show_logos, "Mostrar logos de los canales");

                ui.add_space(14.0);
                section_title(ui, "RED", p);
                ui.horizontal(|ui| {
                    ui.label("User-Agent");
                    ui.add(egui::TextEdit::singleline(&mut self.s.user_agent).desired_width(f32::INFINITY));
                });
                ui.label(
                    RichText::new("Algunos proveedores solo aceptan ciertos User-Agent. Se aplica al recargar.")
                        .small()
                        .color(p.text_weak),
                );

                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(theme::primary_button("Cerrar", p)).clicked() {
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
                ui.set_width(380.0);
                ui.heading("¿Eliminar fuente?");
                ui.add_space(8.0);
                ui.label(format!("Se eliminará «{name}» y sus favoritos."));
                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Eliminar").color(Color32::WHITE).strong(),
                            )
                            .fill(p.danger),
                        )
                        .clicked()
                    {
                        decision = Some(true);
                    }
                    if ui.button("Cancelar").clicked() {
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
// Componentes visuales
// ---------------------------------------------------------------------------

fn brand(ui: &mut egui::Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), p.accent);
    let c = rect.center();
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            c + vec2(-4.0, -7.0),
            c + vec2(-4.0, 7.0),
            c + vec2(7.0, 0.0),
        ],
        p.on_accent,
        Stroke::NONE,
    ));
    ui.label(
        RichText::new("IPTV")
            .size(19.0)
            .family(theme::heading_family())
            .color(p.text),
    );
}

/// Botón tipo píldora (pestañas y controles segmentados).
fn pill(ui: &mut egui::Ui, selected: bool, text: &str, p: &Palette) -> egui::Response {
    let (fg, bg) = if selected {
        (p.on_accent, p.accent)
    } else {
        (p.text, p.surface)
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(fg))
            .fill(bg)
            .corner_radius(CornerRadius::same(255))
            .min_size(vec2(0.0, 32.0)),
    )
}

fn section_title(ui: &mut egui::Ui, text: &str, p: &Palette) {
    ui.label(RichText::new(text).size(11.5).strong().color(p.text_weak));
    ui.add_space(2.0);
}

fn group_row(
    ui: &mut egui::Ui,
    icon: &str,
    name: &str,
    count: usize,
    selected: bool,
    icon_color: Option<Color32>,
    p: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(8), p.selected);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(8), p.surface_hover);
    }

    let mut x = rect.left() + 10.0;
    if !icon.is_empty() {
        painter.text(
            pos2(x + 8.0, rect.center().y),
            Align2::CENTER_CENTER,
            icon,
            FontId::proportional(14.0),
            icon_color.unwrap_or(p.text_weak),
        );
        x += 24.0;
    }

    // Contador a la derecha, en una "badge"
    let count_text = thousands(count);
    let badge = painter.layout_no_wrap(count_text, FontId::proportional(11.5), p.text_weak);
    let badge_rect = Rect::from_center_size(
        pos2(
            rect.right() - 10.0 - badge.size().x / 2.0 - 6.0,
            rect.center().y,
        ),
        badge.size() + vec2(12.0, 4.0),
    );
    painter.rect_filled(
        badge_rect,
        CornerRadius::same(255),
        if selected {
            p.bg.gamma_multiply(0.6)
        } else {
            p.surface
        },
    );
    painter.galley(badge_rect.center() - badge.size() / 2.0, badge, p.text_weak);

    let max_w = (badge_rect.left() - 8.0 - x).max(10.0);
    let color = if selected {
        p.text
    } else {
        p.text.gamma_multiply(0.9)
    };
    let galley = truncated(ui, name, FontId::proportional(14.0), color, max_w);
    let y = rect.center().y - galley.size().y / 2.0;
    ui.painter().galley(pos2(x, y), galley, color);

    resp.on_hover_text_at_pointer(name)
}

/// Texto en una línea, cortado con "…" si no cabe.
fn truncated(
    ui: &egui::Ui,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(max_width);
    ui.painter().layout_job(job)
}

/// Fila horizontal de ancho fijo, centrada dentro de un layout vertical centrado.
fn centered_row(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(vec2(width, 36.0), Layout::left_to_right(Align::Center), add);
}

fn centered(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.add_space((ui.available_height() / 2.0 - 110.0).max(20.0));
        add(ui);
    });
}

fn dialog_frame(p: &Palette) -> egui::Frame {
    // Fondo `panel` (no `surface`) para que radios y casillas contrasten.
    egui::Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(22))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: Color32::from_black_alpha(110),
        })
}

/// Escala `size` para que quepa en `into` sin deformar.
fn fit(size: Vec2, into: Rect) -> Rect {
    if size.x <= 0.0 || size.y <= 0.0 {
        return into;
    }
    let s = (into.width() / size.x).min(into.height() / size.y);
    Rect::from_center_size(into.center(), size * s)
}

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

const FULL_UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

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
    let radius = CornerRadius::same(8);
    if let Some((tex, size)) = logo_texture(ui, logos, item, rect.size() * 2.0, show_logos) {
        ui.painter().rect_filled(rect, radius, p.surface);
        ui.painter()
            .image(tex, fit(size, rect.shrink(3.0)), FULL_UV, Color32::WHITE);
        return;
    }
    placeholder(ui, rect, radius, &item.name, 13.0, dark, p);
}

/// Imagen grande del panel de detalles.
fn paint_artwork(
    ui: &egui::Ui,
    logos: &mut LogoCache,
    rect: Rect,
    item: &Item,
    p: &Palette,
    dark: bool,
    show_logos: bool,
) {
    if let Some((tex, size)) = logo_texture(ui, logos, item, rect.size(), show_logos) {
        ui.painter()
            .image(tex, fit(size, rect), FULL_UV, Color32::WHITE);
        return;
    }
    let side = rect.height().min(rect.width()).min(96.0);
    let square = Rect::from_center_size(rect.center(), vec2(side, side));
    placeholder(
        ui,
        square,
        CornerRadius::same(16),
        &item.name,
        32.0,
        dark,
        p,
    );
}

fn placeholder(
    ui: &egui::Ui,
    rect: Rect,
    radius: CornerRadius,
    name: &str,
    font_size: f32,
    dark: bool,
    p: &Palette,
) {
    ui.painter()
        .rect_filled(rect, radius, theme::color_from_text(name, dark));
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, Color32::from_white_alpha(10)),
        StrokeKind::Inside,
    );
    let text_color = if dark { Color32::WHITE } else { p.text };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        theme::initials(name),
        FontId::new(font_size, theme::heading_family()),
        text_color,
    );
}
