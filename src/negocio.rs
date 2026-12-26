//! Actualiza los datos: ventas (Impultienda), anuncios (Meta) y consejos.
//!
//! Cada vez mira las ventas y el gasto de hoy (3 consultas); una vez por hora, lo que cambia en el día; y a la mañana y a la
//! noche, todo. Después manda los avisos.
use crate::util::*;
use crate::{
    ajustes, avisos, base, calcular, cambios, ejemplo, ganancia, lugares, piezas, recolectar,
};
use chrono::{Duration, Local, NaiveDateTime, Timelike};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

const MINUTOS_MAX: u64 = 27;
const PROMPT: &str = include_str!("../consejos/prompt.md");

fn esquema() -> Value {
    fn obj(p: Value) -> Value {
        let claves: Vec<_> = p.as_object().unwrap().keys().cloned().collect();
        json!({"type": "object", "properties": p, "required": claves, "additionalProperties": false})
    }
    let t = json!({"type": "string"});
    let varios = |p: Value| json!({"type": "array", "items": obj(p)});
    obj(json!({"resumen": t, 
        "consejos": varios(json!({"titulo": t, "tema": {"enum": ["anuncios", "conversion", "producto", "contenido", "paises", "otro"]}, "impacto": {"enum": ["alto", "medio", "bajo"]}, "que_se_ve": t, "que_hacer": t, "riesgo": t, "vuelta_atras": t})),
        "alertas": varios(json!({"nivel": {"enum": ["grave", "atencion"]}, "texto": t})), "vence": varios(json!({"fecha": t, "texto": t}))}))
}

/// Todo lo que lee el analista, ya calculado.
pub fn datos_consejos(doc: &Value) -> Res<Value> {
    let g = ganancia::calcular(doc, &base::leer("config", "costos")?);
    let mut d = calcular::para_consejos(doc);
    if g.is_object() {
        let mut real = json!({"roas_minimo": g["roas_minimo"]});
        for (k, p) in g["periodos"].as_object().into_iter().flatten() {
            real[format!("ultimos_{k}_dias")] = [
                "ingresos",
                "gasto",
                "impultienda",
                "cobro",
                "fijos",
                "queda",
                "margen",
            ]
            .iter()
            .map(|c| (c.to_string(), p[*c].clone()))
            .collect::<Obj>()
            .into();
        }
        d["ganancia_real"] = real;
    }
    Ok(d)
}

fn pedir_consejos(doc: &Value) -> Res<f64> {
    let previo = base::leer("negocio", "consejos")?;
    let ant: Vec<String> = lista(&previo, "consejos")
        .iter()
        .map(|c| format!("- {}: {}", texto(c, "titulo"), texto(c, "que_hacer")))
        .collect();
    let ant = if ant.is_empty() {
        "(ninguna)".into()
    } else {
        ant.join("\n")
    };
    let a = ajustes::leer();
    let o = |k: &str| {
        if n(&a, k) > 0.0 {
            us(n(&a, k), 0)
        } else {
            "sin definir".into()
        }
    };
    let contexto = if texto(&a, "contexto").is_empty() {
        "(no escribió nada)".into()
    } else {
        texto(&a, "contexto")
    };
    let prompt = PROMPT
        .replace("{HOY}", &texto(&doc["fechas"], "HOY"))
        .replace("{NEGOCIO}", &texto(&a, "negocio"))
        .replace("{OBJETIVO}", &o("objetivo_dia"))
        .replace("{TOPE}", &o("tope_dia"))
        .replace("{CONTEXTO}", &contexto)
        .replace("{ANTERIORES}", &ant)
        .replace("{DATOS}", &datos_consejos(doc)?.to_string());
    let esq = esquema().to_string();
    let (codigo, salida, err) = recolectar::correr(
        &[
            "-p",
            "--model",
            "sonnet",
            "--output-format",
            "json",
            "--json-schema",
            &esq,
            "--permission-mode",
            "dontAsk",
            "--tools",
            "",
            "--strict-mcp-config",
        ],
        &prompt,
        12,
        &[],
    )?;
    let sobre: Value = serde_json::from_str(salida.trim()).unwrap_or(Value::Null);
    let mut c = sobre["structured_output"].clone();
    if codigo != 0 || sobre["is_error"] == true || !c.is_object() {
        let detalle = [texto(&sobre, "result"), err, salida]
            .into_iter()
            .find(|t| !t.trim().is_empty())
            .unwrap_or_default();
        return Err(format!(
            "Claude no devolvió los consejos: {}",
            corte(&detalle, 300)
        ));
    }
    let hoy = Local::now().date_naive();
    let mut vence: Vec<(String, Value)> = lista(&c, "vence")
        .iter()
        .filter_map(|v| {
            let mut f = dia(&texto(v, "fecha"))?;
            let faltan = (f - hoy).num_days();
            if (-369..-300).contains(&faltan) {
                f = f.checked_add_months(chrono::Months::new(12))?; // el analista a veces erra el año al pasar a enero
            } else if faltan < 0 {
                return None;
            }
            Some((iso(f), json!({"fecha": iso(f), "texto": v["texto"]})))
        })
        .collect();
    vence.sort_by(|a, b| a.0.cmp(&b.0));
    c["vence"] = vence.into_iter().map(|v| v.1).collect();
    if let Some(a) = c["alertas"].as_array_mut() {
        a.sort_by_key(|a| a["nivel"] != "grave");
    }
    c["generado"] = json!(ahora());
    base::guardar("negocio", "consejos", &c)?;
    Ok(n(&sobre, "total_cost_usd"))
}

