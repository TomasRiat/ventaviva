//! Respuestas crudas (recolectar.rs) → documento que muestra el panel. Acá se hacen TODAS las cuentas.
use crate::piezas;
use crate::util::*;
use crate::web;
use chrono::{
    DateTime, Datelike, FixedOffset, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike,
};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

pub const PERIODOS: [&str; 2] = ["7", "30"];
const MEDIDAS: [(&str, &str); 7] = [
    ("gasto", "amount_spent"),
    ("impresiones", "impressions"),
    ("clics", "link_click"),
    ("landing", "omni_landing_page_view"),
    ("checkout", "omni_initiated_checkout"),
    ("compras", "omni_purchase"),
    ("valor", "omni_purchase_values"),
];
const COMPRAS: usize = 5;
const VALOR: usize = 6;

pub fn fechas() -> Value {
    let hoy = Local::now().date_naive();
    let d = |x| iso(menos(hoy, x));
    json!({"HOY": d(0), "AYER": d(1), "D7": d(7), "D14": d(14), "D30": d(30), "D60": d(60)})
}

/// Impultienda separa por moneda; acá solo se suman dólares.
fn usd(v: Option<&Value>) -> f64 {
    suma(
        v.and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|x| x["moneda"] == "USD")
            .map(|x| n(x, "total")),
    )
}

fn medidas(f: &Value) -> [f64; 7] {
    MEDIDAS.map(|(_, c)| r2(n(f, c)))
}

fn con_medidas(o: &mut Value, m: &[f64; 7]) {
    for ((k, _), v) in MEDIDAS.iter().zip(m) {
        o[*k] = numero(*v);
    }
}

fn filas<'a>(datos: &'a Value, clave: &str) -> &'a [Value] {
    datos.get(clave).map_or(&[], |d| lista(d, "ad_entities"))
}

/// Nombre corto de cada tienda. «Marca · Producto» queda en «Marca», salvo que haya varias de la misma marca.
fn cortos(nombres: &[String]) -> Vec<String> {
    let partes: Vec<Vec<&str>> = nombres
        .iter()
        .map(|n| n.split('·').map(str::trim).collect())
        .collect();
    let marca = |p: &[&str]| p[0].to_lowercase();
    partes
        .iter()
        .zip(nombres)
        .map(|(p, n)| {
            if p.len() > 1 && partes.iter().filter(|q| marca(q) == marca(p)).count() > 1 {
                p[1..].join(" · ")
            } else if p.len() > 1 {
                p[0].into()
            } else {
                n.trim().into()
            }
        })
        .collect()
}

// ------------------------------------------------------------------ provincias → dibujo del mapa

static PARENTESIS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(.*?\)").unwrap());
static DE_MAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(province|provincia|department|departamento|region|state|estado|county|governorate|prefecture|metropolitan|metropolitana|city|of|de|del|la|the|do|da)\b").unwrap()
});
static RAROS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9]+").unwrap());

pub fn raso(s: &str) -> String {
    s.nfd()
        .filter(char::is_ascii)
        .collect::<String>()
        .to_lowercase()
        .trim()
        .into()
}

fn norm(s: &str) -> String {
    let s = raso(s);
    let s = PARENTESIS.replace_all(&s, " ");
    let s = DE_MAS.replace_all(&s, " ");
    RAROS.replace_all(&s, " ").trim().into()
}

#[derive(Default)]
struct Ubicador(HashMap<String, Value>);

impl Ubicador {
    /// Qué dibujos del mapa corresponden a una provincia de Meta.
    fn donde(&mut self, pais: &str, region: &str) -> Vec<usize> {
        let mapa = self.0.entry(pais.into()).or_insert_with(|| {
            web::leer(&format!("mapa/regiones/{pais}.json"))
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or(Value::Null)
        });
        let rs = lista(mapa, "r");
        let (r, c) = (raso(&PARENTESIS.replace_all(region, "")), norm(region));
        for (campo, valor) in [("b", &r), ("a", &c), ("g", &c)] {
            let i: Vec<usize> = rs
                .iter()
                .enumerate()
                .filter(|(_, x)| {
                    !valor.is_empty() && lista(x, campo).iter().any(|v| v.as_str() == Some(valor))
                })
                .map(|(k, _)| k)
                .collect();
            if !i.is_empty() {
                let exacto: Vec<usize> = i
                    .iter()
                    .copied()
                    .filter(|k| raso(&texto(&rs[*k], "n")) == r)
                    .collect(); // «Buenos Aires» no es también la Ciudad
                return if exacto.is_empty() { i } else { exacto };
            }
        }
        vec![]
    }
}

// ------------------------------------------------------------------ anuncios

fn senal(gasto: f64, ventas: f64, roas: f64) -> &'static str {
    if ventas >= 5.0 && roas >= 2.0 {
        "ganador"
    } else if gasto >= 15.0 && roas < 1.3 {
        "flojo"
    } else if ventas >= 5.0 || gasto >= 15.0 {
        "mirar"
    } else {
        "pocos-datos"
    }
}

