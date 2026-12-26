//! El panel en http://localhost:3118. Lo usan la ventana del programa y cualquier navegador de esta PC.
use crate::negocio::{self, Consejos};
use crate::util::*;
use crate::{ajustes, avisos, base, cambios, ganancia, lugares, web};
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use tower::ServiceExt;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeFile;

const COLECCIONES: [&str; 4] = ["tareas", "ideas", "notas", "config"];

struct Error(StatusCode, String);

/// Pedido: lo puede arreglar quien usa el panel. Interno: no.
enum Fallo {
    Pedido(String),
    Interno(String),
}

impl From<String> for Fallo {
    fn from(e: String) -> Self {
        Fallo::Interno(e)
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"detail": self.1}))).into_response()
    }
}

impl From<String> for Error {
    fn from(e: String) -> Self {
        Error(StatusCode::INTERNAL_SERVER_ERROR, e)
    }
}

impl From<Fallo> for Error {
    fn from(f: Fallo) -> Self {
        match f {
            Fallo::Pedido(e) => Error(StatusCode::BAD_REQUEST, e),
            Fallo::Interno(e) => e.into(),
        }
    }
}

type Resp = Result<Json<Value>, Error>;

/// La base y los archivos se leen aparte, para no frenar el resto.
async fn aparte<T: Send + 'static, E: Into<Error> + Send + 'static>(
    f: impl FnOnce() -> Result<T, E> + Send + 'static,
) -> Result<T, Error> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| {
            Error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("algo falló adentro: {e}"),
            )
        })?
        .map_err(Into::into)
}

async fn json_de(f: impl FnOnce() -> Res<Value> + Send + 'static) -> Resp {
    aparte(f).await.map(Json)
}

fn col(c: String) -> Result<String, Error> {
    if COLECCIONES.contains(&c.as_str()) {
        Ok(c)
    } else {
        Err(Error(
            StatusCode::NOT_FOUND,
            format!("colección desconocida: {c}"),
        ))
    }
}

fn objeto(b: &[u8]) -> Result<Value, Error> {
    let v: Value = if b.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(b).unwrap_or(Value::Null)
    };
    if v.is_object() {
        Ok(v)
    } else {
        Err(Error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "hace falta un objeto JSON".into(),
        ))
    }
}

// ------------------------------------------------------------------ documentos (tareas, ideas, notas…)

async fn listar(Path(c): Path<String>) -> Resp {
    let c = col(c)?;
    json_de(move || base::listar(&c).map(Value::Array)).await
}

async fn agregar(Path(c): Path<String>, b: axum::body::Bytes) -> Resp {
    let (c, d) = (col(c)?, objeto(&b)?);
    json_de(move || Ok(json!({"id": base::agregar(&c, &d)?}))).await
}

async fn leer(Path((c, id)): Path<(String, String)>) -> Resp {
    let c = col(c)?;
    json_de(move || base::leer(&c, &id).map(|d| json!({"exists": !d.is_null(), "data": d}))).await
}

async fn poner(Path((c, id)): Path<(String, String)>, b: axum::body::Bytes) -> Resp {
    let (c, d) = (col(c)?, objeto(&b)?);
    json_de(move || base::guardar(&c, &id, &d)).await
}

async fn cambiar(Path((c, id)): Path<(String, String)>, b: axum::body::Bytes) -> Resp {
    let (c, d) = (col(c)?, objeto(&b)?);
    json_de(move || base::actualizar(&c, &id, &d)).await
}

async fn borrar(Path((c, id)): Path<(String, String)>) -> Resp {
    let c = col(c)?;
    json_de(move || base::borrar(&c, &id).map(|()| json!({"ok": true}))).await
}

// ------------------------------------------------------------------ ajustes y conexiones

async fn guardar_ajustes(b: axum::body::Bytes) -> Resp {
    let d = objeto(&b)?;
    aparte(move || ajustes::guardar(&d).map_err(Fallo::Pedido))
        .await
        .map(Json)
}

