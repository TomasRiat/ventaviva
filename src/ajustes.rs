//! Lo que cada negocio configura en la pestaña Ajustes, y la comprobación de las conexiones.
use crate::recolectar::{self, META};
use crate::util::*;
use crate::{base, lugares};
use serde_json::{Value, json};

fn por_defecto() -> Value {
    json!({"listo": false, "negocio": "Mi negocio", "cuenta_meta": "", "objetivo_dia": 0, "tope_dia": 0, "cada_minutos": 0, "desde": 8, "hasta": 23, "consejos": true, "contexto": "", "estilos": "", "videos": ""})
}

pub fn leer() -> Value {
    let mut a = por_defecto();
    if let Ok(Value::Object(g)) = base::leer("config", "general") {
        a.as_object_mut().unwrap().extend(g);
    }
    a
}

fn limpiar(cambios: &Value) -> Res<Obj> {
    let mut out = Obj::new();
    for (k, inicial) in por_defecto().as_object().unwrap() {
        let Some(v) = cambios.get(k) else { continue };
        let bien = match inicial {
            Value::Bool(_) => json!(v == true),
            Value::Number(_) => numero(r2(num(Some(v)).clamp(0.0, 1e6))),
            _ => json!(corte(
                v.as_str().unwrap_or_default().trim(),
                if k == "contexto" { 8000 } else { 1000 }
            )),
        };
        out.insert(k.clone(), bien);
    }
    if let Some(c) = out.get("cuenta_meta").and_then(Value::as_str) {
        let c = c.trim_start_matches("act_").to_string();
        if !c.bytes().all(|b| b.is_ascii_digit()) {
            return Err("El número de la cuenta de Meta lleva solo números.".into());
        }
        out.insert("cuenta_meta".into(), json!(c));
    }
    if let Some(m) = out
        .get("cada_minutos")
        .and_then(Value::as_i64)
        .filter(|m| *m != 0 && *m < 15)
    {
        return Err(format!(
            "Actualizar cada {m} minutos es demasiado seguido: el mínimo es 15."
        ));
    }
    if let Some(v) = out
        .get("videos")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty() && !std::path::Path::new(v).is_dir())
    {
        return Err(format!("No encuentro la carpeta {v}"));
    }
    Ok(out)
}

pub fn guardar(cambios: &Value) -> Res<Value> {
    base::actualizar("config", "general", &Value::Object(limpiar(cambios)?))?;
    Ok(leer())
}

/// Una regla por línea: «palabra = Estilo». Sirve para comparar tipos de anuncio.
pub fn estilos(a: &Value) -> Vec<(String, String)> {
    texto(a, "estilos")
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(p, e)| (p.trim().to_lowercase(), e.trim().to_string()))
        .filter(|(p, e)| !p.is_empty() && !e.is_empty())
        .collect()
}

/// «meta-ads: https://… - ✔ Connected» → bien, sin permiso, sin comprobar, falla o falta.
fn estado(lineas: &str, nombre: &str) -> &'static str {
    match lineas
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{nombre}:")))
        .map(str::to_lowercase)
    {
        None => "falta",
        Some(l) if l.contains("needs authentication") => "sin permiso",
        Some(l) if l.contains("not checked") => "sin comprobar", // los locales, si la carpeta no es de confianza
        Some(l)
            if l.contains("connected") && !l.contains("failed") && !l.contains("not connected") =>
        {
            "bien"
        }
        Some(_) => "falla",
    }
}

/// Le pregunta a Claude Code qué tiene conectado. No gasta tokens.
pub fn conexiones() -> Value {
    let version = recolectar::correr(&["--version"], "", 1, &[])
        .ok()
        .filter(|r| r.0 == 0)
        .map(|r| r.1.trim().to_string());
    let lineas = if version.is_some() {
        recolectar::correr(&["mcp", "list"], "", 2, &[])
            .map(|r| r.1)
            .unwrap_or_default()
    } else {
        String::new()
    };
    json!({"claude": version, "impultienda": estado(&lineas, "impultienda"), "meta": estado(&lineas, "meta-ads"), "propio": estado(&lineas, "ventaviva"),
        "programa": std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default(), "ffmpeg": cual("ffmpeg.exe").is_some()})
}

/// Las cuentas publicitarias que ve el usuario, para elegir una en vez de buscar el número.
pub fn cuentas() -> Res<Value> {
    if lugares::es_ejemplo() {
        return Err("Primero salí del ejemplo.".into());
    }
    let pedido = vec![(
        "cuentas".to_string(),
        (
            format!("{META}get_ad_accounts"),
            json!({"limit": 50, "advertiser_job": "report_measure_or_look_up"}),
        ),
    )];
    let (mut d, mut e, _) = recolectar::pedir(&pedido, 1, 1, 3);
    let d = d.remove("cuentas").ok_or_else(|| {
        e.remove("cuentas")
            .unwrap_or_else(|| "Meta no respondió.".into())
    })?;
    Ok(lista(&d, "ad_accounts").iter().filter(|c| c["is_ads_mcp_enabled"] != false && c["is_queryable"] != false).map(|c| json!({"id": texto(c, "ad_account_id"), "nombre": c["ad_account_name"], "empresa": c["business_name"]})).collect())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn limpia_lo_que_llega() {
        let r = limpiar(&json!({"cuenta_meta": " act_123 ", "objetivo_dia": "250", "otra": 1, "consejos": false})).unwrap();
        assert_eq!(
            Value::Object(r),
            json!({"cuenta_meta": "123", "objetivo_dia": 250, "consejos": false})
        );
        assert!(limpiar(&json!({"cuenta_meta": "mi cuenta"})).is_err());
        assert!(limpiar(&json!({"cada_minutos": 5})).is_err());
    }

    #[test]
    fn entiende_las_conexiones() {
        let l = "Checking…\nmeta-ads: https://mcp.facebook.com/ads (HTTP) - ✔ Connected\nimpultienda: https://x (HTTP) - ! Needs authentication\notra: y - ✘ Failed to connect\nlocal: npx z - - Not checked (folder not trusted; run `claude` here)";
        assert_eq!(
            ["meta-ads", "impultienda", "otra", "local", "nada"].map(|n| estado(l, n)),
            ["bien", "sin permiso", "falla", "sin comprobar", "falta"]
        );
    }

    #[test]
    fn lee_los_estilos() {
        assert_eq!(
            estilos(&json!({"estilos": "Reto = Desafío\nsin igual\n = x"})),
            [("reto".to_string(), "Desafío".to_string())]
        );
    }
}
