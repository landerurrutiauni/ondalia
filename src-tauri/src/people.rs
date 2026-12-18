//! Reparto y dirección de las películas de Xtream, para filtrar por persona.
//!
//! La lista de películas de Xtream no trae el reparto: solo lo da la ficha de
//! cada una (`get_vod_info`). Se pide ficha a ficha cuando el usuario quiere
//! buscar en todas, varias a la vez, y se guarda en disco por lista. Así solo
//! hace falta una vez; después, solo para las películas nuevas.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::xtream::{self, Creds};

/// Fichas que se piden a la vez. Pocas, para no cargar al servidor.
const WORKERS: usize = 6;

/// Cada cuánto se guarda en disco como mucho mientras se van descargando.
const SAVE_EVERY: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct People {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub director: Option<String>,
}

/// Lo que ya se sabe de una lista, por id de elemento («movie:123»). Una
/// película sin reparto se guarda vacía para no volver a pedirla.
pub struct Cache {
    pub source_id: String,
    pub entries: HashMap<String, People>,
    /// Archivo donde se guarda. `None` en modo de desarrollo: entonces no se
    /// escribe nada en la carpeta del usuario.
    file: Option<PathBuf>,
    dirty: bool,
    saved_at: Instant,
}

impl Cache {
    pub fn load(source_id: &str, persist: bool) -> Self {
        Self::open(source_id, persist.then(|| path(source_id)).flatten())
    }

    fn open(source_id: &str, file: Option<PathBuf>) -> Self {
        let entries = file
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self {
            source_id: source_id.to_owned(),
            entries,
            file,
            dirty: false,
            saved_at: Instant::now(),
        }
    }

    pub fn insert(&mut self, id: String, people: People) {
        if self.entries.get(&id) != Some(&people) {
            self.entries.insert(id, people);
            self.dirty = true;
        }
    }

    /// Guarda si hay cambios y ha pasado un rato desde la última vez (o
    /// siempre, con `force`).
    pub fn save(&mut self, force: bool) {
        if !self.dirty || (!force && self.saved_at.elapsed() < SAVE_EVERY) {
            return;
        }
        let Some(p) = self.file.clone() else {
            return;
        };
        let Ok(json) = serde_json::to_string(&self.entries) else {
            return;
        };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // Primero a un archivo aparte y luego se cambia el nombre: si la app
        // se cierra a medias, el archivo anterior sigue entero.
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() && std::fs::rename(&tmp, &p).is_ok() {
            self.dirty = false;
            self.saved_at = Instant::now();
        }
    }
}

/// `%APPDATA%\iptv-rs\data\reparto\<lista>.json`
fn path(source_id: &str) -> Option<PathBuf> {
    let safe: String = source_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe.is_empty() {
        return None;
    }
    Some(
        crate::settings::data_dir()?
            .join("reparto")
            .join(format!("{safe}.json")),
    )
}

/// Pide la ficha de cada película (`(id, vod_id)`), varias a la vez. Las que
/// fallan no aparecen en el resultado y se volverán a pedir otro día.
pub fn fetch(
    user_agent: &str,
    creds: &Creds,
    jobs: Vec<(String, String)>,
) -> HashMap<String, People> {
    let queue = Mutex::new(jobs.into_iter());
    let found = Mutex::new(HashMap::new());
    std::thread::scope(|s| {
        for _ in 0..WORKERS {
            s.spawn(|| {
                let agent = crate::net::agent(user_agent);
                loop {
                    let next = queue.lock().unwrap_or_else(|e| e.into_inner()).next();
                    let Some((id, vod_id)) = next else {
                        break;
                    };
                    if let Ok(v) = xtream::vod_info(&agent, creds, &vod_id) {
                        let people = People {
                            cast: v.cast,
                            director: v.director,
                        };
                        found
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(id, people);
                    }
                }
            });
        }
    });
    found.into_inner().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_marks_changes_only() {
        let mut c = Cache::load("x", false);
        let p = People {
            cast: Some("Ana, Luis".into()),
            director: None,
        };
        c.insert("movie:1".into(), p.clone());
        assert!(c.dirty);
        c.dirty = false;
        c.insert("movie:1".into(), p);
        assert!(!c.dirty);
    }

    #[test]
    fn saves_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("ondalia-reparto-{}", std::process::id()));
        let file = dir.join("lista.json");
        let mut c = Cache::open("lista", Some(file.clone()));
        let p = People {
            cast: Some("Ana, Luis".into()),
            director: Some("Eva".into()),
        };
        c.insert("movie:1".into(), p.clone());
        c.insert("movie:2".into(), People::default());
        c.save(false); // demasiado pronto: espera a la siguiente
        assert!(!file.exists());
        c.save(true);
        assert!(!c.dirty);
        let back = Cache::open("lista", Some(file.clone()));
        assert_eq!(back.entries.get("movie:1"), Some(&p));
        assert_eq!(back.entries.get("movie:2"), Some(&People::default()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn file_name_is_safe() {
        let p = path("../src 1").unwrap();
        assert_eq!(p.file_name().unwrap(), "___src_1.json");
    }

    #[test]
    fn empty_entries_round_trip() {
        let mut m = HashMap::new();
        m.insert("movie:2".to_string(), People::default());
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(json, r#"{"movie:2":{}}"#);
        let back: HashMap<String, People> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, m);
    }
}
