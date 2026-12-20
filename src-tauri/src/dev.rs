//! Modo de desarrollo para revisar la interfaz sin intervención manual.
//!
//! - `IPTV_DEMO=<ruta.m3u o URL>`: arranca con esa lista como única fuente y
//!   no guarda nada en la configuración del usuario. Un enlace
//!   `.../get.php?username=...&password=...` se abre como cuenta Xtream.
//! - `IPTV_VIEW=home|live|movies|series|mylist|search|settings|form|welcome|detail`:
//!   abre esa pantalla (`welcome` arranca sin fuentes; `detail` abre la ficha
//!   del primer elemento con imagen).
//! - `IPTV_PLAY=mini|large|full`: reproduce el primer elemento de la pantalla,
//!   sin sonido, en ese tamaño.
//! - `IPTV_SEEK=<segundos>`: con `IPTV_PLAY`, salta a ese segundo.
//! - `IPTV_LANG=es|en`: fuerza el idioma.
//! - `IPTV_UPDATE_URL=<url>`: pregunta por la versión nueva ahí y no en
//!   GitHub (sin ella, en modo de desarrollo no se pregunta).

use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevOptions {
    pub demo: Option<String>,
    pub view: Option<String>,
    pub play: Option<String>,
    pub seek: Option<i64>,
    pub lang: Option<String>,
    pub update_url: Option<String>,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|s| !s.trim().is_empty())
}

impl DevOptions {
    pub fn from_env() -> Self {
        Self {
            demo: var("IPTV_DEMO"),
            view: var("IPTV_VIEW"),
            play: var("IPTV_PLAY"),
            seek: var("IPTV_SEEK").and_then(|s| s.trim().parse::<i64>().ok()),
            lang: var("IPTV_LANG"),
            update_url: var("IPTV_UPDATE_URL"),
        }
    }

    /// En modo de desarrollo no se guarda la configuración del usuario.
    pub fn active(&self) -> bool {
        self.demo.is_some()
            || self.view.is_some()
            || self.play.is_some()
            || self.lang.is_some()
            || self.update_url.is_some()
    }
}
