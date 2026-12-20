//! Configuración guardada: fuentes, favoritos y preferencias.
//!
//! Se guarda en `%APPDATA%\iptv-rs\data\settings.json`, la misma carpeta que
//! usaban las versiones anteriores. La primera vez se importa lo que hubiera
//! en `app.ron` (el formato de la versión con egui), así nadie pierde sus
//! listas al actualizar.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::net;
use crate::player::PlayerChoice;

/// Carpeta de datos. El nombre `iptv-rs` es el de siempre: cambiarlo haría
/// que los usuarios perdieran sus fuentes.
pub fn data_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    base.map(|b| b.join("iptv-rs").join("data"))
}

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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sources: Vec<Source>,
    pub active: Option<String>,
    pub player: PlayerChoice,
    pub player_path: String,
    pub user_agent: String,
    /// Favoritos por fuente (id de fuente -> ids de elementos).
    pub favorites: HashMap<String, BTreeSet<String>>,
    pub show_logos: bool,
    pub volume: u8,
    pub muted: bool,
    /// `auto` (el idioma de Windows), `es` o `en`.
    pub lang: String,
    /// Mirar al abrir si hay una versión nueva en GitHub.
    pub check_updates: bool,
    /// Categorías ocultas por fuente (id de fuente -> `tipo:categoría`).
    pub hidden: HashMap<String, BTreeSet<String>>,
    /// Huella del PIN que protege las categorías ocultas (ver `pin_hash`).
    pub pin: Option<String>,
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
            show_logos: true,
            volume: 80,
            muted: false,
            lang: "auto".to_owned(),
            check_updates: true,
            hidden: HashMap::new(),
            pin: None,
        }
    }
}

/// El PIN no se guarda tal cual: quien abra `settings.json` no lo lee.
pub fn pin_hash(pin: &str) -> String {
    Sha256::digest(format!("ondalia-pin:{}", pin.trim()).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Settings {
    /// Lee la configuración (o importa la de la versión anterior).
    pub fn load() -> Self {
        let mut s = data_dir()
            .and_then(|dir| {
                read_json(&dir.join("settings.json")).or_else(|| read_eframe(&dir.join("app.ron")))
            })
            .unwrap_or_default();
        s.repair();
        s
    }

    /// Corrige valores que ya no sirven.
    fn repair(&mut self) {
        // La 0.1.0 usaba «iptv-rs/x.y.z», que algunos proveedores rechazan.
        if self.user_agent.trim().is_empty() || self.user_agent.starts_with("iptv-rs/") {
            self.user_agent = net::DEFAULT_USER_AGENT.to_owned();
        }
        if !matches!(self.lang.as_str(), "auto" | "es" | "en") {
            self.lang = "auto".to_owned();
        }
        if self
            .active
            .as_ref()
            .is_none_or(|id| !self.sources.iter().any(|x| &x.id == id))
        {
            self.active = self.sources.first().map(|x| x.id.clone());
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = data_dir().ok_or("no data dir")?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Se escribe aparte y se renombra: un corte a medias no deja el
        // fichero roto.
        let tmp = dir.join("settings.json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dir.join("settings.json")).map_err(|e| e.to_string())
    }

    pub fn active_source(&self) -> Option<&Source> {
        let id = self.active.as_ref()?;
        self.sources.iter().find(|x| &x.id == id)
    }
}

fn read_json(path: &std::path::Path) -> Option<Settings> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Configuración de la versión con egui: `app.ron` es un mapa de texto a
/// texto, y la clave `app` contiene los ajustes, también en RON.
fn read_eframe(path: &std::path::Path) -> Option<Settings> {
    let text = std::fs::read_to_string(path).ok()?;
    parse_eframe(&text)
}

fn parse_eframe(text: &str) -> Option<Settings> {
    let map: HashMap<String, String> = ron::from_str(text).ok()?;
    ron::from_str(map.get("app")?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_the_egui_settings() {
        // Lo que guardaba la 0.2.0, con un campo que ya no existe (`dark`).
        let inner = r#"(sources:[(id:"src-1",name:"Casa",kind:Xtream(server:"http://h:8080",username:"u",password:"p",output:"ts")),(id:"src-2",name:"Lista",kind:M3u(location:"http://x/l.m3u"))],active:Some("src-2"),player:Auto,player_path:"",user_agent:"iptv-rs/0.1.0",favorites:{"src-2":["a","b"]},dark:true,show_logos:false,volume:55,muted:true)"#;
        let mut map = HashMap::new();
        map.insert("app".to_owned(), inner.to_owned());
        map.insert("egui".to_owned(), "()".to_owned());
        let file = ron::to_string(&map).unwrap();

        let mut s = parse_eframe(&file).expect("se importa");
        s.repair();
        assert_eq!(s.sources.len(), 2);
        assert_eq!(s.active.as_deref(), Some("src-2"));
        assert_eq!(s.favorites["src-2"].len(), 2);
        assert_eq!(s.volume, 55);
        assert!(s.muted && !s.show_logos);
        assert_eq!(s.user_agent, net::DEFAULT_USER_AGENT);
        assert_eq!(s.lang, "auto");
        assert!(matches!(s.sources[0].kind, SourceKind::Xtream { .. }));
    }

    /// Comprueba la importación con un `app.ron` real sin mostrar sus datos:
    /// solo recuentos. `IPTV_MIGRATE_FROM=<ruta> cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn imports_a_real_file_counts_only() {
        let path = std::env::var("IPTV_MIGRATE_FROM").expect("IPTV_MIGRATE_FROM");
        let mut s = read_eframe(std::path::Path::new(&path)).expect("se importa");
        s.repair();
        let xtream = s
            .sources
            .iter()
            .filter(|x| matches!(x.kind, SourceKind::Xtream { .. }))
            .count();
        let favs: usize = s.favorites.values().map(BTreeSet::len).sum();
        println!(
            "listas: {} (xtream: {}, m3u: {}), activa válida: {}, favoritos: {}",
            s.sources.len(),
            xtream,
            s.sources.len() - xtream,
            s.active_source().is_some(),
            favs
        );
    }

    #[test]
    fn the_pin_is_stored_as_a_hash() {
        let h = pin_hash(" 1234 ");
        assert_eq!(h.len(), 64);
        assert_eq!(h, pin_hash("1234"));
        assert_ne!(h, pin_hash("1235"));
        assert!(!h.contains("1234"));
    }

    #[test]
    fn old_settings_files_get_the_new_defaults() {
        let s: Settings = serde_json::from_str(r#"{"sources":[],"volume":40}"#).unwrap();
        assert!(s.check_updates && s.hidden.is_empty() && s.pin.is_none());
        assert_eq!(s.volume, 40);
    }

    #[test]
    fn repairs_a_missing_active_source() {
        let mut s = Settings {
            sources: vec![Source {
                id: "a".into(),
                name: "A".into(),
                kind: SourceKind::M3u {
                    location: "x".into(),
                },
            }],
            active: Some("gone".into()),
            ..Default::default()
        };
        s.repair();
        assert_eq!(s.active.as_deref(), Some("a"));
    }
}
