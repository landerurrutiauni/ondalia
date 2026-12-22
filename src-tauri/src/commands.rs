//! Órdenes que la interfaz web invoca (`invoke(...)` en TypeScript).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::ipc::{InvokeResponseBody, Response};
use tauri::{Emitter, State};

use crate::dev::DevOptions;
use crate::history::{Entry, History};
use crate::library::{self, AccountDto, ItemDto, LibraryDto};
use crate::model::{Item, Kind, Library};
use crate::playback::{Media, Session};
use crate::player::{self, Detected, PlayerChoice};
use crate::secret::Secret;
use crate::settings::{Settings, Source, SourceKind, pin_hash};
use crate::video::{Rect, VideoHost};
use crate::xtream::{self, Season};
use crate::{net, people, self_update, tr, update, vlc};

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub dev: DevOptions,
    /// Biblioteca cargada (para encontrar la URL de lo que se reproduce).
    pub library: Mutex<Option<(String, Arc<Library>)>>,
    /// Temporadas ya pedidas, por id de serie.
    pub series: Mutex<HashMap<String, Vec<Season>>>,
    pub session: Mutex<Option<Session>>,
    pub video: OnceLock<VideoHost>,
    pub detected: Mutex<Detected>,
    /// Reparto de las películas de la lista activa (se carga al pedirlo).
    pub people: Mutex<Option<people::Cache>>,
    /// Por dónde va cada película y episodio, y los canales recientes.
    pub history: Mutex<History>,
    /// Para cancelar la última descarga de una versión nueva.
    pub update_cancel: Mutex<Arc<AtomicBool>>,
    /// Versión nueva descargada, a falta de ponerla.
    pub update_ready: Mutex<Option<self_update::Ready>>,
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl AppState {
    pub fn new(mut settings: Settings, dev: DevOptions) -> Self {
        if let Some(demo) = &dev.demo {
            // Modo demo: configuración temporal, nunca se guarda.
            settings = Settings {
                sources: vec![Source {
                    id: "demo".into(),
                    name: if crate::i18n::english() {
                        "Demo list".into()
                    } else {
                        "Lista de demostración".into()
                    },
                    // Un enlace get.php con usuario y contraseña se abre como
                    // cuenta Xtream; cualquier otra cosa, como lista M3U.
                    kind: match crate::xtream::parse_get_php_link(demo) {
                        Some((server, username, password)) if demo.contains("get.php") => {
                            SourceKind::Xtream {
                                server,
                                username,
                                password: Secret::new(password),
                                output: "m3u8".into(),
                            }
                        }
                        _ => SourceKind::M3u {
                            location: Secret::new(demo),
                        },
                    },
                }],
                active: Some("demo".into()),
                ..Default::default()
            };
        }
        if dev.play.is_some() {
            // Las pruebas automáticas no deben sonar por los altavoces.
            settings.muted = true;
        }
        if dev.view.as_deref() == Some("welcome") {
            settings.sources.clear();
            settings.active = None;
        }
        Self {
            settings: Mutex::new(settings),
            library: Mutex::new(None),
            series: Mutex::new(HashMap::new()),
            session: Mutex::new(None),
            video: OnceLock::new(),
            detected: Mutex::new(Detected::scan()),
            people: Mutex::new(None),
            history: Mutex::new(History::load(!dev.active())),
            update_cancel: Mutex::default(),
            update_ready: Mutex::new(None),
            dev,
        }
    }

    /// Guarda la configuración (salvo en modo de desarrollo).
    fn persist(&self, s: &Settings) {
        if !self.dev.active() {
            let _ = s.save();
        }
    }

    fn persist_history(&self, h: &History) {
        if !self.dev.active() {
            let _ = h.save();
        }
    }

    /// Con PIN puesto, cambiar lo oculto exige darlo.
    fn pin_ok(&self, pin: Option<&str>) -> bool {
        match &lock(&self.settings).pin {
            None => true,
            Some(hash) => pin.is_some_and(|p| &pin_hash(p) == hash),
        }
    }

    fn item(&self, id: &str) -> Result<Item, String> {
        lock(&self.library)
            .as_ref()
            .and_then(|(_, lib)| lib.items.iter().find(|i| i.id == id).cloned())
            .ok_or_else(|| {
                tr!(
                    "Este elemento ya no está en la lista. Recárgala.",
                    "This item is no longer in the list. Reload it."
                )
            })
    }

    fn active_creds(&self) -> Result<xtream::Creds, String> {
        lock(&self.settings)
            .active_source()
            .and_then(library::creds)
            .ok_or_else(|| {
                tr!(
                    "Solo las cuentas Xtream tienen esta información.",
                    "Only Xtream accounts have this information."
                )
            })
    }

    fn user_agent(&self) -> String {
        lock(&self.settings).user_agent.clone()
    }

    /// Lista cuya biblioteca está cargada.
    fn library_source(&self) -> Option<String> {
        lock(&self.library).as_ref().map(|(id, _)| id.clone())
    }

    /// Reparto guardado de la lista `source_id` (se lee del disco la primera vez).
    fn with_people<R>(&self, source_id: &str, f: impl FnOnce(&mut people::Cache) -> R) -> R {
        let mut guard = lock(&self.people);
        if guard.as_ref().is_none_or(|c| c.source_id != source_id) {
            if let Some(old) = guard.as_mut() {
                old.save(true);
            }
            *guard = Some(people::Cache::load(source_id, !self.dev.active()));
        }
        f(guard.as_mut().expect("recién cargado"))
    }
}

