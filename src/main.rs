// Sin consola en las compilaciones release de Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dev;
mod icon;
mod icons;
mod m3u;
mod model;
mod net;
mod playback;
mod player;
mod theme;
mod util;
mod vlc;
mod widgets;
mod xtream;

use std::io::Write as _;
use std::path::PathBuf;

use eframe::egui;

const APP_ID: &str = "iptv-rs";

/// Fichero donde se apuntan los errores inesperados. En Windows la versión
/// final no tiene consola, así que sin él no quedaría rastro de un fallo.
pub(crate) fn error_log() -> Option<PathBuf> {
    eframe::storage_dir(APP_ID).map(|dir| dir.join("errores.log"))
}

fn install_panic_log() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(path) = error_log() {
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
                    "--- iptv-rs {} (Unix {})\n{info}\n{}\n",
                    env!("CARGO_PKG_VERSION"),
                    util::now_unix(),
                    std::backtrace::Backtrace::force_capture()
                );
            }
        }
        default_hook(info);
    }));
}

fn main() -> eframe::Result {
    install_panic_log();
    let dev = dev::DevOptions::from_env();
    let options = eframe::NativeOptions {
        // Las pruebas automáticas no tocan nada guardado, ni la ventana.
        persist_window: !dev.active(),
        viewport: egui::ViewportBuilder::default()
            .with_title("IPTV Player")
            .with_app_id(APP_ID)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0])
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: icon::render(128),
                width: 128,
                height: 128,
            })),
        ..Default::default()
    };
    eframe::run_native(
        APP_ID,
        options,
        Box::new(|cc| Ok(Box::new(app::IptvApp::new(cc, dev)))),
    )
}