fn momento(s: &str) -> Option<NaiveDateTime> {
    s.parse().ok()
}

/// Lo pesado (detalle completo y consejos) va a la mañana, desde las 8, y a la noche, desde las 20.
fn toca(ultima: &str, ahora: NaiveDateTime) -> bool {
    let Some(ult) = momento(ultima) else {
        return true;
    };
    [20, 8]
        .into_iter()
        .find(|h| ahora.hour() >= *h)
        .and_then(|h| ahora.date().and_hms_opt(h, 0, 0))
        .is_some_and(|turno| ult < turno)
}

// ------------------------------------------------------------------ una sola a la vez

fn candado() -> PathBuf {
    lugares::datos().join("negocio.lock")
}

pub fn corriendo() -> bool {
    candado()
        .metadata()
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < MINUTOS_MAX * 60))
}

struct Candado;

impl Candado {
    fn tomar() -> Option<Self> {
        if corriendo() {
            return None;
        }
        let _ = std::fs::create_dir_all(lugares::datos());
        let _ = std::fs::remove_file(candado()); // quedó de una corrida que se cortó
        let mut f = File::options()
            .write(true)
            .create_new(true)
            .open(candado())
            .ok()?;
        let _ = write!(f, "{}", std::process::id());
        Some(Candado)
    }
}

impl Drop for Candado {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(candado());
    }
}

// ------------------------------------------------------------------ respuestas del día

pub fn leer_crudo(p: &Path) -> Option<Value> {
    serde_json::from_reader(BufReader::new(GzDecoder::new(File::open(p).ok()?))).ok()
}

