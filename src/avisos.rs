//! Avisos: quedan en el panel y, si se conecta un bot propio, llegan por Telegram.
use crate::util::*;
use crate::{base, lugares, red};
use chrono::{Local, NaiveDateTime, Timelike};
use serde_json::{Value, json};
use std::path::PathBuf;

pub fn por_defecto() -> Value {
    json!({"ventas": true, "sin_vender": true, "flojo": true, "limite": 15})
}

pub fn ajustes() -> Value {
    let mut a = por_defecto();
    if let Ok(Value::Object(g)) = base::leer("config", "avisos") {
        a.as_object_mut().unwrap().extend(g);
    }
    a
}

// ------------------------------------------------------------------ canales

fn llave() -> PathBuf {
    lugares::datos().join("telegram.json")
}

pub fn telegram() -> Value {
    std::fs::read_to_string(llave())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null)
}

pub fn quitar_telegram() {
    let _ = std::fs::remove_file(llave());
}

fn api_telegram(token: &str, metodo: &str, datos: &Value) -> Res<Value> {
    let raiz =
        std::env::var("VENTAVIVA_TELEGRAM").unwrap_or_else(|_| "https://api.telegram.org".into());
    let (_, r) = red::json(
        red::cliente()
            .post(format!("{raiz}/bot{token}/{metodo}"))
            .json(datos),
        20,
    )
    .map_err(|e| format!("Telegram no respondió: {e}"))?;
    if r["ok"] == true {
        Ok(r["result"].clone())
    } else {
        Err(format!(
            "Telegram dijo: {}",
            corte(&texto(&r, "description"), 200)
        ))
    }
}

/// Hace falta haberle escrito algo al bot antes: de ahí sale a quién mandarle.
pub fn conectar_telegram(token: &str) -> Res<()> {
    let token = token.trim();
    if token.is_empty()
        || !token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ":_-".contains(c))
    {
        return Err("Esa clave no parece la de un bot de Telegram.".into());
    }
    let mensajes = api_telegram(token, "getUpdates", &json!({}))?;
    let chat = mensajes
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| &m["message"]["chat"])
        .rfind(|c| c["type"] == "private")
        .ok_or(
            "El bot todavía no tiene mensajes. Escribile «hola» desde tu celular y probá de nuevo.",
        )?;
    std::fs::write(
        llave(),
        json!({"token": token, "chat": chat["id"], "nombre": texto(chat, "first_name")})
            .to_string(),
    )
    .map_err(|e| e.to_string())?;
    api_telegram(
        token,
        "sendMessage",
        &json!({"chat_id": chat["id"], "text": "Listo: acá te van a llegar los avisos del panel."}),
    )
    .map(|_| ())
}

/// Devuelve si llegó a Telegram. Con datos inventados no sale nada de la PC.
pub fn enviar(titulo: &str, texto_: &str) -> bool {
    let t = telegram();
    if lugares::es_ejemplo() || !t.is_object() {
        return false;
    }
    api_telegram(
        &texto(&t, "token"),
        "sendMessage",
        &json!({"chat_id": t["chat"], "text": format!("{titulo}\n{texto_}")}),
    )
    .inspect_err(|e| base::anotar("error", &format!("avisos: {e}")))
    .is_ok()
}

// ------------------------------------------------------------------ qué avisar

pub struct Aviso {
    clave: String,
    titulo: String,
    texto: String,
    nivel: &'static str,
}

/// Lo que se factura en un día promedio de la última semana hasta esta hora.
fn esperado(doc: &Value, hora: usize) -> f64 {
    let h: Vec<f64> = (0..24)
        .map(|i| suma(lista(doc, "calor").iter().map(|f| num(f.get(i)))))
        .collect();
    let total = suma(h.iter().copied());
    if total == 0.0 {
        0.0
    } else {
        n(&doc["periodos"]["7"]["total"], "ingresos") / 7.0 * suma(h[..hora].iter().copied())
            / total
    }
}

