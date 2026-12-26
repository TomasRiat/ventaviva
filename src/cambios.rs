//! Historial de cambios: qué se tocó en Meta y en Impultienda, y cómo venía 7 días antes y 7 después.
//!
//! Meta trae su propio historial. Impultienda solo guarda las fechas de cada landing publicada: los precios, productos,
//! pruebas A/B y formas de pago se detectan comparando con la foto anterior.
use crate::util::*;
use chrono::{Duration, NaiveDate};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

const DIAS: i64 = 7;
const APAGADO: [&str; 8] = [
    "inactivo",
    "inactiva",
    "pausado",
    "pausada",
    "archivado",
    "archivada",
    "eliminado",
    "eliminada",
];
pub const CATEGORIAS: [&str; 3] = ["campaign", "ad_set", "ad"];

/// «25/12/2026 a las 7:13 p. m.» → 2026-12-25T19:13
fn hora(s: &str) -> Option<String> {
    static R: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\d+)/(\d+)/(\d{4})\D+(\d+):(\d+)\s*([ap])?").unwrap());
    let s = s.replace('\u{202f}', " ");
    let m = R.captures(&s)?;
    let e = |i: usize| m[i].parse::<u32>().ok();
    let mut h = e(4)?;
    if let Some(ap) = m.get(6) {
        h = h % 12 + if ap.as_str() == "p" { 12 } else { 0 };
    }
    Some(format!(
        "{}-{:02}-{:02}T{h:02}:{:02}",
        &m[3],
        e(2)?,
        e(1)?,
        e(5)?
    ))
}

/// Los presupuestos vienen en centavos.
fn plata(x: &Value) -> Option<f64> {
    x.get("old_value")
        .or_else(|| x.get("new_value"))?
        .as_f64()
        .map(|v| v / 100.0)
        .filter(|v| *v != 0.0)
}

fn hay(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => false,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::Bool(true) => true,
    }
}

fn de_meta(datos: &Value, campana_de: &HashMap<String, String>) -> Obj {
    let mut out = Obj::new();
    for x in CATEGORIAS.iter().flat_map(|c| {
        datos
            .get(format!("cambios|{c}"))
            .map_or(&[][..], |d| lista(d, "result"))
    }) {
        if x["actor_name"] == "Meta" {
            continue;
        }
        let e: Value = x["extra_data"]
            .as_str()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        let (t, viejo, nuevo) = (
            texto(x, "event_type").to_lowercase(),
            &e["old_value"],
            &e["new_value"],
        );
        let (nivel, titulo, a) = if t.contains("campaña") {
            ("campaña", "Campaña", "a")
        } else if t.contains("conjunto") {
            ("conjunto", "Conjunto", "o")
        } else {
            ("anuncio", "Anuncio", "o")
        };
        let que = if t.contains("presupuesto") {
            match (plata(viejo), plata(nuevo)) {
                (Some(a), Some(b)) if a != b => Some((
                    "presupuesto",
                    format!(
                        "Presupuesto {} → {} por día ({:+.0} %)",
                        us(a, 2),
                        us(b, 2),
                        redondo((b / a - 1.0) * 100.0, 0)
                    )
                    .replace('-', "−"),
                )),
                _ => None,
            }
        } else if t.contains("cread") {
            Some((
                "creado",
                if nivel == "campaña" {
                    "Campaña nueva".into()
                } else {
                    format!("{titulo} nuevo")
                },
            ))
        } else if t.contains("estado") {
            let off = |v: &Value| {
                APAGADO.contains(&v.as_str().unwrap_or_default().to_lowercase().as_str())
            };
            match (off(viejo), off(nuevo)) {
                (false, true) => Some(("apagado", format!("{titulo} apagad{a}"))),
                (true, false) => Some(("prendido", format!("{titulo} prendid{a}"))),
                _ => None,
            }
        } else if t.contains("segmentación") && hay(viejo) {
            Some(("publico", "Cambió el público".into()))
        } else if t.contains("puja") && hay(viejo) {
            Some(("puja", "Cambió la puja".into()))
        } else {
            None
        };
        let (Some((tipo, que)), Some(cuando)) = (que, hora(&texto(x, "datetime"))) else {
            continue;
        };
        let objeto = texto(x, "object_id");
        let c = &e["campaign_id"]; // Meta lo llama campaign_id, pero en los anuncios es el conjunto
        let c = if c.is_object() {
            texto(c, "new")
        } else {
            texto(&e, "campaign_id")
        };
        let id = if nivel == "campaña" {
            objeto.clone()
        } else {
            campana_de
                .get(&objeto)
                .or_else(|| campana_de.get(&c))
                .cloned()
                .unwrap_or(c)
        };
        out.insert(format!("m|{objeto}|{tipo}|{cuando}"), json!({"cuando": cuando, "donde": "meta", "tipo": tipo, "texto": que, "objeto": x["object_name"], "nivel": nivel, "id": id}));
    }
    out
}

