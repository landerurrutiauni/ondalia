//! Cliente HTTP bloqueante (se usa siempre desde hilos de fondo).

use std::time::Duration;

use ureq::Agent;

/// Límite de tamaño de respuesta: las listas grandes pasan de 100 MB.
const MAX_BODY: u64 = 1024 * 1024 * 1024;

pub fn agent(user_agent: &str) -> Agent {
    Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_secs(300)))
        .user_agent(user_agent)
        .build()
        .into()
}

pub fn get_text(agent: &Agent, url: &str) -> Result<String, String> {
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("No se pudo descargar la lista: {e}"))?;
    resp.body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(|e| format!("Error leyendo la respuesta: {e}"))
}

/// GET con parámetros de consulta (codificados por ureq).
pub fn get_text_query(agent: &Agent, url: &str, query: &[(&str, &str)]) -> Result<String, String> {
    let mut req = agent.get(url);
    for (k, v) in query {
        req = req.query(*k, *v);
    }
    let mut resp = req.call().map_err(|e| format!("Error de red: {e}"))?;
    resp.body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(|e| format!("Error leyendo la respuesta: {e}"))
}