async fn cuentas() -> Resp {
    aparte(|| ajustes::cuentas().map_err(Fallo::Pedido))
        .await
        .map(Json)
}

/// Entra o sale de los datos inventados.
async fn ver_ejemplo(b: axum::body::Bytes) -> Resp {
    let si = objeto(&b)?["activo"] == true;
    aparte(move || -> Result<Value, Fallo> {
        if negocio::corriendo() {
            return Err(Fallo::Pedido(
                "Hay una actualización en curso. Esperá a que termine.".into(),
            ));
        }
        lugares::poner_ejemplo(si, true);
        if si {
            negocio::actualizar(Consejos::No, false)?;
        }
        Ok(json!({"ejemplo": si}))
    })
    .await
    .map(Json)
}

/// Letras, números, guiones y puntos: nunca una ruta, ni de esta PC ni de otra.
fn nombre_simple(n: &str) -> bool {
    !n.starts_with('.')
        && n.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

async fn anuncio(Path(nombre): Path<String>, q: Request) -> Response {
    if !nombre_simple(&nombre) {
        return StatusCode::NOT_FOUND.into_response();
    }
    if lugares::es_ejemplo() {
        return web::leer(&format!("ejemplo/{nombre}")).map_or_else(
            || StatusCode::NOT_FOUND.into_response(),
            |d| ([(header::CONTENT_TYPE, "image/jpeg")], d.into_owned()).into_response(),
        );
    }
    let mut r = match ServeFile::new(lugares::anuncios().join(nombre))
        .oneshot(q)
        .await
    {
        Ok(r) => r.into_response(),
        Err(e) => match e {},
    };
    r.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-cache"),
    );
    r
}

// ------------------------------------------------------------------ negocio (ventas, anuncios y consejos)

/// Estado liviano: la página lo consulta seguido y pide los datos solo si cambiaron.
fn estado_negocio() -> Res<Value> {
    let reg = base::registros(80)?.into_iter().find(|r| {
        r["tipo"] == "negocio"
            || (r["tipo"] == "error" && texto(r, "texto").starts_with("negocio:"))
    });
    let [generado, consejos] = [
        base::campo("negocio", "ultimo", "generado")?,
        base::campo("negocio", "consejos", "generado")?,
    ];
    Ok(
        json!({"generado": generado, "consejos": consejos, "corriendo": negocio::corriendo(), "error": reg.filter(|r| r["tipo"] == "error"), "ejemplo": lugares::es_ejemplo(), "listo": ajustes::leer()["listo"]}),
    )
}

pub fn datos_negocio() -> Res<Value> {
    let (mut d, consejos) = (
        base::leer("negocio", "ultimo")?,
        base::leer("negocio", "consejos")?,
    );
    if d.get("periodos").is_none() {
        return Ok(json!({"datos": null, "consejos": consejos}));
    }
    let grupos = cambios::grupos(
        &d,
        &base::leer("negocio", "cambios")?["lista"],
        &base::listar("notas")?,
    );
    let g = ganancia::calcular(&d, &base::leer("config", "costos")?);
    let piezas = base::leer("negocio", "piezas")?;
    let o = d.as_object_mut().ok_or("datos dañados")?;
    o.insert("cambios".into(), grupos.into());
    o.insert("ganancia".into(), g);
    o.insert(
        "piezas".into(),
        if piezas.is_null() { json!({}) } else { piezas },
    );
    o.insert("ajustes".into(), ajustes::leer());
    o.shift_remove("campana_dia");
    Ok(json!({"datos": d, "consejos": consejos}))
}

async fn actualizar_negocio(b: axum::body::Bytes) -> Resp {
    let c = if objeto(&b)?["consejos"] == true {
        Consejos::Pedir
    } else {
        Consejos::SiToca
    };
    if !negocio::corriendo() {
        std::thread::spawn(move || negocio::actualizar(c, false)); // si falla, el motivo queda anotado en el registro
        tokio::time::sleep(std::time::Duration::from_millis(500)).await; // para que la página ya lo vea corriendo
    }
    Ok(Json(json!({"corriendo": true})))
}

