//! La página va adentro del programa.
use crate::lugares;
use include_dir::{Dir, include_dir};
use std::borrow::Cow;

static WEB: Dir = include_dir!("$CARGO_MANIFEST_DIR/web");

pub fn leer(ruta: &str) -> Option<Cow<'static, [u8]>> {
    if let Some(d) = std::env::var_os("VENTAVIVA_WEB") {
        // para retocar la página sin volver a compilar
        return std::fs::read(std::path::Path::new(&d).join(ruta))
            .ok()
            .map(Cow::Owned);
    }
    WEB.get_file(ruta).map(|f| Cow::Borrowed(f.contents()))
}

/// Las imágenes y videos de los anuncios se bajan con el uso: están con los datos.
pub fn de_anuncio(nombre: &str) -> std::path::PathBuf {
    lugares::anuncios().join(nombre)
}

/// Para que el navegador no vuelva a bajar lo que no cambió.
pub fn huella(d: &[u8]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    d.hash(&mut h);
    h.finish()
}
