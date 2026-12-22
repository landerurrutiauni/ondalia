//! Parser de listas M3U / M3U8 extendidas (formato IPTV).
//!
//! Soporta `#EXTINF` con atributos (`tvg-id`, `tvg-name`, `tvg-logo`, `group-title`),
//! `#EXTGRP`, `#EXTVLCOPT:http-user-agent/http-referrer` y cabeceras estilo Kodi
//! (`url|User-Agent=...&Referer=...`).

use sha2::{Digest, Sha256};

use crate::model::{Item, Kind, StreamHeaders};
use crate::util::percent_decode;

pub struct Playlist {
    pub items: Vec<Item>,
    /// URL de la guía EPG (`url-tvg` / `x-tvg-url`), si la lista la declara.
    /// Aún no se usa: queda preparada para cargar la guía XMLTV.
    #[allow(dead_code)]
    pub epg_url: Option<String>,
}

#[derive(Default)]
struct ExtInf {
    attrs: Vec<(String, String)>,
    title: String,
}

impl ExtInf {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .filter(|v| !v.is_empty())
    }
}

pub fn parse(text: &str) -> Playlist {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut items = Vec::new();
    let mut epg_url = None;

    let mut pending: Option<ExtInf> = None;
    let mut pending_group: Option<String> = None;
    let mut headers = StreamHeaders::default();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(rest) = line.strip_prefix("#EXTM3U") {
            let attrs = parse_attrs(rest);
            epg_url = attrs
                .into_iter()
                .find(|(k, v)| (k == "url-tvg" || k == "x-tvg-url") && !v.is_empty())
                .map(|(_, v)| v);
        } else if let Some(rest) = line.strip_prefix("#EXTINF:") {
            pending = Some(parse_extinf(rest));
        } else if let Some(rest) = line.strip_prefix("#EXTGRP:") {
            pending_group = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("#EXTVLCOPT:") {
            if let Some((k, v)) = rest.split_once('=') {
                let v = v.trim().to_owned();
                match k.trim().to_ascii_lowercase().as_str() {
                    "http-user-agent" => headers.user_agent = Some(v),
                    "http-referrer" | "http-referer" => headers.referrer = Some(v),
                    _ => {}
                }
            }
        } else if line.starts_with('#') {
            // Otras directivas: se ignoran.
        } else {
            let info = pending.take().unwrap_or_default();
            let (url, pipe_headers) = split_pipe_headers(line);
            if url.is_empty() {
                continue;
            }

            let name = if !info.title.is_empty() {
                info.title.clone()
            } else if let Some(n) = info.attr("tvg-name") {
                n.to_owned()
            } else {
                url.to_owned()
            };
            let group = info
                .attr("group-title")
                .map(str::to_owned)
                .or_else(|| pending_group.take())
                .unwrap_or_default();

            let mut item = Item::new(item_id(url), name, group, guess_kind(url));
            item.url = Some(url.to_owned());
            item.logo = info.attr("tvg-logo").map(str::to_owned);
            item.epg_id = info.attr("tvg-id").map(str::to_owned);
            item.headers = StreamHeaders {
                user_agent: pipe_headers.user_agent.or(headers.user_agent.take()),
                referrer: pipe_headers.referrer.or(headers.referrer.take()),
            };
            items.push(item);

            pending_group = None;
            headers = StreamHeaders::default();
        }
    }

    Playlist { items, epg_url }
}

/// Clave de un elemento para los favoritos y el historial. No es el enlace
/// porque se guarda en el disco, y el de muchos proveedores lleva dentro el
/// usuario y la contraseña (`http://servidor/usuario/contraseña/123`).
pub fn item_id(url: &str) -> String {
    let hash = Sha256::digest(url.as_bytes());
    let head = hash.first_chunk::<16>().expect("SHA-256 da 32 bytes");
    format!("m3u:{:032x}", u128::from_be_bytes(*head))
}

/// Hasta la 0.6.1 la clave sí era el enlace. Devuelve la de ahora, o `None` si
/// `id` ya es una clave de ahora o la de un elemento de Xtream.
pub fn upgrade_id(id: &str) -> Option<String> {
    let current = ["m3u:", "live:", "movie:", "series:"]
        .iter()
        .any(|prefix| id.starts_with(prefix));
    (!current).then(|| item_id(id))
}

/// Separa la duración/atributos del título: el título va tras la primera coma
/// que no esté dentro de comillas (los atributos pueden contener comas).
fn parse_extinf(s: &str) -> ExtInf {
    let mut in_quotes = false;
    let mut split = None;
    for (i, c) in s.char_indices() {
        match c {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                split = Some(i);
                break;
            }
            _ => {}
        }
    }
    let (head, title) = match split {
        Some(i) => (&s[..i], s[i + 1..].trim()),
        None => (s, ""),
    };
    // El primer token es la duración (normalmente -1).
    let attrs_part = head
        .trim_start()
        .split_once(char::is_whitespace)
        .map(|(_, rest)| rest)
        .unwrap_or("");
    ExtInf {
        attrs: parse_attrs(attrs_part),
        title: title.to_owned(),
    }
}