// ---------------------------------------------------------------------------
// Arranque y ajustes
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceDto {
    id: String,
    name: String,
    kind: &'static str,
    location: String,
    server: String,
    username: String,
    password: String,
    output: String,
}

impl From<&Source> for SourceDto {
    fn from(s: &Source) -> Self {
        let mut dto = SourceDto {
            id: s.id.clone(),
            name: s.name.clone(),
            kind: "m3u",
            location: String::new(),
            server: String::new(),
            username: String::new(),
            password: String::new(),
            output: "ts".into(),
        };
        match &s.kind {
            SourceKind::M3u { location } => {
                dto.location = location.expose().unwrap_or_default().to_owned();
            }
            SourceKind::Xtream {
                server,
                username,
                password,
                output,
            } => {
                dto.kind = "xtream";
                dto.server = server.clone();
                dto.username = username.clone();
                dto.password = password.expose().unwrap_or_default().to_owned();
                dto.output = output.clone();
            }
        }
        dto
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedDto {
    mpv: Option<String>,
    vlc: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineDto {
    ok: bool,
    version: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitDto {
    version: &'static str,
    lang: String,
    sources: Vec<SourceDto>,
    active: Option<String>,
    player: PlayerChoice,
    player_path: String,
    user_agent: String,
    default_user_agent: &'static str,
    show_logos: bool,
    volume: u8,
    muted: bool,
    check_updates: bool,
    update_failed: bool,
    has_pin: bool,
    detected: DetectedDto,
    engine: EngineDto,
    dev: DevOptions,
}

fn detected_dto(d: &Detected) -> DetectedDto {
    DetectedDto {
        mpv: d.mpv.as_ref().map(|p| p.display().to_string()),
        vlc: d.vlc.as_ref().map(|p| p.display().to_string()),
    }
}

fn engine_dto(d: &Detected) -> EngineDto {
    match vlc::engine(d.vlc.as_deref()) {
        Ok(e) => EngineDto {
            ok: true,
            version: Some(e.version.clone()),
            error: None,
        },
        Err(e) => EngineDto {
            ok: false,
            version: None,
            error: Some(e.to_owned()),
        },
    }
}

#[tauri::command]
pub async fn init(state: State<'_, AppState>) -> Result<InitDto, String> {
    let detected = lock(&state.detected).clone();
    let engine = engine_dto(&detected);
    let s = lock(&state.settings);
    Ok(InitDto {
        version: env!("CARGO_PKG_VERSION"),
        lang: s.lang.clone(),
        sources: s.sources.iter().map(SourceDto::from).collect(),
        active: s.active.clone(),
        player: s.player,
        player_path: s.player_path.clone(),
        user_agent: s.user_agent.clone(),
        default_user_agent: net::DEFAULT_USER_AGENT,
        show_logos: s.show_logos,
        volume: s.volume,
        muted: s.muted,
        check_updates: s.check_updates,
        update_failed: self_update::just_failed(),
        has_pin: s.pin.is_some(),
        detected: detected_dto(&detected),
        engine,
        dev: state.dev.clone(),
    })
}

/// `lang` es lo elegido (`auto`, `es`, `en`); `resolved`, el idioma que se
/// usa de verdad (con `auto`, el de Windows).
#[tauri::command]
pub fn set_lang(state: State<'_, AppState>, lang: String, resolved: String) {
    crate::i18n::set_english(resolved == "en");
    let mut s = lock(&state.settings);
    if s.lang != lang && matches!(lang.as_str(), "auto" | "es" | "en") {
        s.lang = lang;
        state.persist(&s);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    player: Option<PlayerChoice>,
    player_path: Option<String>,
    user_agent: Option<String>,
    show_logos: Option<bool>,
    check_updates: Option<bool>,
}

#[tauri::command]
pub fn update_settings(state: State<'_, AppState>, patch: SettingsPatch) {
    let mut s = lock(&state.settings);
    if let Some(v) = patch.player {
        s.player = v;
    }
    if let Some(v) = patch.player_path {
        s.player_path = v;
    }
    if let Some(v) = patch.user_agent {
        s.user_agent = if v.trim().is_empty() {
            net::DEFAULT_USER_AGENT.to_owned()
        } else {
            v.trim().to_owned()
        };
    }
    if let Some(v) = patch.show_logos {
        s.show_logos = v;
    }
    if let Some(v) = patch.check_updates {
        s.check_updates = v;
    }
    state.persist(&s);
}

/// ¿Hay una versión nueva en GitHub? En modo de desarrollo solo se pregunta
/// a `IPTV_UPDATE_URL`.
#[tauri::command]
pub async fn check_update(state: State<'_, AppState>) -> Result<Option<update::Update>, String> {
    if state.dev.active() && state.dev.update_url.is_none() {
        return Ok(None);
    }
    let api = state.dev.update_url.clone();
    tauri::async_runtime::spawn_blocking(move || update::latest(api.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[derive(Clone, Serialize)]
struct UpdateProgress {
    done: u64,
    total: u64,
}

/// Descarga y comprueba la versión nueva. Devuelve `false` si se cancela.
#[tauri::command]
pub async fn update_download(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    version: String,
) -> Result<bool, String> {
    let api = state.dev.update_url.clone();
    // Cada descarga tiene su aviso: si queda una anterior, se cancela.
    let cancel = Arc::new(AtomicBool::new(false));
    std::mem::replace(&mut *lock(&state.update_cancel), Arc::clone(&cancel))
        .store(true, Ordering::Relaxed);
    let ready = tauri::async_runtime::spawn_blocking(move || {
        library::guarded(|| {
            let progress = |done, total| {
                let _ = app.emit("update-progress", UpdateProgress { done, total });
            };
            self_update::download(&version, api.as_deref(), progress, &cancel)
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    let Some(ready) = ready else {
        return Ok(false);
    };
    *lock(&state.update_ready) = Some(ready);
    Ok(true)
}

#[tauri::command]
pub fn update_cancel(state: State<'_, AppState>) {
    lock(&state.update_cancel).store(true, Ordering::Relaxed);
}

/// Pone la versión descargada: cierra Ondalia y se vuelve a abrir la nueva.
#[tauri::command]
pub fn update_apply(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(ready) = lock(&state.update_ready).take() {
        ready.launch()?;
        app.exit(0);
    }
    Ok(())
}

/// Abre en el navegador una página del proyecto (versiones, donaciones).
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    update::open(&url)
}

/// La interfaz ya ha apuntado por dónde iba: se cierra la ventana (ver
/// `on_close_requested` en `main.rs`).
#[tauri::command]
pub async fn app_close(window: tauri::Window) {
    let _ = window.close();
}

#[tauri::command]
pub fn detect_players(state: State<'_, AppState>) -> DetectedDto {
    let d = Detected::scan();
    let dto = detected_dto(&d);
    *lock(&state.detected) = d;
    dto
}

// ---------------------------------------------------------------------------
// Fuentes
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceForm {
    editing: Option<String>,
    name: String,
    xtream: bool,
    location: String,
    server: String,
    username: String,
    password: String,
    m3u8: bool,
}

fn default_name(kind: &SourceKind) -> String {
    match kind {
        SourceKind::Xtream { server, .. } => {
            server.split("://").nth(1).unwrap_or(server).to_owned()
        }
        SourceKind::M3u { location } => {
            let loc = location.expose().unwrap_or_default().trim_end_matches('/');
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
                    .unwrap_or_else(|| tr!("Lista M3U", "M3U playlist"))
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

#[tauri::command]
pub fn save_source(state: State<'_, AppState>, form: SourceForm) -> Result<SourceDto, String> {
    let kind = if form.xtream {
        if form.server.trim().is_empty()
            || form.username.trim().is_empty()
            || form.password.trim().is_empty()
        {
            return Err(tr!(
                "Rellena el servidor, el usuario y la contraseña.",
                "Fill in the server, username and password."
            ));
        }
        SourceKind::Xtream {
            server: xtream::normalize_server(&form.server),
            username: form.username.trim().to_owned(),
            password: Secret::new(form.password.trim()),
            output: if form.m3u8 { "m3u8" } else { "ts" }.to_owned(),
        }
    } else {
        if form.location.trim().is_empty() {
            return Err(tr!(
                "Indica el enlace o el archivo de la lista.",
                "Enter the playlist link or choose its file."
            ));
        }
        SourceKind::M3u {
            location: Secret::new(form.location.trim()),
        }
    };
    let name = if form.name.trim().is_empty() {
        default_name(&kind)
    } else {
        form.name.trim().to_owned()
    };

    let mut s = lock(&state.settings);
    let source = match form
        .editing
        .and_then(|id| s.sources.iter().position(|x| x.id == id))
    {
        Some(i) => {
            s.sources[i].name = name;
            s.sources[i].kind = kind;
            s.sources[i].clone()
        }
        None => {
            let src = Source {
                id: new_id(),
                name,
                kind,
            };
            s.sources.push(src.clone());
            src
        }
    };
    s.active = Some(source.id.clone());
    state.persist(&s);
    Ok(SourceDto::from(&source))
}

/// Si se pega el enlace `get.php?username=...&password=...` completo, se
/// sacan de él el servidor, el usuario y la contraseña.
#[tauri::command]
pub fn parse_xtream_link(link: String) -> Option<(String, String, String)> {
    xtream::parse_get_php_link(&link)
}

#[tauri::command]
pub fn delete_source(state: State<'_, AppState>, id: String) -> Option<String> {
    let mut s = lock(&state.settings);
    s.sources.retain(|x| x.id != id);
    s.favorites.remove(&id);
    s.hidden.remove(&id);
    {
        let mut h = lock(&state.history);
        h.forget_source(&id);
        state.persist_history(&h);
    }
    if s.active.as_deref() == Some(id.as_str()) {
        s.active = s.sources.first().map(|x| x.id.clone());
    }
    state.persist(&s);
    s.active.clone()
}

#[tauri::command]
pub fn set_active_source(state: State<'_, AppState>, id: String) {
    let mut s = lock(&state.settings);
    if s.sources.iter().any(|x| x.id == id) {
        s.active = Some(id);
        state.persist(&s);
    }
}

#[tauri::command]
pub async fn pick_m3u_file() -> Option<String> {
    tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("M3U", &["m3u", "m3u8", "txt"])
            .pick_file()
            .map(|p| p.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

// ---------------------------------------------------------------------------
// Biblioteca
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn load_library(
    state: State<'_, AppState>,
    source_id: String,
) -> Result<Response, String> {
    let (src, ua) = {
        let s = lock(&state.settings);
        let src = s
            .sources
            .iter()
            .find(|x| x.id == source_id)
            .cloned()
            .ok_or_else(|| tr!("Esa lista ya no existe.", "That list no longer exists."))?;
        (src, s.user_agent.clone())
    };
    let loaded = tauri::async_runtime::spawn_blocking(move || {
        library::guarded(|| library::load_source(&src, &ua))
    })
    .await
    .map_err(|e| e.to_string())??;

    let lib = Arc::new(loaded.library);
    *lock(&state.library) = Some((source_id.clone(), Arc::clone(&lib)));
    lock(&state.series).clear();
    let (favorites, hidden) = {
        let s = lock(&state.settings);
        let set = |m: &HashMap<String, std::collections::BTreeSet<String>>| {
            m.get(&source_id)
                .map(|f| f.iter().cloned().collect())
                .unwrap_or_default()
        };
        (set(&s.favorites), set(&s.hidden))
    };
    let history = lock(&state.history).entries(&source_id);

    let dto = LibraryDto {
        source_id,
        items: lib.items.iter().map(ItemDto::from).collect(),
        groups: &lib.groups,
        account: loaded.account.map(|a| AccountDto {
            status: a.status,
            expires: a.expires,
            active_cons: a.active_cons,
            max_connections: a.max_connections,
        }),
        warnings: loaded.warnings,
        favorites,
        hidden,
        history,
    };
    // Las listas grandes ocupan varios MB: se serializan una sola vez.
    let json = serde_json::to_string(&dto).map_err(|e| e.to_string())?;
    Ok(Response::new(InvokeResponseBody::Json(json)))
}

#[tauri::command]
pub fn toggle_favorite(state: State<'_, AppState>, item_id: String) -> bool {
    let mut s = lock(&state.settings);
    let Some(active) = s.active.clone() else {
        return false;
    };
    let favs = s.favorites.entry(active).or_default();
    let now = if favs.remove(&item_id) {
        false
    } else {
        favs.insert(item_id);
        true
    };
    state.persist(&s);
    now
}

// ---------------------------------------------------------------------------
// Lo visto y las categorías ocultas
// ---------------------------------------------------------------------------

/// Apunta por dónde va una película o episodio, o un canal visto.
#[tauri::command]
pub fn history_put(state: State<'_, AppState>, entry: Entry) {
    let Some(source) = state.library_source() else {
        return;
    };
    let mut h = lock(&state.history);
    h.put(&source, entry);
    state.persist_history(&h);
}

/// Quita algo de «Seguir viendo» (en una serie, todos sus episodios).
#[tauri::command]
pub fn history_remove(state: State<'_, AppState>, item_id: String) {
    let Some(source) = state.library_source() else {
        return;
    };
    let mut h = lock(&state.history);
    h.remove(&source, &item_id);
    state.persist_history(&h);
}

/// Categorías ocultas de la lista activa (`tipo:categoría`).
#[tauri::command]
pub fn set_hidden(
    state: State<'_, AppState>,
    groups: Vec<String>,
    pin: Option<String>,
) -> Result<(), String> {
    if !state.pin_ok(pin.as_deref()) {
        return Err(tr!("El PIN no es correcto.", "The PIN isn't correct."));
    }
    let mut s = lock(&state.settings);
    let Some(active) = s.active.clone() else {
        return Ok(());
    };
    if groups.is_empty() {
        s.hidden.remove(&active);
    } else {
        s.hidden.insert(active, groups.into_iter().collect());
    }
    state.persist(&s);
    Ok(())
}

#[tauri::command]
pub fn check_pin(state: State<'_, AppState>, pin: String) -> bool {
    state.pin_ok(Some(&pin))
}

/// Pone, cambia o quita (`new` vacío) el PIN. Si ya hay uno, hay que darlo.
#[tauri::command]
pub fn set_pin(
    state: State<'_, AppState>,
    current: Option<String>,
    new: Option<String>,
) -> Result<(), String> {
    if !state.pin_ok(current.as_deref()) {
        return Err(tr!("El PIN no es correcto.", "The PIN isn't correct."));
    }
    let new = new.map(|p| p.trim().to_owned()).filter(|p| !p.is_empty());
    if let Some(p) = &new
        && (p.len() < 4 || p.len() > 8 || !p.chars().all(|c| c.is_ascii_digit()))
    {
        return Err(tr!(
            "El PIN tiene que ser de 4 a 8 números.",
            "The PIN must be 4 to 8 digits."
        ));
    }
    let mut s = lock(&state.settings);
    s.pin = new.as_deref().map(pin_hash);
    state.persist(&s);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeDto {
    title: Option<String>,
    num: String,
    plot: Option<String>,
    image: Option<String>,
    duration: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonDto {
    number: String,
    episodes: Vec<EpisodeDto>,
}

#[tauri::command]
pub async fn series_info(
    state: State<'_, AppState>,
    item_id: String,
) -> Result<Vec<SeasonDto>, String> {
    let item = state.item(&item_id)?;
    let creds = state.active_creds()?;
    let series_id = item.xtream_id.clone().unwrap_or_default();
    let ua = state.user_agent();
    let seasons = tauri::async_runtime::spawn_blocking(move || {
        library::guarded(|| xtream::series_info(&net::agent(&ua), &creds, &series_id))
    })
    .await
    .map_err(|e| e.to_string())??;
    let dto = seasons
        .iter()
        .map(|s| SeasonDto {
            number: s.number.clone(),
            episodes: s
                .episodes
                .iter()
                .map(|e| EpisodeDto {
                    title: e.title.clone(),
                    num: e.num.clone(),
                    plot: e.plot.clone(),
                    image: e.image.clone(),
                    duration: e.duration.clone(),
                })
                .collect(),
        })
        .collect();
    lock(&state.series).insert(item_id, seasons);
    Ok(dto)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VodInfoDto {
    plot: Option<String>,
    cast: Option<String>,
    director: Option<String>,
    genre: Option<String>,
    year: Option<String>,
    rating: Option<String>,
    duration: Option<String>,
    backdrop: Option<String>,
}

#[tauri::command]
pub async fn vod_info(state: State<'_, AppState>, item_id: String) -> Result<VodInfoDto, String> {
    let item = state.item(&item_id)?;
    let creds = state.active_creds()?;
    let vod_id = item.xtream_id.clone().unwrap_or_default();
    let ua = state.user_agent();
    let v = tauri::async_runtime::spawn_blocking(move || {
        library::guarded(|| xtream::vod_info(&net::agent(&ua), &creds, &vod_id))
    })
    .await
    .map_err(|e| e.to_string())??;
    // Lo que se ve en la ficha también sirve para filtrar por persona.
    if let Some(source_id) = state.library_source() {
        let found = people::People {
            cast: v.cast.clone(),
            director: v.director.clone(),
        };
        state.with_people(&source_id, |c| {
            c.insert(item_id, found);
            c.save(false);
        });
    }
    Ok(VodInfoDto {
        plot: v.plot,
        cast: v.cast,
        director: v.director,
        genre: v.genre,
        year: v.year,
        rating: v.rating,
        duration: v.duration,
        backdrop: v.backdrop,
    })
}

/// Reparto ya conocido de las películas de la lista cargada.
#[tauri::command]
pub fn people_known(state: State<'_, AppState>) -> HashMap<String, people::People> {
    match state.library_source() {
        Some(source_id) => state.with_people(&source_id, |c| c.entries.clone()),
        None => HashMap::new(),
    }
}

/// Pide al servidor el reparto de estas películas y lo guarda. Devuelve solo
/// las que respondieron; `last` guarda en disco ya, sin esperar.
#[tauri::command]
pub async fn people_fetch(
    state: State<'_, AppState>,
    ids: Vec<String>,
    last: bool,
) -> Result<HashMap<String, people::People>, String> {
    let creds = state.active_creds()?;
    let source_id = state.library_source().unwrap_or_default();
    let jobs: Vec<(String, String)> = {
        let library = lock(&state.library);
        let Some((_, lib)) = library.as_ref() else {
            return Ok(HashMap::new());
        };
        let wanted: std::collections::HashSet<&str> = ids.iter().map(String::as_str).collect();
        lib.items
            .iter()
            .filter(|it| it.kind == Kind::Movie && wanted.contains(it.id.as_str()))
            .filter_map(|it| Some((it.id.clone(), it.xtream_id.clone()?)))
            .collect()
    };
    let ua = state.user_agent();
    let found = tauri::async_runtime::spawn_blocking(move || {
        library::guarded(|| Ok(people::fetch(&ua, &creds, jobs)))
    })
    .await
    .map_err(|e| e.to_string())??;
    state.with_people(&source_id, |c| {
        for (id, p) in &found {
            c.insert(id.clone(), p.clone());
        }
        c.save(last);
    });
    Ok(found)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EpgDto {
    start: String,
    end: String,
    start_ts: Option<i64>,
    end_ts: Option<i64>,
    title: String,
    description: String,
}

#[tauri::command]
pub async fn short_epg(state: State<'_, AppState>, item_id: String) -> Result<Vec<EpgDto>, String> {
    let item = state.item(&item_id)?;
    let creds = state.active_creds()?;
    let stream_id = item.xtream_id.clone().unwrap_or_default();
    let ua = state.user_agent();
    let list = tauri::async_runtime::spawn_blocking(move || {
        library::guarded(|| xtream::short_epg(&net::agent(&ua), &creds, &stream_id, 6))
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(list.into_iter().map(EpgDto::from).collect())
}

impl From<xtream::EpgEntry> for EpgDto {
    fn from(e: xtream::EpgEntry) -> Self {
        Self {
            start: e.start,
            end: e.end,
            start_ts: e.start_ts,
            end_ts: e.end_ts,
            title: e.title,
            description: e.description,
        }
    }
}

/// Guía de varios canales a la vez, para la parrilla: unas horas de cada uno.
/// Los canales que fallan no aparecen en la respuesta.
#[tauri::command]
pub async fn epg_grid(
    state: State<'_, AppState>,
    item_ids: Vec<String>,
) -> Result<HashMap<String, Vec<EpgDto>>, String> {
    let creds = state.active_creds()?;
    let jobs: Vec<(String, String)> = item_ids
        .iter()
        .take(60)
        .filter_map(|id| Some((id.clone(), state.item(id).ok()?.xtream_id?)))
        .collect();
    let ua = state.user_agent();
    let found = tauri::async_runtime::spawn_blocking(move || {
        let agent = net::agent(&ua);
        let mut out = HashMap::new();
        // De seis en seis, para no saturar al proveedor.
        for chunk in jobs.chunks(6) {
            let results: Vec<_> = std::thread::scope(|scope| {
                let handles: Vec<_> = chunk
                    .iter()
                    .map(|(id, stream)| {
                        let (agent, creds) = (&agent, &creds);
                        scope.spawn(move || {
                            let list =
                                library::guarded(|| xtream::short_epg(agent, creds, stream, 24));
                            (id.clone(), list)
                        })
                    })
                    .collect();
                handles.into_iter().filter_map(|h| h.join().ok()).collect()
            });
            for (id, list) in results {
                if let Ok(list) = list {
                    out.insert(id, list.into_iter().map(EpgDto::from).collect());
                }
            }
        }
        out
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(found)
}

// ---------------------------------------------------------------------------
// Reproductor
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayRequest {
    item_id: String,
    season: Option<usize>,
    episode: Option<usize>,
    title: String,
    subtitle: String,
    /// Seguir por donde se dejó (milisegundos).
    start_ms: Option<i64>,
}

/// URL y cabeceras de lo que se pide (un elemento o un episodio).
fn resolve(state: &AppState, req: &PlayRequest) -> Result<Media, String> {
    let item = state.item(&req.item_id)?;
    let url = match (req.season, req.episode) {
        (Some(s), Some(e)) => lock(&state.series)
            .get(&req.item_id)
            .and_then(|seasons| seasons.get(s))
            .and_then(|season| season.episodes.get(e))
            .map(|ep| ep.url.clone()),
        _ => item.url.clone(),
    }
    .ok_or_else(|| {
        tr!(
            "No hay enlace para reproducir esto.",
            "There's no link to play this."
        )
    })?;
    // El título lleva el episodio («Serie  T1:E3»), para el reproductor externo.
    let title = if item.kind == Kind::Live || req.subtitle.trim().is_empty() {
        req.title.clone()
    } else {
        format!("{}  {}", req.title, req.subtitle)
    };
    Ok(Media {
        title,
        live: item.kind == Kind::Live,
        item_id: Some(item.id.clone()),
        url,
        headers: item.headers.clone(),
        start_ms: req.start_ms,
    })
}

#[tauri::command]
pub fn player_open(state: State<'_, AppState>, req: PlayRequest) -> Result<(), String> {
    let media = resolve(&state, &req)?;
    let detected = lock(&state.detected).clone();
    let engine = vlc::engine(detected.vlc.as_deref()).map_err(str::to_owned)?;
    let hwnd = state
        .video
        .get()
        .map_or(std::ptr::null_mut(), VideoHost::handle);
    let ua = state.user_agent();
    let mut session = lock(&state.session);
    if let Some(old) = session.take() {
        old.stop();
    }
    *session = Some(Session::new(engine, media, &ua, hwnd));
    Ok(())
}

/// Dónde se ve el vídeo, en píxeles físicos dentro de la página; `None` lo
/// oculta (por ejemplo, mientras hay un diálogo encima).
#[tauri::command]
pub fn player_rect(state: State<'_, AppState>, rect: Option<Rect>) {
    if let Some(video) = state.video.get() {
        video.place(rect);
    }
}

#[tauri::command]
pub fn player_pause(state: State<'_, AppState>, paused: bool) {
    if let Some(s) = lock(&state.session).as_mut() {
        s.set_pause(paused);
    }
}

#[tauri::command]
pub fn player_seek(state: State<'_, AppState>, ms: i64, relative: bool) {
    if let Some(s) = lock(&state.session).as_mut() {
        if relative {
            s.seek_by(ms);
        } else {
            s.seek_to(ms);
        }
    }
}

/// Subtítulos: el id de una pista, o -1 para quitarlos.
#[tauri::command]
pub fn player_subtitle(state: State<'_, AppState>, id: i32) {
    if let Some(s) = lock(&state.session).as_ref() {
        s.set_subtitle(id);
    }
}

/// Pista de audio (idioma).
#[tauri::command]
pub fn player_audio_track(state: State<'_, AppState>, id: i32) {
    if let Some(s) = lock(&state.session).as_ref() {
        s.set_audio_track(id);
    }
}

#[tauri::command]
pub fn player_volume(state: State<'_, AppState>, volume: u8, muted: bool) {
    let volume = volume.min(100);
    {
        let mut s = lock(&state.settings);
        s.volume = volume;
        s.muted = muted;
        state.persist(&s);
    }
    if let Some(s) = lock(&state.session).as_ref() {
        s.apply_audio(volume, muted);
    }
}

#[tauri::command]
pub fn player_close(state: State<'_, AppState>) {
    if let Some(video) = state.video.get() {
        video.place(None);
    }
    if let Some(s) = lock(&state.session).take() {
        s.stop();
    }
}

#[tauri::command]
pub fn player_retry(state: State<'_, AppState>) {
    if let Some(s) = lock(&state.session).as_mut() {
        s.retry();
    }
}

/// Abre en mpv, VLC u otro programa. Devuelve el nombre del programa.
#[tauri::command]
pub fn play_external(state: State<'_, AppState>, req: PlayRequest) -> Result<String, String> {
    let media = resolve(&state, &req)?;
    let (choice, path) = {
        let s = lock(&state.settings);
        // Con «Auto» (integrado), fuera se usa mpv o VLC, el que haya.
        (s.player, s.player_path.clone())
    };
    let detected = lock(&state.detected).clone();
    let mut headers = media.headers.clone();
    if headers.user_agent.is_none() {
        headers.user_agent = Some(state.user_agent());
    }
    player::play(choice, &path, &detected, &media.url, &media.title, &headers)
}