fn estado_avisos() -> Res<Value> {
    let t = avisos::telegram();
    let conectado = match texto(&t, "nombre") {
        s if s.is_empty() => json!(t.is_object()),
        s => json!(s),
    };
    Ok(
        json!({"ajustes": avisos::ajustes(), "ultimos": lista(&base::leer("negocio", "avisos")?, "ultimos"), "telegram": conectado}),
    )
}

async fn accion_avisos(Path(que): Path<String>, b: axum::body::Bytes) -> Resp {
    let d = objeto(&b)?;
    let r = aparte(move || -> Result<Value, Fallo> {
        let mut llego = None;
        match que.as_str() {
            "ajustes" => {
                let mut a = avisos::ajustes();
                let validos = avisos::por_defecto();
                a.as_object_mut().unwrap().extend(
                    d.as_object()
                        .unwrap()
                        .iter()
                        .filter(|(k, _)| validos.get(k).is_some())
                        .map(|(k, v)| (k.clone(), v.clone())),
                );
                base::guardar("config", "avisos", &a)?;
            }
            "probar" => {
                llego = Some(avisos::enviar(
                    "Aviso de prueba",
                    "Así se van a ver los avisos del panel.",
                ))
            }
            "telegram" => avisos::conectar_telegram(&texto(&d, "token")).map_err(Fallo::Pedido)?,
            "telegram-quitar" => avisos::quitar_telegram(),
            _ => return Err(Fallo::Pedido("acción desconocida".into())),
        }
        let mut e = estado_avisos()?;
        if let Some(l) = llego {
            e["llego"] = json!(l);
        }
        Ok(e)
    });
    r.await.map(Json)
}

// ------------------------------------------------------------------ página

async fn pagina(h: HeaderMap, q: Request) -> Response {
    let ruta = percent_encoding::percent_decode_str(q.uri().path().trim_start_matches('/'))
        .decode_utf8_lossy()
        .into_owned();
    let ruta = if ruta.is_empty() {
        "index.html".into()
    } else {
        ruta
    };
    if !ruta.split('/').all(nombre_simple) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(datos) = web::leer(&ruta) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let marca = format!("\"{:x}\"", web::huella(&datos));
    if h.get(header::IF_NONE_MATCH)
        .is_some_and(|m| m.as_bytes() == marca.as_bytes())
    {
        return StatusCode::NOT_MODIFIED.into_response();
    }
    let tipo = mime_guess::from_path(&ruta).first_or_octet_stream();
    let tipo = if tipo.type_() == "text" || tipo.subtype() == "javascript" {
        format!("{tipo}; charset=utf-8")
    } else {
        tipo.to_string()
    };
    (
        [
            (header::CONTENT_TYPE, tipo),
            (header::CACHE_CONTROL, "no-cache".into()),
            (header::ETAG, marca),
        ],
        datos.into_owned(),
    )
        .into_response()
}

/// Solo atiende al propio panel. Otra página abierta en el navegador no puede leerlo ni hacerle pedidos, aunque
/// también sea de esta PC.
fn permitido(h: &HeaderMap, ruta: &str) -> bool {
    let dato = |k: &str| h.get(k).map(|v| v.to_str().unwrap_or("?"));
    let Some(host) = dato("host") else {
        return false;
    };
    let (nombre, puerto) = host.split_once(':').unwrap_or((host, "80"));
    ["localhost", "127.0.0.1"].contains(&nombre)
        && puerto.bytes().all(|c| c.is_ascii_digit())
        && dato("origin").is_none_or(|o| o == format!("http://{host}"))
        // los navegadores dicen desde dónde sale el pedido; a la página en sí se puede llegar por un enlace
        && (ruta == "/" || dato("sec-fetch-site").is_none_or(|s| s == "same-origin" || s == "none"))
}