/// Compara el CTR de los últimos 7 días contra los 7 anteriores. dias: 14 × [gasto, impresiones, clics].
fn cansancio(dias: &[[f64; 3]; 14], frecuencia: f64) -> (Option<f64>, bool) {
    let s = |r: std::ops::Range<usize>, j: usize| suma(dias[r].iter().map(|x| x[j]));
    let (ia, ib) = (s(0..7, 1), s(7..14, 1));
    let mut baja = None;
    if ia >= 2000.0 && ib >= 2000.0 {
        let (ca, cb) = (s(0..7, 2) / ia, s(7..14, 2) / ib);
        baja = (ca != 0.0).then(|| redondo((cb / ca - 1.0) * 100.0, 0));
    }
    (baja, frecuencia >= 3.0 || baja.is_some_and(|b| b <= -30.0))
}

#[derive(Default)]
struct Real {
    ventas: f64,
    post: f64,
    ingresos: f64,
    tiendas: BTreeSet<String>,
}

fn anuncios(
    datos: &Value,
    f: &Value,
    per: &str,
    ids: &[String],
    estilos: &[(String, String)],
) -> (Vec<Value>, Value) {
    let mut reales: Vec<(String, Real)> = vec![];
    let mut sueltas = (0.0, 0.0); // ventas que no vienen de un anuncio conocido
    for i in ids {
        let u = &datos[format!("utm|{i}|{per}")]["utm"];
        for x in lista(u, "filas") {
            let (a, v, ing) = (texto(x, "anuncio"), n(x, "ventas"), n(x, "ingresos"));
            if !a.is_empty() && a.bytes().all(|b| b.is_ascii_digit()) {
                let k = reales.iter().position(|r| r.0 == a).unwrap_or_else(|| {
                    reales.push((a, Real::default()));
                    reales.len() - 1
                });
                let r = &mut reales[k].1;
                r.ventas += v;
                r.post += n(x, "post_compra");
                r.ingresos += ing;
                r.tiendas.insert(i.clone());
            } else {
                sueltas.0 += v;
                sueltas.1 += ing;
            }
        }
        sueltas.0 += n(&u["sin_utm"], "ventas");
        sueltas.1 += n(&u["sin_utm"], "ingresos");
    }
    let mut por_pais: HashMap<String, Vec<(f64, Value)>> = HashMap::new();
    for x in filas(datos, &format!("anuncio_pais_{per}")) {
        let m = medidas(x);
        por_pais.entry(texto(x, "id")).or_default().push((
            m[0],
            json!([
                x["country"],
                numero(m[0]),
                numero(m[2].trunc()),
                numero(m[4].trunc()),
                numero(m[COMPRAS].trunc()),
                numero(m[VALOR])
            ]),
        ));
    }
    let d0 = dia(&texto(f, "D14")).unwrap_or_default();
    let mut por_dia: HashMap<String, [[f64; 3]; 14]> = HashMap::new();
    for x in filas(datos, "anuncio_dia") {
        let Some(d) = dia(&texto(x, "date_start")) else {
            continue;
        };
        if let Ok(k @ 0..14) = usize::try_from((d - d0).num_days()) {
            por_dia.entry(texto(x, "id")).or_default()[k] = [
                r2(n(x, "amount_spent")),
                n(x, "impressions").trunc(),
                n(x, "link_click").trunc(),
            ];
        }
    }
    let mut out = vec![];
    for x in filas(datos, &format!("anuncios_{per}")) {
        let (id, m) = (texto(x, "id"), medidas(x));
        let real = reales
            .iter()
            .position(|r| r.0 == id)
            .map(|k| reales.remove(k).1)
            .unwrap_or_default();
        let (repro, frec, dias) = (
            n(x, "video_play_actions"),
            n(x, "frequency"),
            por_dia.get(&id).copied().unwrap_or_default(),
        );
        let (baja, cansado) = cansancio(&dias, frec);
        let mut paises = por_pais.remove(&id).unwrap_or_default();
        paises.sort_by(|a, b| b.0.total_cmp(&a.0));
        let nombre = texto(x, "name");
        let (pieza, estilo) = (
            piezas::pieza(&nombre),
            piezas::estilo(&nombre, repro > 0.0, estilos),
        );
        let (gasto, ing) = (m[0], real.ingresos);
        let mut a = json!({"id": x["id"], "nombre": x["name"], "pieza": pieza, "estilo": estilo, "campana": x["campaign_name"], "conjunto": x["adset_name"],
            "activo": x["effective_status"] == "ACTIVE", "creado": corte(&texto(x, "created_time"), 10)});
        con_medidas(&mut a, &m);
        let mas = json!({"ventas": numero(real.ventas), "post_compra": numero(real.post), "ingresos": numero(r2(ing)), "roas": numero(div(ing, gasto, 1.0).unwrap_or(0.0)), "cpa": opc(div(gasto, real.ventas, 1.0)),
            "ganancia": numero(r2(ing - gasto)), "senal": senal(gasto, real.ventas, if gasto != 0.0 { ing / gasto } else { 0.0 }),
            "ctr": opc(div(m[2], m[1], 100.0)), "cpc": opc(div(gasto, m[2], 1.0)), "cpm": opc(div(gasto, m[1], 1000.0)), "frecuencia": numero(r2(frec)), "video": repro > 0.0,
            "ven_mitad": opc(div(n(x, "video_p50_watched_actions"), repro, 100.0)), "ven_todo": opc(div(n(x, "video_p100_watched_actions"), repro, 100.0)),
            "segundos": opc(Some(n(x, "video_avg_time_watched_actions")).filter(|s| *s != 0.0)),
            "interacciones": numero(suma(["post_reaction", "comment", "post_shares", "post_save"].map(|k| n(x, k))).trunc()),
            "tiendas": real.tiendas, "paises": paises.into_iter().map(|p| p.1).collect::<Vec<_>>(), "dias": dias.map(|d| d.map(numero)), "baja_ctr": opc(baja), "cansado": cansado});
        a.as_object_mut()
            .unwrap()
            .extend(mas.as_object().unwrap().clone());
        out.push((gasto, a));
    }
    for (_, r) in reales {
        // ventas de anuncios que ya no gastaron en el período
        sueltas.0 += r.ventas;
        sueltas.1 += r.ingresos;
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    (
        out.into_iter().map(|a| a.1).collect(),
        json!({"ventas": numero(sueltas.0), "ingresos": numero(r2(sueltas.1))}),
    )
}

// ------------------------------------------------------------------ documento

/// Un día de toda la cuenta.
#[derive(Clone, Default)]
struct Dia {
    dia: String,
    ventas: f64,
    ingresos: f64,
    visitas: f64,
    meta: [f64; 7],
}

const DEL_DIA: [&str; 10] = [
    "ventas",
    "ingresos",
    "visitas",
    "gasto",
    "impresiones",
    "clics",
    "landing",
    "checkout",
    "compras_meta",
    "valor_meta",
];

impl Dia {
    fn valores(&self) -> [f64; 10] {
        let m = &self.meta;
        [
            self.ventas,
            self.ingresos,
            self.visitas,
            m[0],
            m[1],
            m[2],
            m[3],
            m[4],
            m[5],
            m[6],
        ]
    }

    fn json(&self) -> Value {
        let mut o = json!({"dia": self.dia});
        for (k, v) in DEL_DIA.iter().zip(self.valores()) {
            o[*k] = numero(v);
        }
        o
    }
}

fn tramo(dias: &[Dia]) -> Value {
    let mut o = json!({});
    let mut s = [0.0; 10];
    for (j, k) in DEL_DIA.iter().enumerate() {
        s[j] = r2(suma(dias.iter().map(|d| d.valores()[j])));
        o[*k] = numero(s[j]);
    }
    let [ventas, ing, visitas, gasto, ..] = s;
    let mas = json!({"desde": dias[0].dia, "hasta": dias[dias.len() - 1].dia, "roas": opc(div(ing, gasto, 1.0)), "ganancia": numero(r2(ing - gasto)),
        "cpa": opc(div(gasto, ventas, 1.0)), "ticket": opc(div(ing, ventas, 1.0)), "conversion": opc(div(ventas, visitas, 100.0))});
    o.as_object_mut()
        .unwrap()
        .extend(mas.as_object().unwrap().clone());
    o
}

struct Orden {
    orden: Value,
    tienda: String,
    cuando: DateTime<FixedOffset>,
    total: f64,
    moneda: String,
    metodo: Value,
    post: Value,
}

/// Impultienda corta los días en hora de Argentina.
fn argentina() -> FixedOffset {
    FixedOffset::west_opt(3 * 3600).unwrap()
}

fn orden(o: &Value, tienda: &str) -> Option<Orden> {
    let f = texto(o, "fecha");
    let cuando = DateTime::parse_from_rfc3339(&f)
        .map(|d| d.with_timezone(&argentina()))
        .ok()
        .or_else(|| {
            argentina()
                .from_local_datetime(&f.parse::<NaiveDateTime>().ok()?)
                .single()
        })?;
    Some(Orden {
        orden: o["orden"].clone(),
        tienda: tienda.into(),
        cuando,
        total: n(o, "total"),
        moneda: texto(o, "moneda"),
        metodo: o["metodo_pago"].clone(),
        post: o["post_compra"].clone(),
    })
}

fn ordenar(v: &mut [Value], k: &str) {
    v.sort_by(|a, b| n(b, k).total_cmp(&n(a, k)));
}

pub fn calcular(crudo: &Value, generado: &str, estilos: &[(String, String)]) -> Res<Value> {
    let (f, datos) = (&crudo["f"], &crudo["datos"]);
    let hoy: NaiveDate = dia(&texto(f, "HOY")).ok_or("falta la fecha de hoy")?;
    let dias60: Vec<String> = (0..=60).rev().map(|k| iso(menos(hoy, k))).collect(); // 60 completos + hoy
    let dias30 = &dias60[30..];
    let (mut fallas, mut avisos): (Vec<String>, Vec<Value>) = (vec![], vec![]);

    let tiendas_c = lista(&datos["tiendas"], "tiendas");
    let con_meta = f["META"] != false;
    if tiendas_c.is_empty() || (con_meta && filas(datos, "cuenta_dia").is_empty()) {
        return Err("no llegaron las tiendas o el gasto de Meta: dejo los datos anteriores".into());
    }
    let ids: Vec<String> = tiendas_c.iter().map(|t| texto(t, "id")).collect();
    let faltan: Vec<String> = tiendas_c
        .iter()
        .filter(|t| datos.get(format!("serie|{}", texto(t, "id"))).is_none())
        .map(|t| texto(t, "nombre"))
        .collect();
    if !faltan.is_empty() {
        return Err(format!(
            "no llegaron las ventas de {}: dejo los datos anteriores",
            faltan.join(", ")
        ));
    }

    // --- por día
    let mut por_dia: Vec<Dia> = dias60
        .iter()
        .map(|d| Dia {
            dia: d.clone(),
            ..Default::default()
        })
        .collect();
    let mut series: HashMap<&str, Vec<[f64; 3]>> = HashMap::new();
    for i in &ids {
        let mut propia = vec![[0.0; 3]; 61];
        for x in lista(&datos[format!("serie|{i}")], "por_dia") {
            if let Some(k) = dias60.iter().position(|d| x["dia"] == d.as_str()) {
                propia[k] = [n(x, "ventas"), r2(usd(x.get("ingresos"))), n(x, "entradas")];
            }
        }
        for (d, p) in por_dia.iter_mut().zip(&propia) {
            d.ventas += p[0];
            d.ingresos += p[1];
            d.visitas += p[2];
        }
        series.insert(i, propia);
    }
    for x in filas(datos, "cuenta_dia") {
        if let Some(d) = por_dia
            .iter_mut()
            .find(|d| x["date_start"] == d.dia.as_str())
        {
            d.meta = medidas(x);
        }
    }
    por_dia.iter_mut().for_each(|d| d.ingresos = r2(d.ingresos));

    // --- por período
    let (mut ubicar, mut periodos) = (Ubicador::default(), json!({}));
    for per in PERIODOS {
        let k: usize = per.parse().unwrap();
        let (ads, sin_anuncio) = anuncios(datos, f, per, &ids, estilos);
        let total = tramo(&por_dia[60 - k..60]);
        let corte_de = |clave: &str, campos: &[(&str, &str)]| -> Vec<Value> {
            filas(datos, &format!("{clave}_{per}"))
                .iter()
                .map(|x| {
                    let mut o = json!({});
                    for (a, b) in campos {
                        o[*a] = x[*b].clone();
                    }
                    con_medidas(&mut o, &medidas(x));
                    o
                })
                .collect()
        };
        let mut regiones = vec![];
        for x in filas(datos, &format!("region_{per}")) {
            let m = medidas(x);
            if m[1] != 0.0 {
                regiones.push(json!({"pais": x["country"], "region": x["region"], "gasto": numero(m[0]), "impresiones": numero(m[1].trunc()), "clics": numero(m[2].trunc()), "en": ubicar.donde(&texto(x, "country"), &texto(x, "region"))}));
            }
        }
        let edad = corte_de("edad", &[("edad", "age"), ("genero", "gender")]);
        let mut ubicacion = corte_de(
            "ubicacion",
            &[
                ("red", "publisher_platform"),
                ("lugar", "platform_position"),
            ],
        );
        ordenar(&mut ubicacion, "gasto");
        let mut aparato = corte_de("aparato", &[("aparato", "impression_device")]);
        ordenar(&mut aparato, "gasto");
        let mut hora = corte_de(
            "hora",
            &[("hora", "hourly_stats_aggregated_by_advertiser_time_zone")],
        );
        hora.iter_mut().for_each(|h| {
            h["hora"] = json!(corte(&texto(h, "hora"), 2).parse::<i64>().unwrap_or(0))
        });
        hora.sort_by_key(|h| h["hora"].as_i64());

        let gasto = n(&total, "gasto");
        for (vacio, nombre) in [
            (ads.is_empty(), "los anuncios"),
            (regiones.is_empty(), "las provincias"),
            (edad.is_empty(), "la edad y el género"),
            (ubicacion.is_empty(), "las ubicaciones"),
            (hora.is_empty(), "las horas"),
        ] {
            if vacio && gasto != 0.0 {
                fallas.push(format!("No llegaron {nombre} de los últimos {per} días"));
            }
        }
        // control: lo que gastaron los anuncios tiene que dar el gasto de la cuenta
        let g = suma(ads.iter().map(|a| n(a, "gasto")));
        if !ads.is_empty() && (g - gasto).abs() > (gasto * 0.01).max(1.0) {
            fallas.push(format!(
                "Los anuncios de {per} días suman US$ {g:.2} y la cuenta US$ {gasto:.2}"
            ));
        }
        periodos[per] = json!({"total": total, "anterior": tramo(&por_dia[60 - 2 * k..60 - k]), "anuncios": ads, "sin_anuncio": sin_anuncio, "regiones": regiones, "edad": edad, "ubicacion": ubicacion, "aparato": aparato, "hora": hora});
    }

    // --- países, por día (el mapa suma los días que haga falta)
    let mut paises = json!({});
    for x in filas(datos, "pais_dia") {
        let (c, k) = (
            texto(x, "country"),
            dias30.iter().position(|d| x["date_start"] == d.as_str()),
        );
        if let Some(k) = k.filter(|_| c != "unknown") {
            if paises.get(&c).is_none() {
                paises[&c] = json!(vec![[0; 7]; dias30.len()]);
            }
            paises[&c][k] = json!(medidas(x).map(numero));
        }
    }

    // --- tiendas
    let vivo = &datos["vivo"];
    let de_tienda = |v: &'_ Value, i: &str| {
        lista(v, "tiendas")
            .iter()
            .find(|t| t["store_id"] == i)
            .cloned()
            .unwrap_or(Value::Null)
    };
    let resumen = lista(&datos["resumen_hoy"], "tiendas");
    let nombres = cortos(
        &tiendas_c
            .iter()
            .map(|t| texto(t, "nombre"))
            .collect::<Vec<_>>(),
    );
    let (mut tiendas, mut ordenes): (Vec<Value>, Vec<Orden>) = (vec![], vec![]);
    for (t, c) in tiendas_c.iter().zip(nombres) {
        let (i, nombre) = (texto(t, "id"), texto(t, "nombre"));
        let serie = &series[i.as_str()];
        let mut d = json!({"id": t["id"], "nombre": nombre, "corto": c, "url": t["url"], "dias": serie.iter().map(|x| x.map(numero)).collect::<Vec<_>>(), "p": {},
            "ahora": numero(n(&de_tienda(vivo, &i), "activos")), "reembolsos_hoy": numero(n(&de_tienda(&datos["resumen_hoy"], &i)["reembolsos"], "cantidad"))});
        for per in PERIODOS {
            let k: usize = per.parse().unwrap();
            let (act, ant) = (&serie[60 - k..60], &serie[60 - 2 * k..60 - k]);
            let de = |q: &str| datos.get(format!("{q}|{i}|{per}")).unwrap_or(&NADA);
            let (e, car, post) = (de("est"), de("carritos"), de("post"));
            let s = |x: &[[f64; 3]], j: usize| suma(x.iter().map(|x| x[j]));
            let (v, ing) = (s(act, 0), r2(s(act, 1)));
            let (conv, bump, ab) = (&e["conversion"], &e["order_bump"], &car["abandono_real"]);
            d["p"][per] = json!({
                "ventas": numero(v), "ingresos": numero(ing), "ingresos_ant": numero(r2(s(ant, 1))), "ventas_ant": numero(s(ant, 0)),
                "visitas": numero(s(act, 2)), "checkout": e["visitas"]["checkout"],
                "conversion": conv["entradas_a_compra_pct"], "landing_checkout": conv["landing_a_checkout_pct"], "checkout_compra": conv["checkout_a_compra_pct"],
                "casilla": if n(bump, "compras_principales") != 0.0 { bump["tasa_pct"].clone() } else { Value::Null }, "ticket": opc(div(ing, v, 1.0)),
                "metodos": lista(e, "por_metodo_pago").iter().map(|m| json!({"metodo": m["metodo"], "cobros": m["cobros"], "ingresos": numero(r2(usd(m.get("ingresos"))))})).collect::<Vec<_>>(),
                "productos": lista(e, "top_productos").iter().map(|x| json!({"nombre": x["nombre"], "unidades": x["unidades"], "ingresos": numero(r2(usd(x.get("ingresos"))))})).collect::<Vec<_>>(),
                "post": {"totales": post["totales"], "ofertas": lista(post, "ofertas")},
                "carritos": {"total": car["total_carritos"], "estados": car["por_estado"], "monto": numero(r2(usd(car.get("monto_por_moneda")))),
                             "sin_comprar": ab["sin_comprar"], "sesiones": ab["sesiones_checkout"], "origenes": lista(ab, "por_origen").iter().take(12).collect::<Vec<_>>()}});
            let vacio = |x: &Value| x.as_object().is_none_or(|o| o.is_empty());
            if !vacio(e) {
                let dice = usd(e["ventas"].get("ingresos"));
                if (dice - ing).abs() > 0.05 || n(&e["ventas"], "cantidad") != v {
                    fallas.push(format!("{c}: los días suman US$ {ing:.2} y el resumen de {per} días dice US$ {dice:.2}"));
                }
            }
            if vacio(e)
                || vacio(car)
                || vacio(post)
                || datos.get(format!("utm|{i}|{per}")).is_none()
            {
                fallas.push(format!("{c}: faltó parte del detalle de {per} días"));
            }
        }
        let pg = datos.get(format!("pagos|{i}")).unwrap_or(&NADA);
        d["cobra"] = pg["puede_cobrar"].clone();
        let pasarelas: Vec<Value> = lista(pg, "pasarelas")
            .iter()
            .filter(|x| x["configurada"] == true)
            .map(|x| json!({"nombre": forma_de_cobro(&texto(x, "pasarela")), "ok": x["operativa"]}))
            .collect();
        if pg.is_object() && pg["puede_cobrar"] != true && n(&d["p"]["30"], "visitas") != 0.0 {
            avisos.push(json!({"nivel": "grave", "texto": format!("{c} no puede cobrar: ninguna forma de pago está operativa.")}));
        }
        for x in pasarelas.iter().filter(|x| x["ok"] != true) {
            avisos.push(json!({"nivel": "atencion", "texto": format!("{c}: {} está configurado pero no está cobrando.", texto(x, "nombre"))}));
        }
        d["pasarelas"] = Value::Array(pasarelas);
        d["tests"] = json!(
            datos
                .get(format!("tests|{i}"))
                .map_or(&[][..], |t| lista(t, "tests"))
        );
        for off in (0..).step_by(200) {
            let Some(v) = datos.get(format!("ventas|{i}|{off}")) else {
                break;
            };
            ordenes.extend(
                lista(&v["detalle"], "ventas")
                    .iter()
                    .filter_map(|o| orden(o, &c)),
            );
        }
        tiendas.push(d);
    }
    tiendas.sort_by(|a, b| {
        let k = |t: &Value| {
            [
                n(&t["p"]["7"], "ingresos"),
                n(&t["p"]["30"], "ingresos"),
                n(&t["p"]["30"], "visitas"),
            ]
        };
        k(b).partial_cmp(&k(a)).unwrap_or(std::cmp::Ordering::Equal)
    });

    // --- ventas: últimas y por día de la semana y hora
    let mut utm: HashMap<String, Value> = HashMap::new();
    for t in resumen {
        let i = texto(t, "store_id");
        let nombre = tiendas
            .iter()
            .find(|x| x["id"] == i.as_str())
            .map_or_else(|| texto(t, "nombre"), |x| texto(x, "corto"));
        for o in lista(t, "ordenes") {
            utm.insert(o["orden"].to_string(), o["utm"]["campaign"].clone());
            if o["estado"] == "aprobada" {
                ordenes.extend(orden(o, &nombre)); // las de hoy, más frescas que el detalle
            }
        }
    }
    let (mut lugar, mut unicas): (HashMap<String, usize>, Vec<Orden>) = (HashMap::new(), vec![]);
    for o in ordenes {
        match lugar.get(&o.orden.to_string()) {
            Some(&k) => unicas[k] = o,
            None => {
                lugar.insert(o.orden.to_string(), unicas.len());
                unicas.push(o);
            }
        }
    }
    let mut ordenes = unicas;
    ordenes.sort_by_key(|o| std::cmp::Reverse(o.cuando));
    let dias31 = &dias60[30..];
    let mut metodos: Vec<(String, Vec<[f64; 2]>)> = vec![]; // cobros y total por forma de pago: de acá salen las comisiones
    let mut calor = [[0u32; 24]; 7];
    let mut en_periodo = 0u32;
    for o in &ordenes {
        let f = o.cuando.date_naive();
        if let Some(k) = dias31
            .iter()
            .position(|d| *d == iso(f))
            .filter(|_| o.moneda == "USD")
        {
            let m = o.metodo.as_str().unwrap_or("otro");
            let j = metodos.iter().position(|x| x.0 == m).unwrap_or_else(|| {
                metodos.push((m.into(), vec![[0.0; 2]; 31]));
                metodos.len() - 1
            });
            let c = &mut metodos[j].1[k];
            *c = [c[0] + 1.0, r2(c[1] + o.total)];
        }
        if o.post != true && f < hoy {
            calor[o.cuando.weekday().num_days_from_monday() as usize][o.cuando.hour() as usize] +=
                1;
            en_periodo += 1;
        }
    }
    let t30 = &periodos["30"]["total"];
    let (cobrado, facturado) = (
        suma(metodos.iter().flat_map(|m| m.1[..30].iter().map(|x| x[1]))),
        n(t30, "ingresos"),
    );
    if (cobrado - facturado).abs() > (cobrado * 0.01).max(1.0) {
        fallas.push(format!("Los cobros de 30 días suman US$ {cobrado:.2} y las ventas US$ {facturado:.2}: la ganancia puede tener esa diferencia"));
    }
    if f64::from(en_periodo) != n(t30, "ventas") {
        fallas.push(format!(
            "El detalle trae {en_periodo} ventas en 30 días y el total dice {:.0}",
            n(t30, "ventas")
        ));
    }
    let ultimas: Vec<Value> = ordenes.iter().take(60).map(|o| json!({"orden": o.orden, "tienda": o.tienda, "cuando": o.cuando.format("%Y-%m-%dT%H:%M").to_string(), "total": numero(o.total), "moneda": o.moneda,
        "metodo": o.metodo, "post": o.post, "campana": utm.get(&o.orden.to_string()).unwrap_or(&NADA)})).collect();

    // --- quién está mirando ahora
    let mut mirando = json!({});
    for x in lista(vivo, "tiendas")
        .iter()
        .flat_map(|t| lista(t, "por_pais"))
    {
        let p = texto(x, "pais");
        mirando[&p] = numero(n(&mirando, &p) + n(x, "activos"));
    }

    // --- campañas y presupuesto
    let algo = |x: f64| opc(Some(x).filter(|x| *x != 0.0));
    let mut campanas: Vec<Value> = filas(datos, "campanas").iter().map(|x| {
        let cj: Vec<Value> = filas(datos, "conjuntos").iter().filter(|c| c["campaign_id"] == x["id"]).map(|c| json!({"nombre": c["name"], "presupuesto": algo(n(c, "daily_budget")), "gasto7": numero(r2(n(c, "amount_spent"))),
            "tocado": corte(&texto(c, "updated_time"), 10), "frecuencia": numero(r2(n(c, "frequency")))})).collect();
        let (inicio, fin) = (corte(&texto(x, "start_time"), 10), corte(&texto(x, "stop_time"), 10));
        let propio = n(x, "daily_budget");
        let diario = if propio != 0.0 { propio } else { suma(cj.iter().map(|c| n(c, "presupuesto"))) };
        json!({"id": x["id"], "nombre": x["name"], "presupuesto": numero(r2(diario)), "inicio": inicio, "fin": if fin.is_empty() { Value::Null } else { json!(fin) },
            "futura": inicio > texto(f, "HOY"), "vacia": cj.is_empty(), "gasto7": numero(r2(n(x, "amount_spent"))), "conjuntos": cj})
    }).collect();
    ordenar(&mut campanas, "presupuesto");
    let presupuesto = r2(suma(
        campanas
            .iter()
            .filter(|c| c["futura"] == false && c["vacia"] == false)
            .map(|c| n(c, "presupuesto")),
    ));

    let mut campana_dia = json!({});
    for x in filas(datos, "campana_dia") {
        let i = texto(x, "id");
        if campana_dia.get(&i).is_none() {
            campana_dia[&i] = json!({"nombre": x["name"], "dias": {}});
        }
        campana_dia[&i]["dias"][texto(x, "date_start")] = json!(
            ["amount_spent", "omni_purchase", "omni_purchase_values"].map(|k| numero(r2(n(x, k))))
        );
    }
    let prox = &datos["cobros_plan"]["proximo_cobro"];
    let mut plan =
        json!({"comision": datos["plan"].get("comision_pct").cloned().unwrap_or(json!(2))});
    let mes = num(Some(&json!(texto(prox, "total").replace("USD", ""))));
    if mes != 0.0 {
        plan["mes"] = numero(mes);
        plan["nota"] = json!(format!(
            "Próximo cobro: {} el {}",
            texto(prox, "total"),
            corte(&texto(prox, "fecha"), 10)
        ));
    }

    let pt = &datos["puntaje"];
    let errores = match &datos["errores"]["errors"] {
        Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
        x => x.clone(),
    };
    for e in errores.as_array().into_iter().flatten().take(5) {
        let t = if e.is_object() {
            let m = ["error_message", "message"]
                .iter()
                .map(|k| texto(e, k))
                .find(|t| !t.is_empty())
                .unwrap_or_else(|| e.to_string());
            format!("Meta frenó un anuncio: {}", corte(&m, 220))
        } else {
            corte(e.as_str().unwrap_or(&e.to_string()), 220)
        };
        avisos.push(json!({"nivel": "grave", "texto": t}));
    }
    for (clave, nombre) in [
        ("pais_dia", "el gasto por país"),
        ("vivo", "los visitantes en vivo"),
        ("campanas", "las campañas"),
        ("puntaje", "el puntaje de Meta"),
    ] {
        if datos.get(clave).is_none() && (con_meta || clave == "vivo") {
            fallas.push(format!("No llegó {nombre}"));
        }
    }
    let metodo_dia: Obj = metodos
        .into_iter()
        .map(|(k, v)| {
            (
                k,
                json!(v.into_iter().map(|x| x.map(numero)).collect::<Vec<_>>()),
            )
        })
        .collect();
    let consejos_meta: Vec<Value> = lista(pt, "recommendations").iter().map(|x| {
        let c = &x["recommendation_content"];
        json!({"titulo": c["lift_estimate"], "texto": c["body"], "puntos": numero(n(c, "opportunity_score_lift")), "link": x["url"]})
    }).collect();

    Ok(
        json!({"generado": generado, "fechas": f, "hoy": tramo(&por_dia[60..61]), "ayer": tramo(&por_dia[59..60]), "antes_ayer": tramo(&por_dia[58..59]), "por_dia": por_dia.iter().map(Dia::json).collect::<Vec<_>>(),
        "periodos": periodos, "dias_pais": dias30, "paises": paises, "tiendas": tiendas, "ultimas": ultimas, "calor": calor,
        "vivo": {"total": numero(n(vivo, "total")), "paises": mirando, "generado": vivo["generado"]}, "campanas": campanas, "campana_dia": campana_dia, "metodo_dia": metodo_dia, "plan": plan,
        "presupuesto_dia": numero(presupuesto), "puntaje": {"valor": pt["opportunity_score"], "consejos": consejos_meta}, "avisos": avisos, "fallas": fallas}),
    )
}

