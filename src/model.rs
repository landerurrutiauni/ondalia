//! Modelo de datos común a M3U y Xtream Codes.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// Tipo de contenido: directo, película o serie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Live,
    Movie,
    Series,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Live, Kind::Movie, Kind::Series];

    pub fn idx(self) -> usize {
        match self {
            Kind::Live => 0,
            Kind::Movie => 1,
            Kind::Series => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Live => "TV en directo",
            Kind::Movie => "Películas",
            Kind::Series => "Series",
        }
    }

    /// "1 canal", "3 películas"...
    pub fn count(self, n: usize) -> String {
        let noun = match (self, n == 1) {
            (Kind::Live, true) => "canal",
            (Kind::Live, false) => "canales",
            (Kind::Movie, true) => "película",
            (Kind::Movie, false) => "películas",
            (Kind::Series, _) => {
                if n == 1 {
                    "serie"
                } else {
                    "series"
                }
            }
        };
        format!("{} {noun}", crate::util::thousands(n))
    }
}

/// Cabeceras HTTP que algunos canales exigen (vía `#EXTVLCOPT` o `url|User-Agent=...`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamHeaders {
    pub user_agent: Option<String>,
    pub referrer: Option<String>,
}

/// Un canal, película o serie.
#[derive(Clone, Debug, Default)]
pub struct Item {
    /// Clave estable (se usa para favoritos).
    pub id: String,
    pub name: String,
    /// Nombre en minúsculas, precalculado para la búsqueda.
    pub name_lc: String,
    pub group: String,
    pub logo: Option<String>,
    pub kind: Kind,
    /// URL reproducible. `None` en series de Xtream (hay que pedir los episodios).
    pub url: Option<String>,
    /// `stream_id` / `series_id` de Xtream.
    pub xtream_id: Option<String>,
    pub epg_id: Option<String>,
    pub headers: StreamHeaders,
    /// Texto extra: sinopsis, valoración...
    pub info: Option<String>,
    /// Número de canal dentro de su tipo (1, 2, 3...), en el orden de la fuente.
    pub num: u32,
}

impl Item {
    pub fn new(id: String, name: String, group: String, kind: Kind) -> Self {
        let name = if name.trim().is_empty() {
            "(sin nombre)".to_owned()
        } else {
            name.trim().to_owned()
        };
        let group = if group.trim().is_empty() {
            UNCATEGORIZED.to_owned()
        } else {
            group.trim().to_owned()
        };
        Self {
            id,
            name_lc: crate::util::fold(&name),
            name,
            group,
            kind,
            ..Default::default()
        }
    }
}

pub const UNCATEGORIZED: &str = "Sin categoría";

/// Todo lo cargado de una fuente, con las categorías de cada tipo ya contadas.
#[derive(Default)]
pub struct Library {
    pub items: Vec<Item>,
    /// Por tipo (`Kind::idx`): categorías en orden, con su número de elementos.
    pub groups: [Vec<(String, usize)>; 3],
    pub counts: [usize; 3],
}

impl Library {
    /// `preferred` da el orden de categorías que indica el servidor (Xtream);
    /// las demás se añaden en orden de aparición.
    pub fn build(mut items: Vec<Item>, preferred: [Vec<String>; 3]) -> Self {
        let mut next = [0u32; 3];
        for it in &mut items {
            next[it.kind.idx()] += 1;
            it.num = next[it.kind.idx()];
        }

        let mut groups: [Vec<(String, usize)>; 3] = Default::default();
        let mut counts = [0usize; 3];

        for kind in Kind::ALL {
            let k = kind.idx();
            let mut per_group: HashMap<&str, usize> = HashMap::new();
            let mut order: Vec<&str> = Vec::new();
            for it in items.iter().filter(|i| i.kind == kind) {
                counts[k] += 1;
                let entry = per_group.entry(it.group.as_str()).or_insert_with(|| {
                    order.push(it.group.as_str());
                    0
                });
                *entry += 1;
            }

            let mut seen: HashSet<&str> = HashSet::new();
            let mut out = Vec::new();
            for g in &preferred[k] {
                if let Some(c) = per_group.get(g.as_str())
                    && seen.insert(g.as_str())
                {
                    out.push((g.clone(), *c));
                }
            }
            for g in order {
                if seen.insert(g) {
                    out.push((g.to_owned(), per_group[g]));
                }
            }
            groups[k] = out;
        }

        Self {
            items,
            groups,
            counts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_counts_and_orders_groups() {
        let items = vec![
            Item::new("1".into(), "A".into(), "Deportes".into(), Kind::Live),
            Item::new("2".into(), "B".into(), "Noticias".into(), Kind::Live),
            Item::new("3".into(), "C".into(), "Deportes".into(), Kind::Live),
            Item::new("4".into(), "D".into(), "".into(), Kind::Movie),
        ];
        let lib = Library::build(items, [vec!["Noticias".into()], vec![], vec![]]);
        assert_eq!(lib.counts, [3, 1, 0]);
        assert_eq!(
            lib.groups[0],
            vec![("Noticias".to_owned(), 1), ("Deportes".to_owned(), 2)]
        );
        assert_eq!(lib.groups[1], vec![(UNCATEGORIZED.to_owned(), 1)]);
        let nums: Vec<u32> = lib.items.iter().map(|i| i.num).collect();
        assert_eq!(nums, [1, 2, 3, 1]);
    }

    #[test]
    fn counts_read_naturally() {
        assert_eq!(Kind::Live.count(1), "1 canal");
        assert_eq!(Kind::Live.count(1200), "1.200 canales");
        assert_eq!(Kind::Movie.count(0), "0 películas");
        assert_eq!(Kind::Series.count(1), "1 serie");
    }
}