/// Avisos nuevos y las ventas ya vistas. La primera vez no avisa las ventas que ya estaban.
pub fn novedades(
    doc: &Value,
    estado: &Value,
    a: &Value,
    ahora: NaiveDateTime,
) -> (Vec<Aviso>, Vec<i64>) {
    let (mut out, hoy, fecha) = (vec![], &doc["hoy"], texto(&doc["fechas"], "HOY"));
    let ayer = texto(&doc["fechas"], "AYER");
    let mut vistas: std::collections::BTreeSet<i64> = lista(estado, "vistas")
        .iter()
        .map(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0))
        .collect();
    let ultimas = lista(doc, "ultimas");
    let mut nuevas: Vec<&Value> = if estado["vistas"].is_array() {
        ultimas
            .iter()
            .filter(|o| {
                !vistas.contains(&(n(o, "orden") as i64)) && texto(o, "cuando")[..] >= ayer[..]
            })
            .collect()
    } else {
        vec![]
    };
    let ventas = n(hoy, "ventas");
    let van = format!(
        "Hoy van {} en {ventas:.0} {}.",
        us(n(hoy, "ingresos"), 2),
        if ventas == 1.0 { "venta" } else { "ventas" }
    );
    if a["ventas"] == true && !nuevas.is_empty() {
        nuevas.sort_by_key(|o| texto(o, "cuando"));
        if nuevas.len() <= 3 {
            out.extend(nuevas.iter().map(|o| Aviso {
                clave: format!("venta-{}", o["orden"]),
                titulo: format!(
                    "{} de {}",
                    if o["post"] == true {
                        "Venta post-compra"
                    } else {
                        "Venta"
                    },
                    us(n(o, "total"), 2)
                ),
                texto: format!(
                    "{} · {}. {van}",
                    texto(o, "tienda"),
                    texto(o, "cuando").get(11..).unwrap_or_default()
                ),
                nivel: "ok",
            }));
        } else {
            let total = suma(nuevas.iter().map(|o| n(o, "total")));
            out.push(Aviso {
                clave: format!("venta-{}", nuevas[nuevas.len() - 1]["orden"]),
                titulo: format!("{} ventas nuevas: {}", nuevas.len(), us(total, 2)),
                texto: van,
                nivel: "ok",
            });
        }
    }
    let hecho = |k: &str| estado["hechos"].get(k).is_some();
    if a["sin_vender"] == true {
        let limite = n(a, "limite");
        let mudos = lista(&doc["periodos"]["7"], "anuncios").iter().filter(|x| {
            x["activo"] == true
                && n(x, "gasto") >= limite
                && n(x, "ventas") == 0.0
                && !hecho(&format!("mudo-{}", texto(x, "id")))
        });
        for x in mudos.take(3) {
            let edad = dia(&fecha)
                .zip(dia(&texto(x, "creado")))
                .map_or(99, |(h, c)| (h - c).num_days());
            let que = if edad < 7 {
                format!(
                    "Lleva {edad} {}. Todavía es pronto: esperá a los 7 días.",
                    if edad == 1 { "día" } else { "días" }
                )
            } else {
                "Ya pasó los 7 días: conviene revisarlo.".into()
            };
            out.push(Aviso {
                clave: format!("mudo-{}", texto(x, "id")),
                titulo: format!("Gastó {} sin vender", us(n(x, "gasto"), 2)),
                texto: format!("{}. {que}", texto(x, "nombre")),
                nivel: "warn",
            });
        }
    }
    let clave = format!("flojo-{fecha}");
    if a["flojo"] == true && ahora.hour() >= 18 && !hecho(&clave) {
        let (esp, va) = (esperado(doc, ahora.hour() as usize), n(hoy, "ingresos"));
        if esp > 20.0 && va < esp * 0.5 {
            out.push(Aviso {
                clave,
                titulo: "Día flojo".into(),
                texto: format!(
                    "Van {} y a esta hora suelen ir {}. Es un solo día: no toques nada por esto.",
                    us(va, 2),
                    us(esp, 2)
                ),
                nivel: "warn",
            });
        }
    }
    vistas.extend(ultimas.iter().map(|o| n(o, "orden") as i64));
    let sobran = vistas.len().saturating_sub(1500);
    (out, vistas.into_iter().skip(sobran).collect())
}

pub fn revisar(doc: &Value) -> Res<()> {
    let ahora = Local::now().naive_local();
    let estado = base::leer("negocio", "avisos")?;
    let (nuevos, vistas) = novedades(doc, &estado, &ajustes(), ahora);
    let (cuando, desde) = (
        ahora.format("%Y-%m-%dT%H:%M").to_string(),
        iso(menos(ahora.date(), 30)),
    );
    let mut hechos = estado["hechos"].as_object().cloned().unwrap_or_default();
    let mut ultimos: std::collections::VecDeque<Value> =
        lista(&estado, "ultimos").iter().cloned().collect();
    for a in nuevos {
        let llego = enviar(&a.titulo, &a.texto);
        ultimos.push_front(json!({"cuando": cuando, "titulo": a.titulo, "texto": a.texto, "nivel": a.nivel, "llego": llego}));
        if !a.clave.starts_with("venta-") {
            hechos.insert(a.clave, json!(cuando));
        }
    }
    hechos.retain(|_, v| v.as_str().is_some_and(|v| corte(v, 10) >= desde));
    ultimos.truncate(60);
    base::guardar("negocio", "avisos", &json!({"vistas": vistas.iter().map(i64::to_string).collect::<Vec<_>>(), "hechos": hechos, "ultimos": ultimos})).map(|_| ())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn doc() -> Value {
        json!({"fechas": {"HOY": "2026-12-25", "AYER": "2026-12-24"}, "hoy": {"ingresos": 20, "ventas": 1}, "calor": vec![vec![1; 24]; 7],
            "periodos": {"7": {"total": {"ingresos": 1758.4}, "anuncios": [{"id": "9", "nombre": "a", "activo": true, "gasto": 16, "ventas": 0, "creado": "2026-12-23"}]}},
            "ultimas": [{"orden": 2, "tienda": "Huerta", "cuando": "2026-12-25T15:02", "total": 12.5, "post": false}, {"orden": 1, "tienda": "Huerta", "cuando": "2026-12-25T11:00", "total": 9.9, "post": false}]})
    }

    #[test]
    fn avisa_lo_justo() {
        let t = |h| dia("2026-12-25").unwrap().and_hms_opt(h, 0, 0).unwrap();
        let ver = |e: Value, h| {
            novedades(&doc(), &e, &por_defecto(), t(h))
                .0
                .into_iter()
                .map(|a| a.titulo)
                .collect::<Vec<_>>()
        };
        assert_eq!(ver(json!({}), 15), ["Gastó US$ 16,00 sin vender"]); // la primera vez no avisa ventas viejas
        assert_eq!(
            ver(json!({"vistas": ["1"], "hechos": {"mudo-9": "x"}}), 15),
            ["Venta de US$ 12,50"]
        );
        assert_eq!(
            ver(json!({"vistas": [1, 2], "hechos": {"mudo-9": "x"}}), 19),
            ["Día flojo"]
        );
        assert!(
            ver(
                json!({"vistas": [1, 2], "hechos": {"mudo-9": "x", "flojo-2026-12-25": "x"}}),
                19
            )
            .is_empty()
        );
    }
}
