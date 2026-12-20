//! Cliente de la API Xtream Codes (`player_api.php`).
//!
//! Los paneles Xtream no son consistentes con los tipos (ids como número o como
//! texto, episodios como objeto o como array), así que se trabaja sobre
//! `serde_json::Value` con funciones de extracción tolerantes.

use std::collections::{BTreeMap, HashMap};

use base64::Engine as _;
use serde_json::Value;
use ureq::Agent;

use crate::model::{Item, Kind, UNCATEGORIZED};
use crate::util::{percent_encode_segment, unix_to_date};
use crate::{net, tr};

#[derive(Clone, Debug)]
pub struct Creds {
    pub base: String,
    pub user: String,
    pub pass: String,
    /// Formato de los directos: `ts` o `m3u8`.
    pub output: String,
}

#[derive(Clone, Debug, Default)]
pub struct Account {
    pub status: String,
    pub expires: Option<String>,
    pub active_cons: String,
    pub max_connections: String,
}

#[derive(Clone, Debug)]
pub struct Episode {
    /// Título que da el servidor, si lo da.
    pub title: Option<String>,
    /// Número dentro de la temporada, tal como viene.
    pub num: String,
    pub url: String,
    pub plot: Option<String>,
    pub image: Option<String>,
    pub duration: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Season {
    /// Número de temporada; vacío si el servidor no las separa.
    pub number: String,
    pub episodes: Vec<Episode>,
}

/// Ficha completa de una película (`get_vod_info`).
#[derive(Clone, Debug, Default)]
pub struct VodInfo {
    pub plot: Option<String>,
    pub cast: Option<String>,
    pub director: Option<String>,
    pub genre: Option<String>,
    pub year: Option<String>,
    pub rating: Option<String>,
    pub duration: Option<String>,
    pub backdrop: Option<String>,
}

#[derive(Clone, Debug)]
pub struct EpgEntry {
    pub start: String,
    pub end: String,
    pub start_ts: Option<i64>,
    pub end_ts: Option<i64>,
    pub title: String,
    pub description: String,
}

pub struct Loaded {
    pub items: Vec<Item>,
    pub category_order: [Vec<String>; 3],
    pub account: Account,
    pub warnings: Vec<String>,
}

impl Creds {
    pub fn new(server: &str, user: &str, pass: &str, output: &str) -> Self {
        Self {
            base: normalize_server(server),
            user: user.trim().to_owned(),
            pass: pass.trim().to_owned(),
            output: if output == "m3u8" { "m3u8" } else { "ts" }.to_owned(),
        }
    }

    fn api(
        &self,
        agent: &Agent,
        action: Option<&str>,
        extra: &[(&str, &str)],
    ) -> Result<Value, String> {
        let url = format!("{}/player_api.php", self.base);
        let mut query: Vec<(&str, &str)> = vec![("username", &self.user), ("password", &self.pass)];
        if let Some(a) = action {
            query.push(("action", a));
        }
        query.extend_from_slice(extra);
        let body = net::get_text_query(agent, &url, &query)?;
        parse_json(&body).ok_or_else(|| match action {
            None => tr!(
                "La dirección no parece un servidor Xtream Codes: no responde con los datos de \
                 la cuenta. Revisa el servidor y el puerto.",
                "The address doesn't look like an Xtream Codes server: it doesn't respond with \
                 the account details. Check the server and port."
            ),
            Some(a) => tr!(
                "El servidor devolvió una respuesta que no se entiende ({a}).",
                "The server returned a response that can't be understood ({a})."
            ),
        })
    }

    fn stream_url(&self, kind: &str, id: &str, ext: &str) -> String {
        format!(
            "{}/{kind}/{}/{}/{id}.{ext}",
            self.base,
            percent_encode_segment(&self.user),
            percent_encode_segment(&self.pass)
        )
    }
}

/// Acepta `servidor:puerto`, con o sin `http://`, con barra final o con
/// `/player_api.php` / `/get.php` pegados.
pub fn normalize_server(server: &str) -> String {
    let mut s = server.trim();
    if let Some((before, _)) = s.split_once('?') {
        s = before;
    }
    let mut s = s.trim_end_matches('/');
    for suffix in ["/player_api.php", "/get.php"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped;
        }
    }
    let s = s.trim_end_matches('/');
    if s.contains("://") {
        s.to_owned()
    } else {
        format!("http://{s}")
    }
}

