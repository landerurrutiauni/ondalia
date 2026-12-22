//! Versiones nuevas (las releases de GitHub) y los enlaces del proyecto que
//! la app abre en el navegador.
//!
//! Lo único que se envía a GitHub es la petición de la última versión: sin
//! datos de la persona ni de sus listas.

use std::time::Duration;

use serde::Serialize;

use crate::{net, self_update};

const LATEST_API: &str = "https://api.github.com/repos/landerurrutiauni/ondalia/releases/latest";
const RELEASES: &str = "https://github.com/landerurrutiauni/ondalia/releases/latest";

/// Lo que la app puede abrir en el navegador: solo páginas del proyecto.
const ALLOWED: [&str; 2] = [
    "https://github.com/landerurrutiauni/ondalia",
    "https://github.com/sponsors/landerurrutiauni",
];

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub version: String,
    /// Página de la versión, para ver qué cambia o descargarla.
    pub url: String,
    /// Esta copia puede ponerla sola (ver `self_update`).
    pub can_install: bool,
}

/// La versión publicada más reciente, si es más nueva que esta. Da error si
/// no se pudo preguntar (sin conexión, por ejemplo). `api` cambia la
/// dirección (solo en las pruebas).
pub fn latest(api: Option<&str>) -> Result<Option<Update>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(concat!("Ondalia/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let text = net::get_text(&agent, api.unwrap_or(LATEST_API))?;
    if serde_json::from_str::<serde_json::Value>(&text).is_err() {
        return Err("respuesta de GitHub no válida".into());
    }
    Ok(check(&text, env!("CARGO_PKG_VERSION")).map(|u| Update {
        can_install: u.can_install && self_update::supported(),
        ..u
    }))
}

fn check(json: &str, current: &str) -> Option<Update> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    if v["draft"].as_bool() == Some(true) || v["prerelease"].as_bool() == Some(true) {
        return None;
    }
    let version = v["tag_name"].as_str()?.trim().trim_start_matches('v');
    if !newer(version, current) {
        return None;
    }
    let url = v["html_url"]
        .as_str()
        .filter(|u| allowed(u))
        .unwrap_or(RELEASES);
    // Las versiones firmadas llevan la lista de archivos y su firma. Si faltan
    // (se está publicando aún), solo se ofrece la página.
    let has = |name: &str| {
        v["assets"]
            .as_array()
            .is_some_and(|list| list.iter().any(|a| a["name"].as_str() == Some(name)))
    };
    Some(Update {
        version: version.to_owned(),
        url: url.to_owned(),
        can_install: has(self_update::MANIFEST) && has(self_update::SIGNATURE),
    })
}

/// «1.2.3» como números; lo que va tras un guion («-beta») no cuenta.
fn parse(v: &str) -> Option<[u64; 3]> {
    let mut out = [0; 3];
    let core = v.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    for slot in &mut out {
        *slot = match parts.next() {
            Some(p) => p.parse().ok()?,
            None => 0,
        };
    }
    parts.next().is_none().then_some(out)
}

pub fn newer(candidate: &str, current: &str) -> bool {
    matches!((parse(candidate), parse(current)), (Some(a), Some(b)) if a > b)
}

pub fn allowed(url: &str) -> bool {
    ALLOWED.iter().any(|p| {
        url == *p
            || url
                .strip_prefix(p)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Abre un enlace del proyecto en el navegador.
pub fn open(url: &str) -> Result<(), String> {
    if !allowed(url) {
        return Err("enlace no permitido".into());
    }
    open_in_browser(url)
}

#[cfg(windows)]
fn open_in_browser(url: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (verb, file) = (wide("open"), wide(url));
    // SAFETY: las cadenas acaban en cero y viven hasta que vuelve la llamada.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Según la documentación, un valor mayor que 32 es que ha ido bien.
    if result as isize > 32 {
        Ok(())
    } else {
        Err("no se pudo abrir el navegador".into())
    }
}

#[cfg(not(windows))]
fn open_in_browser(url: &str) -> Result<(), String> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0", "0.4.1"));
        assert!(!newer("0.4.1", "0.4.1"));
        assert!(!newer("0.4.0", "0.4.1"));
        assert!(!newer("0.5.0-beta", "0.5.0"));
        assert!(!newer("basura", "0.4.1"));
    }

    #[test]
    fn reads_the_github_answer() {
        let json = r#"{"tag_name":"v0.5.0","html_url":"https://github.com/landerurrutiauni/ondalia/releases/tag/v0.5.0","draft":false,"prerelease":false}"#;
        assert_eq!(
            check(json, "0.4.1"),
            Some(Update {
                version: "0.5.0".into(),
                url: "https://github.com/landerurrutiauni/ondalia/releases/tag/v0.5.0".into(),
                can_install: false,
            })
        );
        assert_eq!(check(json, "0.5.0"), None);
        let signed =
            r#"{"tag_name":"v0.7.0","assets":[{"name":"update.json"},{"name":"update.json.sig"}]}"#;
        assert!(check(signed, "0.6.2").unwrap().can_install);
        let unsigned = r#"{"tag_name":"v0.7.0","assets":[{"name":"update.json"}]}"#;
        assert!(!check(unsigned, "0.6.2").unwrap().can_install);
        // Una página de otro sitio no se abre: se usa la de siempre.
        let other = r#"{"tag_name":"0.6.0","html_url":"https://ejemplo.com/x"}"#;
        assert_eq!(check(other, "0.5.0").unwrap().url, RELEASES);
        assert_eq!(
            check(r#"{"tag_name":"v9.0.0","prerelease":true}"#, "0.5.0"),
            None
        );
    }

    #[test]
    fn only_opens_project_links() {
        assert!(allowed(
            "https://github.com/landerurrutiauni/ondalia/releases/latest"
        ));
        assert!(allowed("https://github.com/sponsors/landerurrutiauni"));
        assert!(!allowed(
            "https://github.com/landerurrutiauni/ondalia-falsa"
        ));
        assert!(!allowed(
            "https://github.com.evil.com/landerurrutiauni/ondalia"
        ));
        assert!(!allowed("file:///C:/Windows/System32/calc.exe"));
    }
}
