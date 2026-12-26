//! Pedidos por internet. Valida los certificados con los de Windows.
use crate::util::Res;
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

static CLIENTE: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .user_agent("Ventaviva")
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .expect("cliente de internet")
});

pub fn cliente() -> &'static Client {
    &CLIENTE
}

/// Devuelve (código, respuesta). El error no incluye la dirección: puede llevar una clave.
pub fn json(q: RequestBuilder, segundos: u64) -> Res<(u16, Value)> {
    let r = q
        .timeout(Duration::from_secs(segundos))
        .send()
        .map_err(sin_url)?;
    let codigo = r.status().as_u16();
    let t = r.text().map_err(sin_url)?;
    Ok((
        codigo,
        if t.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&t).unwrap_or(Value::String(t))
        },
    ))
}

pub fn sin_url(e: reqwest::Error) -> String {
    let e = e.without_url();
    let mut t = e.to_string();
    let mut s = std::error::Error::source(&e);
    while let Some(x) = s {
        t = format!("{t}: {x}");
        s = x.source();
    }
    t
}

/// Solo direcciones seguras y hasta 200 MB.
pub fn bajar(url: &str, destino: &Path) -> Res<()> {
    if !url.starts_with("https://") {
        return Err("no es una dirección segura".into());
    }
    let r = CLIENTE
        .get(url)
        .timeout(Duration::from_secs(90))
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(sin_url)?;
    let mut f = std::fs::File::create(destino).map_err(|e| e.to_string())?;
    let tope = 200 * 1024 * 1024;
    let n = std::io::copy(&mut r.take(tope + 1), &mut f).map_err(|e| e.to_string())?;
    if n > tope {
        return Err("el archivo es demasiado grande".into());
    }
    Ok(())
}