/// Lee pares `clave="valor"` (o `clave=valor`) separados por espacios.
fn parse_attrs(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = s.trim_start();
    while let Some(eq) = rest.find('=') {
        let key = rest[..eq]
            .trim()
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let after = &rest[eq + 1..];
        let (value, remaining) = if let Some(quoted) = after.strip_prefix('"') {
            match quoted.find('"') {
                Some(end) => (&quoted[..end], &quoted[end + 1..]),
                None => (quoted, ""),
            }
        } else {
            match after.find(char::is_whitespace) {
                Some(end) => (&after[..end], &after[end..]),
                None => (after, ""),
            }
        };
        if !key.is_empty() {
            out.push((key, value.trim().to_owned()));
        }
        rest = remaining.trim_start();
    }
    out
}

/// `http://x/y.ts|User-Agent=Foo&Referer=http%3A%2F%2Fz` (formato Kodi).
fn split_pipe_headers(line: &str) -> (&str, StreamHeaders) {
    let mut headers = StreamHeaders::default();
    let Some((url, opts)) = line.split_once('|') else {
        return (line.trim(), headers);
    };
    for pair in opts.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let v = percent_decode(v.trim());
            match k.trim().to_ascii_lowercase().as_str() {
                "user-agent" => headers.user_agent = Some(v),
                "referer" | "referrer" => headers.referrer = Some(v),
                _ => {}
            }
        }
    }
    (url.trim(), headers)
}

/// Las listas `get.php` de Xtream usan rutas `/movie/` y `/series/`;
/// además, un fichero .mkv/.mp4/.avi casi siempre es VOD.
fn guess_kind(url: &str) -> Kind {
    let lower = url.to_ascii_lowercase();
    let path = lower.split(['?', '#']).next().unwrap_or(&lower);
    if path.contains("/series/") {
        Kind::Series
    } else if path.contains("/movie/")
        || [".mkv", ".mp4", ".avi"]
            .iter()
            .any(|ext| path.ends_with(ext))
    {
        Kind::Movie
    } else {
        Kind::Live
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_do_not_reveal_the_link() {
        let url = "http://h:8080/usuario/secreto/12.ts";
        let list = parse(&format!("#EXTM3U\n#EXTINF:-1,Uno\n{url}\n"));
        let id = &list.items[0].id;
        assert_eq!(id.len(), "m3u:".len() + 32);
        assert!(!id.contains("secreto"));
        // Lo guardado por versiones anteriores pasa a la misma clave.
        assert_eq!(upgrade_id(url).as_ref(), Some(id));
        assert_eq!(upgrade_id(id), None);
        assert_eq!(upgrade_id("movie:12"), None);
        assert_ne!(item_id(url), item_id("http://h:8080/usuario/secreto/13.ts"));
    }

    const SAMPLE: &str = "\u{feff}#EXTM3U url-tvg=\"http://epg.example/guide.xml\"\r\n\
#EXTINF:-1 tvg-id=\"la1.es\" tvg-name=\"La 1\" tvg-logo=\"http://logo/la1.png\" group-title=\"España, TDT\",La 1 HD\r\n\
http://example.com/live/user/pass/1.ts\r\n\
\r\n\
#EXTINF:-1,Canal sin atributos\r\n\
#EXTGRP:Noticias\r\n\
#EXTVLCOPT:http-user-agent=VLC/3.0\r\n\
http://example.com/stream2.m3u8\r\n\
#EXTINF:-1 group-title=\"VOD\",Una película\r\n\
http://example.com/movie/user/pass/99.mkv\r\n\
#EXTINF:-1 group-title=\"Series\",Serie S01E01\r\n\
http://example.com/series/user/pass/123.mp4|User-Agent=Kodi%2F20&Referer=http%3A%2F%2Fref.example\r\n\
http://bare-url.example/x.ts\r\n";

    #[test]
    fn parses_header_and_items() {
        let p = parse(SAMPLE);
        assert_eq!(p.epg_url.as_deref(), Some("http://epg.example/guide.xml"));
        assert_eq!(p.items.len(), 5);
    }

    #[test]
    fn parses_attributes_with_commas_in_quotes() {
        let p = parse(SAMPLE);
        let la1 = &p.items[0];
        assert_eq!(la1.name, "La 1 HD");
        assert_eq!(la1.group, "España, TDT");
        assert_eq!(la1.logo.as_deref(), Some("http://logo/la1.png"));
        assert_eq!(la1.epg_id.as_deref(), Some("la1.es"));
        assert_eq!(la1.kind, Kind::Live);
    }

    #[test]
    fn uses_extgrp_and_vlcopt() {
        let p = parse(SAMPLE);
        let it = &p.items[1];
        assert_eq!(it.name, "Canal sin atributos");
        assert_eq!(it.group, "Noticias");
        assert_eq!(it.headers.user_agent.as_deref(), Some("VLC/3.0"));
    }

    #[test]
    fn guesses_vod_and_series_and_pipe_headers() {
        let p = parse(SAMPLE);
        assert_eq!(p.items[2].kind, Kind::Movie);
        let ep = &p.items[3];
        assert_eq!(ep.kind, Kind::Series);
        assert_eq!(
            ep.url.as_deref(),
            Some("http://example.com/series/user/pass/123.mp4")
        );
        assert_eq!(ep.headers.user_agent.as_deref(), Some("Kodi/20"));
        assert_eq!(ep.headers.referrer.as_deref(), Some("http://ref.example"));
    }

    #[test]
    fn bare_url_gets_url_as_name() {
        let p = parse(SAMPLE);
        let last = &p.items[4];
        assert_eq!(last.name, "http://bare-url.example/x.ts");
        assert_eq!(last.group, crate::model::UNCATEGORIZED);
        assert!(last.headers.user_agent.is_none());
    }
}