/// tiendas: [(id, nombre)]
fn foto(datos: &Value, tiendas: &[(String, String)]) -> Obj {
    let mut f = Obj::new();
    for (i, _) in tiendas {
        let Some(ps) = datos.get(format!("productos|{i}")) else {
            continue;
        };
        let de = |k: &str| datos.get(format!("{k}|{i}")).unwrap_or(&NADA);
        let productos: Obj = lista(ps, "productos")
            .iter()
            .map(|p| {
                (
                    texto(p, "id"),
                    json!([p["titulo"], p["precio"], p["activo"]]),
                )
            })
            .collect();
        let tests: Obj = lista(de("tests"), "tests")
            .iter()
            .map(|t| {
                (
                    if hay(&t["id"]) {
                        texto(t, "id")
                    } else {
                        texto(t, "nombre")
                    },
                    json!([t["nombre"], t["estado"]]),
                )
            })
            .collect();
        let cobra: BTreeSet<String> = lista(de("pagos"), "pasarelas")
            .iter()
            .filter(|p| p["operativa"] == true)
            .map(|p| texto(p, "pasarela"))
            .collect();
        f.insert(
            i.clone(),
            json!({"productos": productos, "tests": tests, "cobra": cobra}),
        );
    }
    f
}

fn de_impultienda(
    datos: &Value,
    tiendas: &[(String, String)],
    antes: &Value,
    ahora: &str,
) -> (Obj, Value) {
    let (mut out, nueva) = (Obj::new(), foto(datos, tiendas));
    let hoy = corte(ahora, 16);
    let mut suma = |i: &str, tipo: &str, texto: String, objeto: &str, cuando: &str| {
        let cual = if tipo == "pagos" { &texto } else { objeto }; // el mismo día puede entrar un medio de pago y salir otro
        out.insert(format!("i|{i}|{tipo}|{cual}|{cuando}"), json!({"cuando": cuando, "donde": "impultienda", "tipo": tipo, "texto": texto, "objeto": objeto, "id": i}));
    };
    for (i, _) in tiendas {
        for v in datos
            .get(format!("html|{i}"))
            .map_or(&[][..], |h| lista(h, "versiones"))
        {
            suma(
                i,
                "landing",
                "Landing publicada".into(),
                "",
                &corte(&texto(v, "guardada").replace(' ', "T"), 16),
            ); // cada versión guardada = una publicación
        }
        let (Some(a), Some(b)) = (antes.get(i).filter(|a| hay(a)), nueva.get(i)) else {
            continue;
        };
        let de = |v: &'_ Value, k: &str| v[k].as_object().cloned().unwrap_or_default();
        let (pa, pb, ta, tb) = (
            de(a, "productos"),
            de(b, "productos"),
            de(a, "tests"),
            de(b, "tests"),
        );
        for (k, p) in &pb {
            let (nombre, precio) = (p[0].as_str().unwrap_or_default(), num(p.get(1)));
            let Some(v) = pa.get(k) else {
                suma(
                    i,
                    "producto",
                    if precio != 0.0 {
                        format!("Producto nuevo a {}", us(precio, 2))
                    } else {
                        "Producto nuevo".into()
                    },
                    nombre,
                    &hoy,
                );
                continue;
            };
            let p0 = num(v.get(1));
            if p0 != precio && p0 != 0.0 && precio != 0.0 {
                suma(
                    i,
                    "precio",
                    format!("Precio {} → {}", us(p0, 2), us(precio, 2)),
                    nombre,
                    &hoy,
                );
            }
            if v[2] != p[2] {
                suma(
                    i,
                    "producto",
                    if p[2] == true {
                        "Producto prendido"
                    } else {
                        "Producto apagado"
                    }
                    .into(),
                    nombre,
                    &hoy,
                );
            }
        }
        for (_, p) in pa.iter().filter(|(k, _)| !pb.contains_key(*k)) {
            suma(
                i,
                "producto",
                "Producto quitado".into(),
                p[0].as_str().unwrap_or_default(),
                &hoy,
            );
        }
        for (k, t) in &tb {
            let (nombre, estado) = (
                t[0].as_str().unwrap_or_default(),
                t[1].as_str().unwrap_or_default(),
            );
            match ta.get(k) {
                None => suma(i, "test", "Empezó una prueba A/B".into(), nombre, &hoy),
                Some(v) if v[1] != t[1] => {
                    suma(i, "test", format!("Prueba A/B: {estado}"), nombre, &hoy)
                }
                _ => {}
            }
        }
        let (ca, cb) = (lista(a, "cobra"), lista(b, "cobra"));
        for (de, en, verbo) in [(cb, ca, "Empezó"), (ca, cb, "Dejó")] {
            for p in de.iter().filter(|p| !en.contains(p)) {
                suma(
                    i,
                    "pagos",
                    format!(
                        "{verbo} {} cobrar con {}",
                        if verbo == "Dejó" { "de" } else { "a" },
                        p.as_str().unwrap_or_default()
                    ),
                    "",
                    &hoy,
                );
            }
        }
    }
    let mut f = antes.as_object().cloned().unwrap_or_default();
    f.extend(nueva);
    (out, Value::Object(f))
}

