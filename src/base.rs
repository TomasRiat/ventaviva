//! Un SQLite con documentos JSON por colección.
use crate::lugares;
use crate::util::{Obj, Res, ahora};
use rusqlite::{Connection, ErrorCode, OptionalExtension, params};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

static UNO: Mutex<()> = Mutex::new(()); // quien lee, cambia y guarda lo hace de a uno

pub fn conectar() -> Res<Connection> {
    let archivo = lugares::base();
    if let Some(p) = archivo.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    abrir(&archivo).map_err(|e| format!("no se pudo abrir la base {}: {e}", archivo.display()))
}

/// La primera vez, varios la preparan a la par y SQLite no espera para pasar a WAL: se vuelve a probar.
fn abrir(archivo: &Path) -> rusqlite::Result<Connection> {
    let fin = Instant::now() + Duration::from_secs(10);
    loop {
        match preparar(archivo) {
            Err(e)
                if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && Instant::now() < fin =>
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            r => return r,
        }
    }
}

fn preparar(archivo: &Path) -> rusqlite::Result<Connection> {
    let c = Connection::open(archivo)?;
    c.busy_timeout(Duration::from_secs(30))?;
    c.pragma_update(None, "journal_mode", "WAL")?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS docs (col TEXT NOT NULL, id TEXT NOT NULL, data TEXT NOT NULL, version INTEGER NOT NULL DEFAULT 1, actualizado TEXT NOT NULL, PRIMARY KEY (col, id));
         CREATE TABLE IF NOT EXISTS registro (n INTEGER PRIMARY KEY AUTOINCREMENT, fecha TEXT NOT NULL, tipo TEXT NOT NULL, texto TEXT NOT NULL);",
    )?;
    Ok(c)
}

fn bien<T>(r: rusqlite::Result<T>) -> Res<T> {
    r.map_err(|e| format!("base: {e}"))
}

pub fn listar(col: &str) -> Res<Vec<Value>> {
    let c = conectar()?;
    let mut q = bien(c.prepare("SELECT id, data, version, actualizado FROM docs WHERE col=?"))?;
    let filas = bien(q.query_map([col], |f| {
        Ok((
            f.get::<_, String>(0)?,
            f.get::<_, String>(1)?,
            f.get::<_, i64>(2)?,
            f.get::<_, String>(3)?,
        ))
    }))?;
    let mut out = vec![];
    for f in filas {
        let (id, data, v, act) = bien(f)?;
        let mut o = Obj::new();
        o.insert("id".into(), json!(id));
        if let Ok(Value::Object(d)) = serde_json::from_str(&data) {
            o.extend(d);
        }
        o.insert("_v".into(), json!(v));
        o.insert("_act".into(), json!(act));
        out.push(Value::Object(o));
    }
    Ok(out)
}

/// El documento, o `Null` si no existe.
pub fn leer(col: &str, id: &str) -> Res<Value> {
    let c = conectar()?;
    let t: Option<String> = bien(
        c.query_row(
            "SELECT data FROM docs WHERE col=? AND id=?",
            [col, id],
            |f| f.get(0),
        )
        .optional(),
    )?;
    t.map_or(Ok(Value::Null), |t| {
        serde_json::from_str(&t).map_err(|e| format!("base: {col}/{id} está dañado: {e}"))
    })
}

/// Un solo campo, sin leer el documento entero.
pub fn campo(col: &str, id: &str, k: &str) -> Res<Value> {
    let c = conectar()?;
    let v: Option<Option<String>> = bien(
        c.query_row(
            "SELECT json_extract(data, '$.' || ?3) FROM docs WHERE col=?1 AND id=?2",
            [col, id, k],
            |f| f.get(0),
        )
        .optional(),
    )?;
    Ok(v.flatten().map_or(Value::Null, Value::String))
}

fn escribir(col: &str, id: &str, data: &Value) -> Res<Value> {
    let limpio: Obj = data
        .as_object()
        .ok_or("hace falta un objeto")?
        .iter()
        .filter(|(k, _)| !k.starts_with('_') && *k != "id")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let v = Value::Object(limpio);
    bien(conectar()?.execute(
        "INSERT INTO docs (col, id, data, version, actualizado) VALUES (?,?,?,1,?)
         ON CONFLICT(col, id) DO UPDATE SET data=excluded.data, version=version+1, actualizado=excluded.actualizado",
        params![col, id, v.to_string(), ahora()],
    ))?;
    Ok(v)
}