/// Si el usuario pega un enlace `get.php?username=...&password=...`,
/// devuelve `(servidor, usuario, contraseña)`.
pub fn parse_get_php_link(link: &str) -> Option<(String, String, String)> {
    let (_, query) = link.trim().split_once('?')?;
    let mut user = None;
    let mut pass = None;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "username" => user = Some(crate::util::percent_decode(v)),
                "password" => pass = Some(crate::util::percent_decode(v)),
                _ => {}
            }
        }
    }
    Some((normalize_server(link), user?, pass?))
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.trim().to_owned(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// Algunos paneles responden vacío cuando no hay nada que listar, o anteponen
/// avisos de PHP al JSON. Una respuesta vacía cuenta como `null`.
fn parse_json(body: &str) -> Option<Value> {
    let body = body.trim();
    if body.is_empty() {
        return Some(Value::Null);
    }
    serde_json::from_str(body).ok().or_else(|| {
        let start = body.find(['{', '['])?;
        serde_json::from_str(&body[start..]).ok()
    })
}

/// Elementos de una lista, venga como array o como objeto `{"0": {..}, ..}`
/// (los dos formatos aparecen según el panel).
fn entries(v: &Value) -> Vec<&Value> {
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Object(m) => {
            // serde_json ordena las claves como texto ("0", "1", "10", "2"…);
            // se recupera el orden del panel ordenando por número.
            let mut pairs: Vec<_> = m.iter().filter(|(_, e)| e.is_object()).collect();
            pairs.sort_by_key(|(k, _)| k.parse::<u64>().ok());
            pairs.into_iter().map(|(_, e)| e).collect()
        }
        _ => Vec::new(),
    }
}

fn non_empty(v: &Value) -> Option<String> {
    Some(text(v)).filter(|s| !s.is_empty())
}

fn categories(v: &Value) -> (HashMap<String, String>, Vec<String>) {
    let mut map = HashMap::new();
    let mut order = Vec::new();
    for c in entries(v) {
        let id = text(&c["category_id"]);
        let name = text(&c["category_name"]);
        if !name.is_empty() {
            order.push(name.clone());
            map.insert(id, name);
        }
    }
    (map, order)
}