fn guardar_crudo(p: &Path, v: &Value) -> Res<()> {
    let parcial = p.with_extension("tmp");
    let escribir = || -> std::io::Result<()> {
        let mut g = GzEncoder::new(
            BufWriter::new(File::create(&parcial)?),
            Compression::default(),
        );
        serde_json::to_writer(&mut g, v)?;
        g.finish()?.flush()?;
        std::fs::rename(&parcial, p)
    };
    escribir().map_err(|e| format!("no se pudieron guardar las respuestas: {e}"))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Consejos {
    Pedir,
    No,
    SiToca,
}

/// rapido: si lo demás se trajo hace menos de una hora, solo las ventas. Devuelve false si ya había una actualización en curso.
pub fn actualizar(consejos: Consejos, rapido: bool) -> Res<bool> {
    let Some(_candado) = Candado::tomar() else {
        return Ok(false);
    };
    if lugares::es_ejemplo() {
        return ejemplo::armar().map(|()| true);
    }
    hacer(consejos, rapido)
        .inspect_err(|e| base::anotar("error", &format!("negocio: {}", corte(e, 500))))
        .map(|()| true)
}

fn hacer(consejos: Consejos, rapido: bool) -> Res<()> {
    let (previo, mut f, reloj) = (
        base::leer("negocio", "ultimo")?,
        calcular::fechas(),
        Local::now().naive_local(),
    );
    let mios = ajustes::leer();
    f["META"] = json!(!texto(&mios, "cuenta_meta").is_empty());
    let carpeta = lugares::crudo();
    std::fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
    let archivo = carpeta.join(format!("{}.json.gz", texto(&f, "HOY")));
    let antes = leer_crudo(&archivo).unwrap_or(Value::Null);
    let completo = toca(&texto(&antes, "completo"), reloj);
    let corto = rapido
        && !completo
        && momento(&texto(&antes, "hora")).is_some_and(|h| reloj - h < Duration::minutes(55));
    let hist = base::leer("negocio", "cambios")?;
    if let Some(d) = dia(&texto(&hist, "meta_desde")) {
        f["CAMBIOS"] = json!(iso(menos(d, 2))); // ya está lo viejo: alcanza con los últimos días
    }
    let viejos = antes["datos"].as_object();
    let mut t = match viejos {
        Some(v) if corto => {
            let mut t = recolectar::vistazo(&f, v);
            for (k, x) in antes["fallas"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(k, _)| !t.datos.contains_key(*k))
                .map(|(k, x)| (k.clone(), x.as_str().unwrap_or_default().to_string()))
                .collect::<Vec<_>>()
            {
                t.fallas.entry(k).or_insert(x);
            }
            t
        }
        _ => recolectar::recolectar(
            &f,
            lista(&previo, "tiendas")
                .iter()
                .map(|t| texto(t, "id"))
                .filter(|i| !i.is_empty())
                .collect(),
            viejos.filter(|_| !completo),
        )?,
    };
    let fallas = std::mem::take(&mut t.fallas);
    let crudo = json!({"f": f, "completo": if completo { json!(ahora()) } else { antes["completo"].clone() }, "hora": if corto { antes["hora"].clone() } else { json!(ahora()) }, "datos": t.datos, "fallas": fallas});
    let doc = calcular::calcular(&crudo, &ahora(), &ajustes::estilos(&mios)).inspect_err(|_| {
        let _ = guardar_crudo(&carpeta.join("con-error.json.gz"), &crudo); // para ver qué llegó distinto sin volver a pedirlo
    })?;
    base::guardar("negocio", "ultimo", &doc)?;
    if !corto {
        let tiendas: Vec<_> = lista(&doc, "tiendas")
            .iter()
            .map(|t| (texto(t, "id"), texto(t, "corto")))
            .collect();
        base::guardar(
            "negocio",
            "cambios",
            &cambios::sumar(&crudo["datos"], &hist, &tiendas, &ahora()),
        )?;
    }
    guardar_crudo(&archivo, &crudo)?;
    if let Err(e) = avisos::revisar(&doc) {
        base::anotar("error", &format!("avisos: {e}")); // los datos igual quedan guardados
    }
    if completo {
        let (nuevas, c, sin) =
            piezas::actualizar(&crudo["datos"], &base::leer("negocio", "piezas")?);
        t.costo += c;
        base::guardar("negocio", "piezas", &nuevas)?;
        sin.iter().for_each(|x| base::anotar("info", x));
    }
    let falta = if fallas.is_empty() {
        String::new()
    } else {
        format!(", {} consultas sin respuesta", fallas.len())
    };
    let que = if completo {
        "todo"
    } else if corto {
        "ventas"
    } else {
        "lo de hoy"
    };
    base::anotar(
        "negocio",
        &format!(
            "{que}: hoy USD {}, 7 días USD {}{falta} (costo equivalente USD {:.2})",
            n(&doc["hoy"], "ingresos"),
            n(&doc["periodos"]["7"]["total"], "ingresos"),
            t.costo
        ),
    );
    if consejos == Consejos::Pedir
        || (consejos == Consejos::SiToca
            && mios["consejos"] == true
            && toca(
                &texto(&base::leer("negocio", "consejos")?, "generado"),
                reloj,
            ))
    {
        let costo = pedir_consejos(&doc)?;
        base::anotar(
            "negocio",
            &format!("consejos nuevos (costo equivalente USD {costo:.2})"),
        );
    }
    Ok(())
}

/// Mientras el programa está prendido, actualiza solo cada tantos minutos si se eligió en Ajustes.
pub fn ciclo() -> ! {
    let mut ultima = Local::now().naive_local();
    loop {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let (a, ya) = (ajustes::leer(), Local::now().naive_local());
        let (cada, hora) = (n(&a, "cada_minutos") as i64, f64::from(ya.hour()));
        if lugares::es_ejemplo()
            || a["listo"] != true
            || cada == 0
            || hora < n(&a, "desde")
            || hora >= n(&a, "hasta")
            || ya - ultima < Duration::minutes(cada)
        {
            continue;
        }
        ultima = ya;
        let _ = actualizar(Consejos::SiToca, true); // si falla, el motivo queda en el registro
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dos_corridas_completas_por_dia() {
        let t = |s: &str| momento(s).unwrap();
        assert!(toca("", t("2026-12-25T08:00:00")));
        assert!(toca("2026-12-24T20:05:00", t("2026-12-25T08:00:01")));
        assert!(!toca("2026-12-25T08:03:00", t("2026-12-25T19:45:00")));
        assert!(toca("2026-12-25T19:23:00", t("2026-12-25T20:00:00")));
        assert!(!toca("2026-12-24T20:05:00", t("2026-12-25T07:00:00")));
    }
}
