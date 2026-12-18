//! Modo de desarrollo para revisar la interfaz sin intervención manual.
//!
//! - `IPTV_DEMO=<ruta.m3u>`: arranca con esa lista como única fuente y no
//!   guarda nada en la configuración del usuario.
//! - `IPTV_SCREENSHOT=<salida.png>`: cuando la lista ha cargado, selecciona un
//!   canal, guarda una captura de la ventana y cierra la aplicación.
//! - `IPTV_THEME=light`: fuerza el tema claro.
//! - `IPTV_VIEW=form|settings|movies|series|welcome`: abre ese diálogo o
//!   pestaña (`welcome` arranca sin fuentes).
//! - `IPTV_PLAY=mini|large|full`: reproduce el canal seleccionado en el
//!   reproductor integrado y hace la captura cuando hay imagen o un error.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;

#[derive(Clone, Debug, Default)]
pub struct DevOptions {
    pub demo: Option<String>,
    pub screenshot: Option<PathBuf>,
    pub light: bool,
    pub view: Option<String>,
    pub play: Option<String>,
}

impl DevOptions {
    pub fn from_env() -> Self {
        Self {
            demo: std::env::var("IPTV_DEMO").ok().filter(|s| !s.is_empty()),
            screenshot: std::env::var_os("IPTV_SCREENSHOT").map(PathBuf::from),
            light: std::env::var("IPTV_THEME").is_ok_and(|t| t.eq_ignore_ascii_case("light")),
            view: std::env::var("IPTV_VIEW").ok().filter(|s| !s.is_empty()),
            play: std::env::var("IPTV_PLAY").ok().filter(|s| !s.is_empty()),
        }
    }

    /// En modo de desarrollo no se guarda la configuración del usuario.
    pub fn active(&self) -> bool {
        self.demo.is_some()
            || self.screenshot.is_some()
            || self.view.is_some()
            || self.play.is_some()
    }
}

/// Programa la captura y el cierre de la ventana.
pub fn capture(ctx: &egui::Context, out: PathBuf) {
    let ctx2 = ctx.clone();
    ctx.request_screenshot(move |image: Arc<egui::ColorImage>| {
        let [w, h] = image.resolution();
        let result = image::save_buffer(
            &out,
            image.as_raw(),
            w as u32,
            h as u32,
            image::ExtendedColorType::Rgba8,
        );
        match result {
            Ok(()) => eprintln!("Captura guardada en {}", out.display()),
            Err(e) => eprintln!("No se pudo guardar la captura: {e}"),
        }
        ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
        ctx2.request_repaint();
    });
}