/// Inicia sesión y descarga categorías y contenidos de los tres tipos.
pub fn load(agent: &Agent, creds: &Creds) -> Result<Loaded, String> {
    let login = creds.api(agent, None, &[])?;
    let info = &login["user_info"];
    if info.is_null() || text(&info["auth"]) == "0" {
        return Err(tr!(
            "Usuario o contraseña incorrectos, o la suscripción no está activa.",
            "Wrong username or password, or the subscription isn't active."
        ));
    }
    let account = Account {
        status: non_empty(&info["status"]).unwrap_or_else(|| "?".into()),
        expires: info["exp_date"]
            .as_i64()
            .or_else(|| text(&info["exp_date"]).parse().ok())
            .map(unix_to_date),
        active_cons: non_empty(&info["active_cons"]).unwrap_or_else(|| "0".into()),
        max_connections: non_empty(&info["max_connections"]).unwrap_or_else(|| "?".into()),
    };

    let mut items = Vec::new();
    let mut category_order: [Vec<String>; 3] = Default::default();
    let mut warnings = Vec::new();

    let sections = [
        (Kind::Live, "get_live_categories", "get_live_streams"),
        (Kind::Movie, "get_vod_categories", "get_vod_streams"),
        (Kind::Series, "get_series_categories", "get_series"),
    ];

    for (kind, cat_action, list_action) in sections {
        let (cat_map, order) = match creds.api(agent, Some(cat_action), &[]) {
            Ok(v) => categories(&v),
            Err(e) => {
                warnings.push(e);
                Default::default()
            }
        };
        category_order[kind.idx()] = order;

        let list = match creds.api(agent, Some(list_action), &[]) {
            Ok(v) => v,
            Err(e) if kind == Kind::Live => return Err(e),
            Err(e) => {
                let section = match kind {
                    Kind::Live => tr!("TV en directo", "Live TV"),
                    Kind::Movie => tr!("Películas", "Movies"),
                    Kind::Series => tr!("Series", "Series"),
                };
                warnings.push(format!("{section}: {e}"));
                continue;
            }
        };

        for entry in entries(&list) {
            let group = cat_map
                .get(&text(&entry["category_id"]))
                .cloned()
                .unwrap_or_else(|| UNCATEGORIZED.to_owned());
            let name = text(&entry["name"]);

            let item = match kind {
                Kind::Live => {
                    let Some(id) = non_empty(&entry["stream_id"]) else {
                        continue;
                    };
                    let mut it = Item::new(format!("live:{id}"), name, group, kind);
                    it.url = Some(creds.stream_url("live", &id, &creds.output));
                    it.logo = non_empty(&entry["stream_icon"]);
                    it.epg_id = non_empty(&entry["epg_channel_id"]);
                    it.xtream_id = Some(id);
                    it
                }
                Kind::Movie => {
                    let Some(id) = non_empty(&entry["stream_id"]) else {
                        continue;
                    };
                    let ext =
                        non_empty(&entry["container_extension"]).unwrap_or_else(|| "mp4".into());
                    let mut it = Item::new(format!("movie:{id}"), name, group, kind);
                    it.url = Some(creds.stream_url("movie", &id, &ext));
                    it.logo = non_empty(&entry["stream_icon"]);
                    it.rating = rating(&entry["rating"]);
                    it.year = non_empty(&entry["year"]).or_else(|| year(&entry["releaseDate"]));
                    // Los paneles más nuevos también mandan género y sinopsis.
                    it.genre = non_empty(&entry["genre"]);
                    it.plot = non_empty(&entry["plot"]);
                    it.added = timestamp(&entry["added"]);
                    it.cast = non_empty(&entry["cast"]).or_else(|| non_empty(&entry["actors"]));
                    it.director = non_empty(&entry["director"]);
                    it.xtream_id = Some(id);
                    it
                }
                Kind::Series => {
                    let Some(id) = non_empty(&entry["series_id"]) else {
                        continue;
                    };
                    let mut it = Item::new(format!("series:{id}"), name, group, kind);
                    it.logo = non_empty(&entry["cover"]);
                    it.plot = non_empty(&entry["plot"]);
                    it.rating = rating(&entry["rating"]);
                    it.genre = non_empty(&entry["genre"]);
                    it.year = year(&entry["releaseDate"]).or_else(|| year(&entry["release_date"]));
                    it.backdrop = first_image(&entry["backdrop_path"]);
                    it.added = timestamp(&entry["last_modified"]);
                    it.cast = non_empty(&entry["cast"]);
                    it.director = non_empty(&entry["director"]);
                    it.xtream_id = Some(id);
                    it
                }
            };
            items.push(item);
        }
    }

    Ok(Loaded {
        items,
        category_order,
        account,
        warnings,
    })
}