/// Lo que necesita el analista, sin series largas.
pub fn para_consejos(d: &Value) -> Value {
    const DEL_ANUNCIO: [&str; 22] = [
        "nombre",
        "campana",
        "conjunto",
        "activo",
        "creado",
        "gasto",
        "ventas",
        "post_compra",
        "ingresos",
        "roas",
        "cpa",
        "senal",
        "impresiones",
        "clics",
        "ctr",
        "cpc",
        "checkout",
        "compras",
        "frecuencia",
        "baja_ctr",
        "ven_mitad",
        "segundos",
    ];
    let fila = |x: &Value, ks: &[&str]| Value::Array(ks.iter().map(|k| x[*k].clone()).collect());
    let mut out = json!({"generado": d["generado"], "hoy_parcial": d["hoy"], "ayer": d["ayer"], "presupuesto_diario_prendido": d["presupuesto_dia"], "campanas": d["campanas"], "avisos": d["avisos"]});
    for per in PERIODOS {
        let (p, k): (_, usize) = (&d["periodos"][per], per.parse().unwrap());
        let minimo = if per == "7" { 5.0 } else { 20.0 };
        let mut ps: Vec<(String, [f64; 7])> = d["paises"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(c, v)| {
                (
                    c.clone(),
                    std::array::from_fn(|j| {
                        r2(suma(
                            v.as_array()
                                .into_iter()
                                .flatten()
                                .skip(30 - k)
                                .take(k)
                                .map(|x| num(x.get(j))),
                        ))
                    }),
                )
            })
            .collect();
        ps.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]));
        let ps: Obj = ps
            .into_iter()
            .take(25)
            .map(|(c, v)| (c, json!(v.map(numero))))
            .collect();
        let anuncios: Vec<Value> = lista(p, "anuncios")
            .iter()
            .filter(|a| n(a, "gasto") >= minimo)
            .take(30)
            .map(|a| {
                let mut o: Obj = DEL_ANUNCIO
                    .iter()
                    .map(|k| (k.to_string(), a[*k].clone()))
                    .collect();
                o.insert(
                    "paises".into(),
                    json!(lista(a, "paises").iter().take(5).collect::<Vec<_>>()),
                );
                Value::Object(o)
            })
            .collect();
        let grandes = |clave: &str, ks: &[&str]| -> Vec<Value> {
            lista(p, clave)
                .iter()
                .filter(|x| n(x, "gasto") > 3.0)
                .map(|x| fila(x, ks))
                .collect()
        };
        let tiendas: Vec<Value> = lista(d, "tiendas")
            .iter()
            .filter(|t| n(&t["p"][per], "visitas") != 0.0)
            .map(|t| {
                let mut o = json!({"tienda": t["corto"], "cobra": t["cobra"]});
                let q = t["p"][per].as_object().cloned().unwrap_or_default();
                let productos: Vec<Value> = lista(&t["p"][per], "productos")
                    .iter()
                    .take(6)
                    .cloned()
                    .collect();
                o.as_object_mut().unwrap().extend(q);
                o["productos"] = json!(productos);
                o
            })
            .collect();
        out[format!("ultimos_{per}_dias")] = json!({"total": p["total"], "anterior": p["anterior"], "sin_anuncio": p["sin_anuncio"], "anuncios": anuncios,
            "paises [gasto, impresiones, clics, landing, checkout, compras segun Meta, valor segun Meta]": ps,
            "edad_genero": grandes("edad", &["edad", "genero", "gasto", "clics", "compras", "valor"]), "ubicaciones": grandes("ubicacion", &["red", "lugar", "gasto", "clics", "compras", "valor"]), "tiendas": tiendas});
    }
    out["ventas_por_dia_semana_y_hora_30d (lunes primero, 24 horas)"] = d["calor"].clone();
    let pd = lista(d, "por_dia");
    out["por_dia"] = pd[pd.len().saturating_sub(22)..]
        .iter()
        .map(|x| fila(x, &["dia", "ventas", "ingresos", "gasto", "visitas"]))
        .collect();
    out
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn acorta_los_nombres() {
        let ver = |ns: &[&str]| cortos(&ns.iter().map(|n| n.to_string()).collect::<Vec<_>>());
        assert_eq!(
            ver(&["Huerta · Kit de primavera", "Cocina fácil"]),
            ["Huerta", "Cocina fácil"]
        );
        assert_eq!(
            ver(&["Huerta · Kit", "huerta · Curso", "Otra"]),
            ["Kit", "Curso", "Otra"]
        );
    }
}
