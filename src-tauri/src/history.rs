//! Lo que se ha visto, por lista: por dónde va cada película y episodio
//! («Seguir viendo», episodios vistos) y los canales vistos hace poco.
//!
//! Se guarda en `%APPDATA%\iptv-rs\data\historial.json`, aparte de los
//! ajustes, porque cambia cada pocos segundos mientras se ve algo.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::m3u;
use crate::settings::data_dir;

/// Lo más que se recuerda por lista; lo más antiguo se olvida.
const MAX_PER_LIST: usize = 400;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Película, serie o canal.
    pub item: String,
    /// En las series, el episodio (índices de temporada y de episodio).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<usize>,
    /// «T1:E3», para enseñarlo sin pedir la serie al servidor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Posición y duración en milisegundos (0 en los canales).
    #[serde(default)]
    pub pos: i64,
    #[serde(default)]
    pub len: i64,
    /// Visto hasta el final.
    #[serde(default)]
    pub done: bool,
    /// En un episodio visto: la serie tiene más episodios después.
    #[serde(default)]
    pub more: bool,
    /// Última vez que se vio, en segundos Unix.
    pub at: i64,
}

impl Entry {
    /// Una entrada por película, por episodio y por canal.
    fn key(&self) -> (&str, Option<usize>, Option<usize>) {
        (&self.item, self.season, self.episode)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct History {
    /// Por lista (id de fuente): lo último visto, primero.
    lists: HashMap<String, Vec<Entry>>,
}

impl History {
    pub fn load(from_disk: bool) -> Self {
        if !from_disk {
            return Self::default();
        }
        let mut h: Self = data_dir()
            .and_then(|dir| std::fs::read_to_string(dir.join("historial.json")).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if h.upgrade_ids() {
            let _ = h.save();
        }
        h
    }

    /// Hasta la 0.6.1, lo visto en una lista M3U se apuntaba con su enlace,
    /// que puede llevar la contraseña. Devuelve si ha cambiado algo.
    fn upgrade_ids(&mut self) -> bool {
        let mut changed = false;
        for entry in self.lists.values_mut().flatten() {
            if let Some(id) = m3u::upgrade_id(&entry.item) {
                entry.item = id;
                changed = true;
            }
        }
        changed
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = data_dir().ok_or("no data dir")?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        let tmp = dir.join("historial.json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dir.join("historial.json")).map_err(|e| e.to_string())
    }

    pub fn entries(&self, source: &str) -> Vec<Entry> {
        self.lists.get(source).cloned().unwrap_or_default()
    }

    /// Apunta (o actualiza) lo que se está viendo; pasa a ser lo primero.
    pub fn put(&mut self, source: &str, entry: Entry) {
        let list = self.lists.entry(source.to_owned()).or_default();
        list.retain(|e| e.key() != entry.key());
        list.insert(0, entry);
        list.truncate(MAX_PER_LIST);
    }

    /// Olvida una película, una serie (todos sus episodios) o un canal.
    pub fn remove(&mut self, source: &str, item: &str) {
        if let Some(list) = self.lists.get_mut(source) {
            list.retain(|e| e.item != item);
        }
    }

    /// Al eliminar una lista se olvida lo que se vio en ella.
    pub fn forget_source(&mut self, source: &str) {
        self.lists.remove(source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(item: &str, ep: Option<usize>, at: i64) -> Entry {
        Entry {
            item: item.into(),
            season: ep.map(|_| 0),
            episode: ep,
            label: None,
            pos: 1000,
            len: 2000,
            done: false,
            more: false,
            at,
        }
    }

    #[test]
    fn keeps_one_entry_per_episode_newest_first() {
        let mut h = History::default();
        h.put("a", entry("peli", None, 1));
        h.put("a", entry("serie", Some(0), 2));
        h.put("a", entry("serie", Some(1), 3));
        h.put("a", entry("peli", None, 4));
        let list = h.entries("a");
        let order: Vec<_> = list
            .iter()
            .map(|e| (e.item.as_str(), e.episode, e.at))
            .collect();
        assert_eq!(
            order,
            [
                ("peli", None, 4),
                ("serie", Some(1), 3),
                ("serie", Some(0), 2)
            ]
        );
        assert!(h.entries("otra").is_empty());
    }

    #[test]
    fn removing_a_series_forgets_all_its_episodes() {
        let mut h = History::default();
        h.put("a", entry("serie", Some(0), 1));
        h.put("a", entry("serie", Some(1), 2));
        h.put("a", entry("peli", None, 3));
        h.remove("a", "serie");
        assert_eq!(h.entries("a").len(), 1);
        h.forget_source("a");
        assert!(h.entries("a").is_empty());
    }

    #[test]
    fn forgets_the_oldest_past_the_limit() {
        let mut h = History::default();
        for i in 0..(MAX_PER_LIST + 5) {
            h.put("a", entry(&format!("c{i}"), None, i as i64));
        }
        let list = h.entries("a");
        assert_eq!(list.len(), MAX_PER_LIST);
        assert_eq!(list[0].item, format!("c{}", MAX_PER_LIST + 4));
    }

    #[test]
    fn replaces_links_kept_by_older_versions() {
        let url = "http://h/usuario/secreto/12.ts";
        let mut h = History::default();
        h.put("a", entry(url, None, 1));
        h.put("b", entry("series:7", Some(1), 2));
        assert!(h.upgrade_ids());
        assert!(!serde_json::to_string(&h).unwrap().contains("secreto"));
        let list = h.entries("a");
        assert_eq!((&list[0].item, list[0].pos), (&m3u::item_id(url), 1000));
        assert_eq!(h.entries("b")[0].item, "series:7");
        assert!(!h.upgrade_ids());
    }

    #[test]
    fn reads_entries_written_without_optional_fields() {
        let e: Entry = serde_json::from_str(r#"{"item":"x","at":5}"#).unwrap();
        assert_eq!((e.pos, e.len, e.done, e.season), (0, 0, false, None));
    }
}