async fn solo_local(h: HeaderMap, q: Request, sigue: Next) -> Response {
    let mut r = if permitido(&h, q.uri().path()) {
        sigue.run(q).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    };
    for (k, v) in [
        (
            "content-security-policy",
            "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        ),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "no-referrer"),
        ("cross-origin-resource-policy", "same-origin"),
    ] {
        r.headers_mut()
            .insert(k, header::HeaderValue::from_static(v));
    }
    r
}

pub fn rutas() -> Router {
    Router::new()
        .route("/api/col/{col}", get(listar).post(agregar))
        .route(
            "/api/doc/{col}/{id}",
            get(leer).put(poner).patch(cambiar).delete(borrar),
        )
        .route(
            "/api/cambios",
            get(|| json_de(|| Ok(json!({"firma": base::firma()?})))),
        )
        .route(
            "/api/ajustes",
            get(|| json_de(|| Ok(ajustes::leer()))).post(guardar_ajustes),
        )
        .route(
            "/api/conexiones",
            get(|| json_de(|| Ok(ajustes::conexiones()))),
        )
        .route("/api/cuentas", post(cuentas))
        .route("/api/ejemplo", post(ver_ejemplo))
        .route("/api/negocio", get(|| json_de(estado_negocio)))
        .route("/api/negocio/datos", get(|| json_de(datos_negocio)))
        .route("/api/negocio/actualizar", post(actualizar_negocio))
        .route("/api/avisos", get(|| json_de(estado_avisos)))
        .route("/api/avisos/{accion}", post(accion_avisos))
        .route("/anuncios/{archivo}", get(anuncio))
        .fallback(get(pagina))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(solo_local))
}

/// Toma el puerto. Falla si ya lo usa otro programa.
pub fn tomar() -> Res<std::net::TcpListener> {
    let p = lugares::puerto();
    let l = std::net::TcpListener::bind(("127.0.0.1", p))
        .map_err(|e| format!("no se pudo usar el puerto {p}: {e}"))?;
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(l)
}

pub fn atender(l: std::net::TcpListener) -> Res<()> {
    let r = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    r.block_on(async { axum::serve(tokio::net::TcpListener::from_std(l)?, rutas()).await })
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pide(ruta: &str, cabeceras: &[(&str, &str)]) -> bool {
        let mut h = HeaderMap::new();
        for (k, v) in cabeceras {
            h.insert(
                header::HeaderName::from_bytes(k.as_bytes()).unwrap(),
                v.parse().unwrap(),
            );
        }
        permitido(&h, ruta)
    }

    #[test]
    fn solo_responde_al_propio_panel() {
        let aca = ("host", "localhost:3118");
        assert!(pide("/", &[aca]));
        assert!(pide(
            "/api/negocio",
            &[
                aca,
                ("origin", "http://localhost:3118"),
                ("sec-fetch-site", "same-origin")
            ]
        ));
        assert!(pide("/", &[aca, ("sec-fetch-site", "cross-site")]));
        assert!(!pide("/", &[]));
        assert!(!pide("/", &[("host", "ajena.example:3118")]));
        assert!(!pide("/", &[("host", "localhost.ajena.example")]));
        for otra in [
            "https://ajena.example",
            "http://localhost:5173",
            "http://localhost.ajena.example",
            "null",
        ] {
            assert!(!pide("/api/ajustes", &[aca, ("origin", otra)]), "{otra}");
        }
        assert!(!pide(
            "/anuncios/x.jpg",
            &[aca, ("sec-fetch-site", "cross-site")]
        ));
        assert!(!pide(
            "/api/conexiones",
            &[aca, ("sec-fetch-site", "same-site")]
        ));
    }

    #[test]
    fn no_sale_de_su_carpeta() {
        assert!(nombre_simple("p-video-1.jpg"));
        for malo in [
            "..",
            "../x",
            "..\\x",
            "\\\\otra-pc\\x",
            "C:\\x",
            "/x",
            ".oculto",
            "a b",
        ] {
            assert!(!nombre_simple(malo), "{malo}");
        }
    }
}