pub fn guardar(col: &str, id: &str, data: &Value) -> Res<Value> {
    let _g = UNO.lock().unwrap_or_else(|e| e.into_inner());
    escribir(col, id, data)
}

/// Mezcla superficial; las claves con punto («redes.instagram») cambian un subcampo.
pub fn mezclar(actual: &mut Value, cambios: &Obj) {
    if !actual.is_object() {
        *actual = json!({});
    }
    for (k, v) in cambios {
        let mut d = &mut *actual;
        for p in k.split('.') {
            if !d.is_object() {
                *d = json!({});
            }
            d = d.as_object_mut().unwrap().entry(p).or_insert(Value::Null);
        }
        *d = v.clone();
    }
}

pub fn actualizar(col: &str, id: &str, cambios: &Value) -> Res<Value> {
    let _g = UNO.lock().unwrap_or_else(|e| e.into_inner());
    let mut actual = leer(col, id)?;
    mezclar(
        &mut actual,
        cambios.as_object().ok_or("hace falta un objeto")?,
    );
    escribir(col, id, &actual)
}

pub fn agregar(col: &str, data: &Value) -> Res<String> {
    let c = conectar()?;
    let id: String = bien(c.query_row("SELECT lower(hex(randomblob(10)))", [], |f| f.get(0)))?;
    guardar(col, &id, data)?;
    Ok(id)
}

pub fn borrar(col: &str, id: &str) -> Res<()> {
    bien(conectar()?.execute("DELETE FROM docs WHERE col=? AND id=?", [col, id])).map(|_| ())
}

/// El registro nunca corta lo que se estaba haciendo.
pub fn anotar(tipo: &str, texto: &str) {
    if let Ok(c) = conectar() {
        let _ = c.execute(
            "INSERT INTO registro (fecha, tipo, texto) VALUES (?,?,?)",
            params![ahora(), tipo, texto],
        );
    }
}

pub fn registros(n: u32) -> Res<Vec<Value>> {
    let c = conectar()?;
    let mut q = bien(c.prepare("SELECT fecha, tipo, texto FROM registro ORDER BY n DESC LIMIT ?"))?;
    let filas = bien(q.query_map([n], |f| Ok(json!({"fecha": f.get::<_, String>(0)?, "tipo": f.get::<_, String>(1)?, "texto": f.get::<_, String>(2)?}))))?;
    filas.map(bien).collect()
}

/// Cambia cuando cambia algo: la página la mira para saber si tiene que volver a pedir.
pub fn firma() -> Res<String> {
    let c = conectar()?;
    let (n, ult): (i64, Option<String>) = bien(c.query_row(
        "SELECT COUNT(*), MAX(actualizado) FROM docs",
        [],
        |f| Ok((f.get(0)?, f.get(1)?)),
    ))?;
    let (reg, vers): (Option<i64>, Option<i64>) = bien(c.query_row(
        "SELECT (SELECT MAX(n) FROM registro), (SELECT SUM(version) FROM docs)",
        [],
        |f| Ok((f.get(0)?, f.get(1)?)),
    ))?;
    Ok(format!(
        "{n}-{}-{}-{}",
        ult.unwrap_or_default(),
        reg.unwrap_or(0),
        vers.unwrap_or(0)
    ))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn mezcla_subcampos() {
        let mut v = json!({"a": 1, "redes": {"ig": {"estado": "x"}, "fb": 2}});
        mezclar(
            &mut v,
            json!({"redes.ig": {"estado": "y"}, "b.c": 3})
                .as_object()
                .unwrap(),
        );
        assert_eq!(
            v,
            json!({"a": 1, "redes": {"ig": {"estado": "y"}, "fb": 2}, "b": {"c": 3}})
        );
    }

    #[test]
    fn se_crea_aunque_lleguen_todos_juntos() {
        for vuelta in 0..20 {
            let carpeta =
                std::env::temp_dir().join(format!("ventaviva-{}-{vuelta}", std::process::id()));
            std::fs::create_dir_all(&carpeta).unwrap();
            let archivo = carpeta.join("x.db");
            let errores: Vec<String> = std::thread::scope(|s| {
                let hilos: Vec<_> = (0..16)
                    .map(|_| s.spawn(|| abrir(&archivo).map(drop)))
                    .collect();
                hilos
                    .into_iter()
                    .filter_map(|h| h.join().unwrap().err().map(|e| e.to_string()))
                    .collect()
            });
            let _ = std::fs::remove_dir_all(&carpeta);
            assert!(errores.is_empty(), "vuelta {vuelta}: {errores:?}");
        }
    }
}
