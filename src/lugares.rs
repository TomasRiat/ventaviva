//! Dónde está cada cosa. Todo queda en esta PC, en %APPDATA%\Ventaviva; desinstalar el programa no lo borra.
//!
//! El modo de ejemplo usa su propia carpeta: los datos inventados nunca se mezclan con los de verdad.
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

pub const PUERTO: u16 = 3118;

fn var(k: &str) -> Option<PathBuf> {
    std::env::var_os(k)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn raiz() -> PathBuf {
    var("VENTAVIVA_DATOS").unwrap_or_else(|| {
        var("APPDATA")
            .unwrap_or_else(|| ".".into())
            .join("Ventaviva")
    })
}

fn marca() -> PathBuf {
    raiz().join("ver-ejemplo")
}

static EJEMPLO: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(marca().exists()));

pub fn es_ejemplo() -> bool {
    EJEMPLO.load(Ordering::Relaxed)
}

/// Para un proceso que queda abierto mientras el programa entra o sale del ejemplo.
pub fn releer_ejemplo() {
    EJEMPLO.store(marca().exists(), Ordering::Relaxed);
}

/// recordar: para que la próxima vez se abra igual.
pub fn poner_ejemplo(si: bool, recordar: bool) {
    if recordar {
        let _ = if si {
            std::fs::create_dir_all(raiz()).and_then(|()| std::fs::write(marca(), ""))
        } else {
            std::fs::remove_file(marca())
        };
    }
    EJEMPLO.store(si, Ordering::Relaxed);
}

/// Base, respuestas de cada día, claves e imágenes de anuncios.
pub fn datos() -> PathBuf {
    raiz().join(if es_ejemplo() { "ejemplo" } else { "datos" })
}

pub fn base() -> PathBuf {
    datos().join("ventaviva.db")
}

pub fn crudo() -> PathBuf {
    datos().join("crudo")
}

pub fn anuncios() -> PathBuf {
    datos().join("anuncios")
}

/// Carpeta vacía donde corre Claude: así no carga instrucciones de otros proyectos.
pub fn claude() -> PathBuf {
    var("LOCALAPPDATA")
        .map_or_else(raiz, |l| l.join("Ventaviva"))
        .join("claude")
}

pub fn puerto() -> u16 {
    std::env::var("VENTAVIVA_PUERTO")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(PUERTO)
}