/// Temporadas y episodios de una serie.
pub fn series_info(agent: &Agent, creds: &Creds, series_id: &str) -> Result<Vec<Season>, String> {
    let v = creds.api(agent, Some("get_series_info"), &[("series_id", series_id)])?;

    // Clave numérica para ordenar "1", "2", "10" correctamente.
    let mut by_season: BTreeMap<(u32, String), Vec<Value>> = BTreeMap::new();
    let mut push = |season: String, ep: &Value| {
        let n = season.parse().unwrap_or(u32::MAX);
        by_season.entry((n, season)).or_default().push(ep.clone());
    };

    match &v["episodes"] {
        Value::Object(map) => {
            for (season, eps) in map {
                for ep in entries(eps) {
                    push(season.clone(), ep);
                }
            }
        }
        Value::Array(arr) => {
            for x in arr {
                match x {
                    Value::Array(inner) => {
                        for ep in inner {
                            push(text(&ep["season"]), ep);
                        }
                    }
                    ep => push(text(&ep["season"]), ep),
                }
            }
        }
        _ => {}
    }

    let seasons: Vec<Season> = by_season
        .into_iter()
        .map(|((_, season), eps)| {
            let mut episodes: Vec<(u32, Episode)> = eps
                .iter()
                .filter_map(|ep| {
                    let id = non_empty(&ep["id"])?;
                    let ext = non_empty(&ep["container_extension"]).unwrap_or_else(|| "mp4".into());
                    let num = text(&ep["episode_num"]);
                    let info = &ep["info"];
                    Some((
                        num.parse().unwrap_or(u32::MAX),
                        Episode {
                            title: non_empty(&ep["title"]),
                            url: creds.stream_url("series", &id, &ext),
                            num,
                            plot: non_empty(&info["plot"]),
                            image: non_empty(&info["movie_image"]),
                            duration: non_empty(&info["duration"]),
                        },
                    ))
                })
                .collect();
            episodes.sort_by_key(|(n, _)| *n);
            Season {
                number: season,
                episodes: episodes.into_iter().map(|(_, e)| e).collect(),
            }
        })
        .filter(|s| !s.episodes.is_empty())
        .collect();

    if seasons.is_empty() {
        Err(tr!(
            "El servidor no devolvió episodios para esta serie.",
            "The server didn't return any episodes for this series."
        ))
    } else {
        Ok(seasons)
    }
}

/// Ficha completa de una película.
pub fn vod_info(agent: &Agent, creds: &Creds, vod_id: &str) -> Result<VodInfo, String> {
    let v = creds.api(agent, Some("get_vod_info"), &[("vod_id", vod_id)])?;
    let info = &v["info"];
    Ok(VodInfo {
        plot: non_empty(&info["plot"]).or_else(|| non_empty(&info["description"])),
        cast: non_empty(&info["cast"]).or_else(|| non_empty(&info["actors"])),
        director: non_empty(&info["director"]),
        genre: non_empty(&info["genre"]),
        year: year(&info["releasedate"]).or_else(|| year(&info["release_date"])),
        rating: rating(&info["rating"]),
        duration: non_empty(&info["duration"]),
        backdrop: first_image(&info["backdrop_path"]),
    })
}

/// Valoración sobre 10, si la hay y no es cero.
fn rating(v: &Value) -> Option<String> {
    let r = non_empty(v)?;
    let n: f32 = r.replace(',', ".").parse().ok()?;
    (n > 0.0).then(|| {
        if n.fract() == 0.0 {
            format!("{n:.0}")
        } else {
            format!("{n:.1}")
        }
    })
}

/// Fecha en segundos Unix ("1700000000" o número); `None` si falta o es 0.
fn timestamp(v: &Value) -> Option<i64> {
    text(v).parse::<i64>().ok().filter(|t| *t > 0)
}

/// Año de una fecha tipo "2019-05-01" (o "2019").
fn year(v: &Value) -> Option<String> {
    let s = non_empty(v)?;
    let y: String = s.chars().take(4).collect();
    (y.len() == 4 && y.chars().all(|c| c.is_ascii_digit())).then_some(y)
}

/// Primera imagen de un campo que puede venir como texto o como lista.
fn first_image(v: &Value) -> Option<String> {
    match v {
        Value::Array(a) => a.iter().find_map(non_empty),
        other => non_empty(other),
    }
    .filter(|u| u.starts_with("http"))
}