/// previo: documento negocio/cambios. No se pierde nada de lo ya anotado.
pub fn sumar(datos: &Value, previo: &Value, tiendas: &[(String, String)], ahora: &str) -> Value {
    let campana_de = ["conjunto_de", "conjuntos"]
        .iter()
        .flat_map(|k| lista(&datos[*k], "ad_entities"))
        .map(|x| (texto(x, "id"), texto(x, "campaign_id")))
        .collect();
    let (imp, foto) = de_impultienda(datos, tiendas, &previo["foto"], ahora);
    let mut lista = previo["lista"].as_object().cloned().unwrap_or_default();
    lista.extend(de_meta(datos, &campana_de));
    lista.extend(imp);
    let llego = CATEGORIAS
        .iter()
        .any(|c| datos.get(format!("cambios|{c}")).is_some());
    json!({"lista": lista, "foto": foto, "meta_desde": if llego { json!(corte(ahora, 10)) } else { previo["meta_desde"].clone() }})
}

// ------------------------------------------------------------------ antes y después

/// Un día → [gasto, compras, ingresos]
type Filas = HashMap<String, [f64; 3]>;

struct Tramo {
    dias: i64,
    gasto: f64,
    compras: f64,
    ingresos: f64,
    roas: Option<f64>,
}

impl Tramo {
    /// Promedio por día en [a, b).
    fn nuevo(filas: &Filas, a: NaiveDate, b: NaiveDate) -> Self {
        let dias = (b - a).num_days();
        let s = [0, 1, 2].map(|j| {
            suma((0..dias).map(|i| filas.get(&iso(a + Duration::days(i))).map_or(0.0, |f| f[j])))
        });
        let k = dias as f64;
        Tramo {
            dias,
            gasto: r2(s[0] / k),
            compras: s[1],
            ingresos: r2(s[2] / k),
            roas: div(s[2], s[0], 1.0),
        }
    }

    fn json(&self) -> Value {
        json!({"dias": self.dias, "gasto": numero(self.gasto), "compras": numero(self.compras), "ingresos": numero(self.ingresos), "roas": opc(self.roas)})
    }
}

fn veredicto(donde: &str, a: &Tramo, d: &Tramo) -> &'static str {
    let de = |t: &Tramo| {
        if donde == "impultienda" {
            Some(t.ingresos)
        } else {
            t.roas
        }
    };
    match (de(a), de(d)) {
        (Some(x), Some(y)) if x != 0.0 && a.compras + d.compras >= 10.0 => match y / x - 1.0 {
            r if r >= 0.15 => "mejor",
            r if r <= -0.15 => "peor",
            _ => "igual",
        },
        _ => "pocos",
    }
}

