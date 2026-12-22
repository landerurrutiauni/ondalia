// Sin consola en las compilaciones release de Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Ondalia: la interfaz es una página web (Svelte, en `src/`) dentro de una
//! ventana de Tauri, y todo lo demás está aquí en Rust: listas M3U y Xtream,
//! configuración, favoritos y el reproductor de vídeo (libVLC).

mod commands;
mod dev;
mod history;
mod i18n;
mod library;
mod m3u;
mod model;
mod net;
mod people;
mod playback;
mod player;
mod secret;
mod self_update;
mod settings;
mod update;
mod util;
mod video;
mod vlc;
mod xtream;

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{Emitter, Manager};

use commands::{AppState, lock};

/// Fichero donde se apuntan los errores inesperados. En Windows la versión
/// final no tiene consola, así que sin él no quedaría rastro de un fallo.
pub(crate) fn error_log() -> Option<PathBuf> {
    settings::data_dir().map(|dir| dir.join("errores.log"))
}

/// Apunta un error en `errores.log`.
pub(crate) fn log_error(text: &str) {
    let Some(path) = error_log() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            f,
            "--- Ondalia {} (Unix {})\n{text}\n",
            env!("CARGO_PKG_VERSION"),
            util::now_unix(),
        );
    }
}

fn install_panic_log() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_error(&format!(
            "{info}\n{}",
            std::backtrace::Backtrace::force_capture()
        ));
        default_hook(info);
    }));
}

/// Lo que se espera a la interfaz al cerrar con algo puesto.
const CLOSE_GRACE: Duration = Duration::from_millis(1500);
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Al cerrar la ventana con algo reproduciéndose, la interfaz apunta antes
/// por dónde iba («Seguir viendo»; si no, se perderían hasta 15 s) y luego
/// llama a `app_close`. Si no contesta a tiempo, se cierra igual, y un
/// segundo intento de cerrar ya no espera.
fn on_close_requested(window: &tauri::Window, api: &tauri::CloseRequestApi) {
    let playing = lock(&window.state::<AppState>().session).is_some();
    if window.label() != "main" || !playing || CLOSING.swap(true, Ordering::SeqCst) {
        return;
    }
    api.prevent_close();
    let _ = window.emit("closing", ());
    let window = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(CLOSE_GRACE);
        let _ = window.close();
    });
}

/// Cuenta a la interfaz cómo va el reproductor, varias veces por segundo.
fn spawn_player_ticker(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            std::thread::sleep(Duration::from_millis(200));
            let state = app.state::<AppState>();
            let (volume, muted) = {
                let s = lock(&state.settings);
                (s.volume, s.muted)
            };
            let status = lock(&state.session).as_mut().map(|s| {
                s.tick(volume, muted);
                s.status()
            });
            if status != last {
                if let Some(st) = &status {
                    let _ = app.emit("player", st);
                }
                last = status;
            }
        }
    });
}

fn main() {
    install_panic_log();
    if self_update::finish_if_asked() {
        return;
    }
    self_update::clean_up();
    let dev = dev::DevOptions::from_env();
    let dev_active = dev.active();
    let settings = settings::Settings::load();
    if settings.outdated && !dev_active {
        // Lo que quedara sin cifrar se cifra ya, sin esperar a otro cambio.
        let _ = settings.save();
    }
    let lang = dev.lang.clone().unwrap_or_else(|| settings.lang.clone());
    i18n::set_english(lang == "en");

    let mut builder = tauri::Builder::default();
    if !dev_active {
        // Recuerda el tamaño y la posición de la ventana (no en las pruebas).
        builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());
    }
    builder
        .manage(AppState::new(settings, dev))
        .setup(move |app| {
            let window = app.get_webview_window("main").expect("ventana principal");
            if dev_active {
                let _ = window.maximize();
            }
            if let Some(video) = video::VideoHost::create(&window) {
                let _ = app.state::<AppState>().video.set(video);
            }
            spawn_player_ticker(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                on_close_requested(window, api);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::init,
            commands::set_lang,
            commands::update_settings,
            commands::check_update,
            commands::update_download,
            commands::update_cancel,
            commands::update_apply,
            commands::open_link,
            commands::app_close,
            commands::detect_players,
            commands::save_source,
            commands::parse_xtream_link,
            commands::delete_source,
            commands::set_active_source,
            commands::pick_m3u_file,
            commands::load_library,
            commands::toggle_favorite,
            commands::history_put,
            commands::history_remove,
            commands::set_hidden,
            commands::check_pin,
            commands::set_pin,
            commands::series_info,
            commands::vod_info,
            commands::people_known,
            commands::people_fetch,
            commands::short_epg,
            commands::epg_grid,
            commands::player_open,
            commands::player_rect,
            commands::player_pause,
            commands::player_seek,
            commands::player_volume,
            commands::player_subtitle,
            commands::player_audio_track,
            commands::player_close,
            commands::player_retry,
            commands::play_external,
        ])
        .build(tauri::generate_context!())
        .expect("error al arrancar Ondalia")
        .run(|app, event| {
            // Lo último que se ha sabido del reparto se guarda al salir.
            if let tauri::RunEvent::Exit = event
                && let Some(cache) = lock(&app.state::<AppState>().people).as_mut()
            {
                cache.save(true);
            }
        });
}
