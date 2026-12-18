// Sin consola en las compilaciones release de Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dev;
mod icon;
mod icons;
mod m3u;
mod model;
mod net;
mod player;
mod theme;
mod util;
mod widgets;
mod xtream;

use eframe::egui;

fn main() -> eframe::Result {
    let dev = dev::DevOptions::from_env();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("IPTV Player")
            .with_app_id("iptv-rs")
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
        "iptv-rs",
        options,
        Box::new(|cc| Ok(Box::new(app::IptvApp::new(cc, dev)))),
    )
}