/// Guía corta (ahora y siguientes) de un canal en directo.
/// Programas de un canal, empezando por el que se emite ahora (`limit`, como
/// mucho).
pub fn short_epg(
    agent: &Agent,
    creds: &Creds,
    stream_id: &str,
    limit: usize,
) -> Result<Vec<EpgEntry>, String> {
    let limit = limit.to_string();
    let v = creds.api(
        agent,
        Some("get_short_epg"),
        &[("stream_id", stream_id), ("limit", &limit)],
    )?;
    let listings = entries(&v["epg_listings"])
        .into_iter()
        .map(|l| EpgEntry {
            start: hour(&text(&l["start"])),
            end: hour(&non_empty(&l["end"]).unwrap_or_else(|| text(&l["stop"]))),
            start_ts: text(&l["start_timestamp"]).parse().ok(),
            end_ts: text(&l["stop_timestamp"]).parse().ok(),
            title: decode_b64(&text(&l["title"])),
            description: decode_b64(&text(&l["description"])),
        })
        .collect();
    Ok(listings)
}

/// "2024-05-01 21:30:00" -> "21:30"
fn hour(datetime: &str) -> String {
    datetime
        .split_whitespace()
        .nth(1)
        .map(|t| t.chars().take(5).collect())
        .unwrap_or_else(|| datetime.to_owned())
}

/// Xtream envía título y descripción del EPG en base64.
fn decode_b64(s: &str) -> String {
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_else(|| s.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tolerates_panel_quirks() {
        // Vacío = nada que listar.
        assert_eq!(parse_json("  "), Some(Value::Null));
        // Avisos de PHP delante del JSON.
        let v = parse_json("<b>Notice</b>: x\n[{\"category_id\":\"1\"}]").unwrap();
        assert_eq!(entries(&v).len(), 1);
        // Listas como objeto indexado.
        let v = parse_json(r#"{"0":{"name":"A"},"10":{"name":"C"},"2":{"name":"B"}}"#).unwrap();
        let names: Vec<_> = entries(&v).iter().map(|e| text(&e["name"])).collect();
        assert_eq!(names, ["A", "B", "C"]);
        // Una página web no es JSON.
        assert_eq!(parse_json("<html><body>Hola</body></html>"), None);
    }

    #[test]
    fn normalizes_server() {
        assert_eq!(normalize_server("host.tv:8080"), "http://host.tv:8080");
        assert_eq!(normalize_server("https://host.tv/"), "https://host.tv");
        assert_eq!(
            normalize_server("http://host.tv:80/player_api.php?username=a"),
            "http://host.tv:80"
        );
    }

    #[test]
    fn parses_get_php_link() {
        let (s, u, p) = parse_get_php_link(
            "http://host.tv:8080/get.php?username=juan&password=p%40ss&type=m3u_plus",
        )
        .unwrap();
        assert_eq!(s, "http://host.tv:8080");
        assert_eq!(u, "juan");
        assert_eq!(p, "p@ss");
    }

    #[test]
    fn builds_stream_urls() {
        let c = Creds::new("host.tv:8080", "juan", "p@ss", "m3u8");
        assert_eq!(
            c.stream_url("live", "42", &c.output),
            "http://host.tv:8080/live/juan/p%40ss/42.m3u8"
        );
    }

    #[test]
    fn reads_card_fields() {
        assert_eq!(
            rating(&Value::String("7.25".into())).as_deref(),
            Some("7.2")
        );
        assert_eq!(rating(&Value::String("0".into())), None);
        assert_eq!(
            year(&Value::String("2019-05-01".into())).as_deref(),
            Some("2019")
        );
        assert_eq!(
            first_image(&serde_json::json!(["", "http://x/b.jpg"])).as_deref(),
            Some("http://x/b.jpg")
        );
        assert_eq!(
            timestamp(&serde_json::json!("1700000000")),
            Some(1_700_000_000)
        );
        assert_eq!(
            timestamp(&serde_json::json!(1700000000)),
            Some(1_700_000_000)
        );
        assert_eq!(timestamp(&serde_json::json!("0")), None);
        assert_eq!(timestamp(&Value::Null), None);
    }

    #[test]
    fn decodes_epg_fields() {
        assert_eq!(decode_b64("Tm90aWNpYXM="), "Noticias");
        assert_eq!(hour("2024-05-01 21:30:00"), "21:30");
    }
}