/// Junta los cambios del mismo día en la misma campaña o tienda y les pone el antes y el después.
pub fn grupos(doc: &Value, cambios: &Value, notas: &[Value]) -> Vec<Value> {
    let Some(hoy) = dia(&texto(&doc["fechas"], "HOY")) else {
        return vec![];
    };
    let (desde, hasta) = (iso(menos(hoy, 60)), iso(hoy));
    let por_dia = lista(doc, "por_dia");
    let mut juntos: Vec<((String, String, String), Vec<Value>)> = vec![];
    let mut lugar: HashMap<(String, String, String), usize> = HashMap::new();
    let de_notas = notas.iter().map(|x| json!({"cuando": x["cuando"], "donde": "nota", "tipo": "nota", "texto": x["texto"], "objeto": "", "id": x["id"]}));
    for x in cambios
        .as_object()
        .into_iter()
        .flat_map(|o| o.values().cloned())
        .chain(de_notas)
    {
        let d = corte(&texto(&x, "cuando"), 10);
        if d < desde || d > hasta {
            continue;
        }
        let k = (d, texto(&x, "donde"), texto(&x, "id"));
        let i = *lugar.entry(k.clone()).or_insert_with(|| {
            juntos.push((k, vec![]));
            juntos.len() - 1
        });
        juntos[i].1.push(x);
    }
    let mut out = vec![];
    for ((d, donde, id), mut xs) in juntos {
        let Some(fecha) = dia(&d) else { continue };
        let (nombre, filas): (String, Filas) = match donde.as_str() {
            "nota" => (
                "Toda la cuenta".into(),
                por_dia
                    .iter()
                    .map(|x| {
                        (
                            texto(x, "dia"),
                            [n(x, "gasto"), n(x, "ventas"), n(x, "ingresos")],
                        )
                    })
                    .collect(),
            ),
            "impultienda" => match lista(doc, "tiendas")
                .iter()
                .find(|t| t["id"] == id.as_str())
            {
                Some(t) => (
                    texto(t, "corto"),
                    por_dia
                        .iter()
                        .zip(lista(t, "dias"))
                        .map(|(x, v)| (texto(x, "dia"), [0.0, num(v.get(0)), num(v.get(1))]))
                        .collect(),
                ),
                None => ("Tienda archivada".into(), Filas::new()),
            },
            _ => match doc["campana_dia"].get(&id) {
                Some(c) => (
                    texto(c, "nombre"),
                    c["dias"]
                        .as_object()
                        .into_iter()
                        .flatten()
                        .map(|(k, v)| (k.clone(), [0, 1, 2].map(|j| num(v.get(j)))))
                        .collect(),
                ),
                None => (
                    texto(
                        xs.iter()
                            .find(|x| x["nivel"] == "campaña")
                            .unwrap_or(&xs[0]),
                        "objeto",
                    ),
                    Filas::new(),
                ),
            },
        };
        let fin = (fecha + Duration::days(DIAS + 1)).min(hoy); // el día del cambio y el de hoy no cuentan: están a medias
        let antes = Some(Tramo::nuevo(&filas, menos(fecha, DIAS), fecha))
            .filter(|t| t.gasto != 0.0 || t.ingresos != 0.0);
        let despues = ((fin - fecha).num_days() > 1)
            .then(|| Tramo::nuevo(&filas, fecha + Duration::days(1), fin));
        let listo = despues.as_ref().is_some_and(|t| t.dias == DIAS);
        let v = match (&antes, &despues) {
            (Some(a), Some(d)) if listo => json!(veredicto(&donde, a, d)),
            _ if listo => json!("nuevo"),
            _ => Value::Null,
        };
        xs.sort_by_key(|x| texto(x, "cuando"));
        let mut que: Vec<(String, Vec<String>)> = vec![];
        for x in &xs {
            let (t, o) = (texto(x, "texto"), texto(x, "objeto"));
            let k = que.iter().position(|q| q.0 == t).unwrap_or_else(|| {
                que.push((t, vec![]));
                que.len() - 1
            });
            if !o.is_empty() && o != nombre && !que[k].1.contains(&o) {
                que[k].1.push(o);
            }
        }
        let tipos: BTreeSet<String> = xs.iter().map(|x| texto(x, "tipo")).collect();
        let hora: String = texto(&xs[0], "cuando").chars().skip(11).take(5).collect();
        let orden = (d.clone(), hora.clone());
        out.push((orden, json!({"dia": d, "hora": hora, "donde": donde, "id": id, "nombre": nombre, "que": que, "tipos": tipos, "antes": antes.map(|t| t.json()), "despues": despues.map(|t| t.json()),
            "listo": listo, "se_ve": iso(fecha + Duration::days(DIAS + 1)), "veredicto": v})));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|x| x.1).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_la_hora_de_meta() {
        assert_eq!(
            hora("25/12/2026 a las 7:13\u{202f}p. m.").unwrap(),
            "2026-12-25T19:13"
        );
        assert_eq!(
            hora("1/2/2026 a las 12:05 a. m.").unwrap(),
            "2026-02-01T00:05"
        );
        assert_eq!(hora("sin fecha"), None);
    }

    #[test]
    fn detecta_precio_y_pagos() {
        let t = [("a".to_string(), "Tienda".to_string())];
        let antes = json!({"a": {"productos": {"1": ["Pack", 9.9, true]}, "tests": {}, "cobra": ["paypal"]}});
        let datos = json!({"productos|a": {"productos": [{"id": "1", "titulo": "Pack", "precio": 12.9, "activo": true}]}, "pagos|a": {"pasarelas": [{"pasarela": "stripe", "operativa": true}]}});
        let (c, _) = de_impultienda(&datos, &t, &antes, "2026-12-25T10:00:00");
        let ts: Vec<String> = c.values().map(|x| texto(x, "texto")).collect();
        assert_eq!(
            ts,
            [
                "Precio US$ 9,90 → US$ 12,90",
                "Empezó a cobrar con stripe",
                "Dejó de cobrar con paypal"
            ]
        );
    }
}
