//! Cliente HTTP bloqueante (se usa siempre desde hilos de fondo).

use std::io;
use std::time::Duration;

use ureq::{Agent, Body, http::Response};

use crate::util::decode_text;

/// Límite de tamaño de respuesta: las listas grandes pasan de 100 MB.
const MAX_BODY: u64 = 1024 * 1024 * 1024;

/// User-Agent por defecto. Muchos proveedores rechazan programas que no
/// conocen; los canales se abren en VLC, así que su identificación es la que
/// el proveedor ya acepta.
pub const DEFAULT_USER_AGENT: &str = "VLC/3.0.21 LibVLC/3.0.21";

pub fn agent(user_agent: &str) -> Agent {
    let ua = match user_agent.trim() {
        "" => DEFAULT_USER_AGENT,
        ua => ua,
    };
    Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_secs(300)))
        .user_agent(ua)
        .build()
        .into()
}

pub fn get_text(agent: &Agent, url: &str) -> Result<String, String> {
    let resp = agent.get(url).call().map_err(|e| describe(&e, url))?;
    read_text(resp, url)
}

/// GET con parámetros de consulta (codificados por ureq).
pub fn get_text_query(agent: &Agent, url: &str, query: &[(&str, &str)]) -> Result<String, String> {
    let mut req = agent.get(url);
    for (k, v) in query {
        req = req.query(*k, *v);
    }
    let resp = req.call().map_err(|e| describe(&e, url))?;
    read_text(resp, url)
}

/// Lee el cuerpo como bytes y lo decodifica sin exigir UTF-8 estricto.
fn read_text(mut resp: Response<Body>, url: &str) -> Result<String, String> {
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_vec()
        .map_err(|e| describe(&e, url))?;
    Ok(decode_text(&bytes))
}

/// Comprueba un stream que no se pudo reproducir para explicar el motivo.
///
/// Solo se leen las cabeceras de la respuesta; `fallback` es lo que se dice
/// si el servidor responde bien y el fallo está en el propio vídeo.
pub fn probe(url: &str, user_agent: &str, fallback: &str) -> String {
    let agent: Agent = Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(15)))
        .user_agent(match user_agent.trim() {
            "" => DEFAULT_USER_AGENT,
            ua => ua,
        })
        .build()
        .into();
    match agent.get(url).call() {
        Err(e) => describe(&e, url),
        Ok(resp) => {
            let html = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .is_some_and(|t| t.contains("text/html"));
            if html {
                "El enlace devuelve una página web en vez de vídeo. Puede que la suscripción \
                 haya caducado."
                    .to_owned()
            } else {
                fallback.to_owned()
            }
        }
    }
}

/// Traduce un error de red a un mensaje que se entiende sin saber HTTP.
///
/// Solo se nombra el servidor, nunca la URL completa: en las listas de los
/// proveedores la URL lleva el usuario y la contraseña.
pub fn describe(e: &ureq::Error, url: &str) -> String {
    let host = host(url);
    match e {
        ureq::Error::StatusCode(code @ (401 | 403)) => format!(
            "{host} ha rechazado el acceso (HTTP {code}). Comprueba el enlace, el usuario y la \
             contraseña, y que la suscripción siga activa."
        ),
        ureq::Error::StatusCode(404) => {
            format!("{host} no encuentra esa dirección (HTTP 404). Revisa el enlace.")
        }
        ureq::Error::StatusCode(code) if *code >= 500 => format!(
            "{host} ha fallado (HTTP {code}). Suele ser temporal: prueba otra vez en unos minutos."
        ),
        ureq::Error::StatusCode(code) => format!("{host} respondió con un error (HTTP {code})."),
        ureq::Error::HostNotFound => host_not_found(&host),
        ureq::Error::Io(err) if is_dns_error(err) => host_not_found(&host),
        ureq::Error::ConnectionFailed => format!(
            "No se pudo conectar con {host}. Revisa la dirección y el puerto, o si el servidor \
             está caído."
        ),
        ureq::Error::Timeout(_) => format!("{host} tarda demasiado en responder."),
        ureq::Error::Io(err) => match err.kind() {
            io::ErrorKind::ConnectionRefused => format!(
                "{host} rechaza la conexión. Revisa el puerto de la dirección (por ejemplo :8080)."
            ),
            io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::UnexpectedEof => format!(
                "{host} cortó la conexión. Algunos proveedores lo hacen cuando la cuenta ya está \
                 en uso en otro dispositivo."
            ),
            io::ErrorKind::TimedOut => format!("{host} tarda demasiado en responder."),
            _ => format!("Error de red con {host}: {err}"),
        },
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => format!(
            "No se pudo establecer una conexión segura con {host}. Si el enlace empieza por \
             https://, prueba con http://."
        ),
        ureq::Error::BadUri(_) | ureq::Error::Http(_) => {
            "La dirección no es válida: debe empezar por http:// o https://.".to_owned()
        }
        ureq::Error::BodyExceedsLimit(_) => format!("La respuesta de {host} es demasiado grande."),
        ureq::Error::TooManyRedirects | ureq::Error::RedirectFailed => {
            format!("{host} redirige a otra dirección que no responde.")
        }
        other => format!("Error de red con {host}: {other}"),
    }
}

fn host_not_found(host: &str) -> String {
    format!(
        "No se encuentra el servidor {host}. Revisa la dirección. Si funciona en otros \
         dispositivos, puede que tu operador lo esté bloqueando."
    )
}

/// La resolución de nombres falla como error de E/S genérico.
fn is_dns_error(err: &io::Error) -> bool {
    // Windows: WSAHOST_NOT_FOUND, WSATRY_AGAIN, WSANO_RECOVERY, WSANO_DATA.
    matches!(err.raw_os_error(), Some(11001..=11004))
        || err.to_string().contains("failed to lookup address")
}

/// `http://usuario:clave@host:8080/ruta?x` -> `host:8080`
fn host(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    if host.is_empty() {
        "El servidor".to_owned()
    } else {
        host.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_never_includes_credentials_or_path() {
        assert_eq!(
            host("http://prov.tv:8080/get.php?username=u&password=p"),
            "prov.tv:8080"
        );
        assert_eq!(host("http://u:p@prov.tv/x"), "prov.tv");
        assert_eq!(host("prov.tv:80"), "prov.tv:80");
    }

    #[test]
    fn errors_read_naturally() {
        let url = "http://prov.tv:8080/get.php?username=u&password=secreto";
        let msg = describe(&ureq::Error::StatusCode(403), url);
        assert!(msg.starts_with("prov.tv:8080 ha rechazado el acceso (HTTP 403)"));
        for e in [
            ureq::Error::HostNotFound,
            ureq::Error::ConnectionFailed,
            ureq::Error::Io(io::ErrorKind::ConnectionRefused.into()),
            ureq::Error::StatusCode(502),
            ureq::Error::Io(io::Error::from_raw_os_error(11001)),
        ] {
            let msg = describe(&e, url);
            assert!(msg.contains("prov.tv:8080"), "{msg}");
            assert!(!msg.contains("secreto"), "{msg}");
        }
        let dns = describe(&ureq::Error::Io(io::Error::from_raw_os_error(11001)), url);
        assert!(
            dns.starts_with("No se encuentra el servidor prov.tv:8080"),
            "{dns}"
        );
    }

    #[test]
    fn empty_user_agent_falls_back_to_default() {
        // No debe entrar en pánico ni enviar una cabecera vacía.
        let _ = agent("   ");
    }
}
