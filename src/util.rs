//! Lectura cómoda de JSON y las mismas cuentas en todo el programa.
use chrono::{Datelike, Duration, Local, NaiveDate};
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

pub type Obj = Map<String, Value>;
pub type Res<T> = Result<T, String>;

pub static NADA: Value = Value::Null;

/// Lista de un campo, o vacía si no vino.
pub fn lista<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

pub fn texto(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(x) => x.to_string(),
    }
}

/// Los primeros `n` caracteres.
pub fn corte(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Meta e Impultienda mandan los números como 12.5, "12,5", "1,234.5", "3 %" o {"value": …}.
pub fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Object(o)) => num(o.get("value")),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => {
            let s = s.replace('%', "");
            let s = if s.contains(',') && !s.contains('.') {
                s.replace(',', ".")
            } else {
                s.replace(',', "")
            };
            s.trim().parse().unwrap_or(0.0)
        }
        _ => 0.0,
    }
}

pub fn n(v: &Value, k: &str) -> f64 {
    num(v.get(k))
}

/// Redondeo exacto; los empates van al par.
pub fn redondo(x: f64, dec: u32) -> f64 {
    let doble = x * f64::from(2u32.pow(dec + 1));
    if doble.fract() == 0.0 && doble.abs() < 1e15 {
        let k = 10f64.powi(dec as i32);
        return (x * k).round_ties_even() / k;
    }
    format!("{x:.*}", dec as usize).parse().unwrap_or(x)
}

pub fn r2(x: f64) -> f64 {
    redondo(x, 2)
}

/// a / b · k con dos decimales; sin dato si b es cero.
pub fn div(a: f64, b: f64, k: f64) -> Option<f64> {
    (b != 0.0).then(|| r2(a / b * k))
}

/// Suma compensada (Neumaier): no junta errores de centavos.
pub fn suma(xs: impl IntoIterator<Item = f64>) -> f64 {
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for x in xs {
        let t = s + x;
        c += if s.abs() >= x.abs() {
            (s - t) + x
        } else {
            (x - t) + s
        };
        s = t;
    }
    if c.is_finite() { s + c } else { s }
}

/// Los enteros se guardan sin «.0».
pub fn numero(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 9e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

pub fn opc(x: Option<f64>) -> Value {
    x.map_or(Value::Null, numero)
}

/// 1234.5 → «1.234,50»
pub fn miles(v: f64, dec: usize) -> String {
    let s = format!("{:.*}", dec, redondo(v.abs(), dec as u32));
    let (e, d) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = String::new();
    for (i, c) in e.chars().enumerate() {
        if i > 0 && (e.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if dec > 0 {
        out.push(',');
        out.push_str(d);
    }
    out
}

pub fn us(v: f64, dec: usize) -> String {
    format!("{}US$ {}", if v < 0.0 { "−" } else { "" }, miles(v, dec))
}

pub fn ahora() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn dia(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.get(..10)?, "%Y-%m-%d").ok()
}

pub fn menos(d: NaiveDate, dias: i64) -> NaiveDate {
    d - Duration::days(dias)
}

pub fn iso(d: NaiveDate) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

/// Un programa sin ventana negra.
pub fn programa(exe: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

/// Busca un programa en el PATH.
pub fn cual(nombre: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|d| d.join(nombre))
        .find(|p| p.is_file())
}

/// Todos los archivos con esa extensión, sin entrar en las carpetas salteadas.
pub fn recorrer(raiz: &Path, ext: &str, saltear: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(dir) = std::fs::read_dir(raiz) else {
        return;
    };
    for e in dir.flatten() {
        let (p, nombre) = (e.path(), e.file_name().to_string_lossy().to_string());
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if !saltear.contains(&nombre.as_str()) {
                recorrer(&p, ext, saltear, out);
            }
        } else if !nombre.starts_with('.')
            && p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext))
        {
            out.push(p);
        }
    }
}

/// El nombre para mostrar de una forma de cobro. Las que no conoce quedan como vienen.
pub fn forma_de_cobro(id: &str) -> &str {
    match id {
        "mercadopago" => "Mercado Pago",
        "impulpay" => "Impul Pay",
        "paypal" => "PayPal",
        "stripe" => "Stripe",
        "transfer" | "transferencia" => "Transferencia",
        "card" => "Tarjeta",
        otro => otro,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn redondea_los_empates_al_par() {
        assert_eq!(redondo(0.125, 2), 0.12);
        assert_eq!(redondo(0.375, 2), 0.38);
        assert_eq!(redondo(2.675, 2), 2.67);
        assert_eq!(redondo(-0.125, 2), -0.12);
        assert_eq!(redondo(2.5, 0), 2.0);
        assert_eq!(redondo(0.25, 1), 0.2);
        assert_eq!(redondo(1758.4, 2), 1758.4);
    }

    #[test]
    fn lee_numeros_de_cualquier_forma() {
        for (v, x) in [
            (json!("1,234.5"), 1234.5),
            (json!("12,5"), 12.5),
            (json!({"value": "3 %"}), 3.0),
            (json!(null), 0.0),
            (json!("x"), 0.0),
        ] {
            assert_eq!(num(Some(&v)), x);
        }
        assert_eq!(suma([0.1; 10]), 1.0);
    }

    #[test]
    fn escribe_la_plata() {
        assert_eq!(us(1234567.891, 2), "US$ 1.234.567,89");
        assert_eq!(us(-23.0, 0), "−US$ 23");
    }
}
