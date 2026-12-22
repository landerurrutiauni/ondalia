//! Carga de fuentes y lo que se envía a la interfaz.

use serde::Serialize;

use crate::model::{Item, Library};
use crate::settings::{Source, SourceKind};
use crate::util::decode_text;
use crate::xtream::{self, Account, Creds};
use crate::{m3u, net, tr};

pub struct Loaded {
    pub library: Library,
    pub account: Option<Account>,
    pub warnings: Vec<String>,
}

/// Datos para entrar en una cuenta Xtream, si la lista lo es y se pueden leer.
pub fn creds(src: &Source) -> Option<Creds> {
    match &src.kind {
        SourceKind::Xtream {
            server,
            username,
            password,
            output,
        } => Some(Creds::new(server, username, password.expose()?, output)),
        SourceKind::M3u { .. } => None,
    }
}

pub fn load_source(src: &Source, user_agent: &str) -> Result<Loaded, String> {
    let agent = net::agent(user_agent);
    let secret = src.kind.secret().expose().ok_or_else(unreadable_secret)?;
    match &src.kind {
        SourceKind::M3u { .. } => {
            let loc = secret.trim();
            let text = if loc.starts_with("http://") || loc.starts_with("https://") {
                net::get_text(&agent, loc)?
            } else {
                let bytes = std::fs::read(loc).map_err(|e| {
                    tr!(
                        "No se pudo abrir «{loc}»: {e}",
                        "Couldn't open “{loc}”: {e}"
                    )
                })?;
                decode_text(&bytes)
            };
            // Una M3U nunca empieza por «<» (página web) ni por «{»/«[» (JSON).
            if text.trim_start().starts_with(['<', '{', '[']) {
                return Err(not_a_playlist(&text));
            }
            let playlist = m3u::parse(&text);
            if playlist.items.is_empty() {
                return Err(not_a_playlist(&text));
            }
            Ok(Loaded {
                library: Library::build(playlist.items, Default::default()),
                account: None,
                warnings: Vec::new(),
            })
        }
        SourceKind::Xtream { .. } => {
            let creds = creds(src).ok_or_else(unreadable_secret)?;
            let x = xtream::load(&agent, &creds)?;
            Ok(Loaded {
                library: Library::build(x.items, x.category_order),
                account: Some(x.account),
                warnings: x.warnings,
            })
        }
    }
}

fn unreadable_secret() -> String {
    tr!(
        "Windows no puede leer la contraseña o el enlace que se guardó para esta lista. Pasa si \
         los datos vienen de otro ordenador o de otro usuario. Revisa la lista y escríbelo otra vez.",
        "Windows can't read the password or link saved for this list. This happens when the data \
         comes from another computer or user. Check the list and enter it again."
    )
}

/// Explica por qué un enlace no devolvió canales, según lo que devolvió.
pub fn not_a_playlist(text: &str) -> String {
    let start = text.trim_start();
    let lower: String = start.chars().take(200).collect::<String>().to_lowercase();
    if start.is_empty() {
        tr!(
            "El enlace no devolvió nada. Comprueba que la suscripción siga activa.",
            "The link returned nothing. Check that the subscription is still active."
        )
    } else if lower.starts_with('<') || lower.contains("<html") {
        tr!(
            "El enlace abre una página web, no una lista M3U. Revisa el enlace.",
            "The link opens a web page, not an M3U playlist. Check the link."
        )
    } else if lower.starts_with('{') || lower.starts_with('[') {
        tr!(
            "El enlace devuelve datos de un servidor, no una lista M3U. Si tienes usuario y \
             contraseña, añádela como cuenta Xtream Codes.",
            "The link returns server data, not an M3U playlist. If you have a username and \
             password, add it as an Xtream Codes account."
        )
    } else {
        tr!(
            "La lista no contiene canales. ¿Es un fichero M3U válido?",
            "The playlist has no channels. Is it a valid M3U file?"
        )
    }
}

/// Ejecuta trabajo de fondo sin dejar la interfaz esperando para siempre:
/// si algo entra en pánico, se convierte en un error visible.
pub fn guarded<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| {
        Err(match crate::error_log() {
            Some(path) => {
                let path = path.display();
                tr!(
                    "Error inesperado. Los detalles están en {path}.",
                    "Unexpected error. The details are in {path}."
                )
            }
            None => tr!("Error inesperado.", "Unexpected error."),
        })
    })
}

// ---------------------------------------------------------------------------
// Datos para la interfaz
// ---------------------------------------------------------------------------

/// Un elemento de la biblioteca, sin la URL (lleva el usuario y la
/// contraseña, y la interfaz no la necesita: reproduce por id).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDto<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub group: &'a str,
    pub kind: &'static str,
    pub num: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plot: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub director: Option<&'a str>,
    /// Tiene guía de programación (canal de una cuenta Xtream).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub epg: bool,
    /// Serie con temporadas que hay que pedir al servidor.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub episodes: bool,
}

impl<'a> From<&'a Item> for ItemDto<'a> {
    fn from(it: &'a Item) -> Self {
        Self {
            id: &it.id,
            name: &it.name,
            group: &it.group,
            kind: it.kind.key(),
            num: it.num,
            logo: it.logo.as_deref(),
            plot: it.plot.as_deref(),
            rating: it.rating.as_deref(),
            year: it.year.as_deref(),
            genre: it.genre.as_deref(),
            backdrop: it.backdrop.as_deref(),
            added: it.added,
            cast: it.cast.as_deref(),
            director: it.director.as_deref(),
            epg: it.kind == crate::model::Kind::Live && it.xtream_id.is_some(),
            episodes: it.kind == crate::model::Kind::Series && it.url.is_none(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    pub status: String,
    pub expires: Option<String>,
    pub active_cons: String,
    pub max_connections: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDto<'a> {
    pub source_id: String,
    pub items: Vec<ItemDto<'a>>,
    /// Por tipo (directo, películas, series): categorías con su número.
    pub groups: &'a [Vec<(String, usize)>; 3],
    pub account: Option<AccountDto>,
    pub warnings: Vec<String>,
    /// Favoritos de esta fuente.
    pub favorites: Vec<String>,
    /// Categorías ocultas (`tipo:categoría`).
    pub hidden: Vec<String>,
    /// Lo visto en esta lista, lo último primero.
    pub history: Vec<crate::history::Entry>,
}
