//! Imagen y video de cada anuncio. La misma pieza se publica en varios países: se junta por nombre y se prepara una sola vez.
use crate::recolectar::{self as r, META};
use crate::util::*;
use crate::{ajustes, calcular, lugares, red, web};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

const RUIDO: [&str; 16] = [
    "anuncio", "test", "ar", "br", "en", "latam", "co", "cl", "mx", "es", "video", "videos", "de",
    "del", "la", "el",
];

static LIMPIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9]+").unwrap());
static COLA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(-(ar|mx|co|cl|pe|ec|uy|py|bo|es|latam|(copia|copy)(-\d+)?))+$").unwrap()
});

/// Nombre del anuncio → clave de la pieza, sin el país ni «copia». También es el nombre del archivo de la imagen.
pub fn pieza(nombre: &str) -> String {
    let n = calcular::raso(nombre);
    let n = LIMPIO.replace_all(&n, "-");
    format!("p-{}", corte(&COLA.replace(n.trim_matches('-'), ""), 80))
}

/// Según las reglas de Ajustes; si ninguna coincide, si es video o imagen.
pub fn estilo(nombre: &str, video: bool, reglas: &[(String, String)]) -> String {
    let n = nombre.to_lowercase();
    reglas.iter().find(|r| n.contains(&r.0)).map_or_else(
        || if video { "Video" } else { "Imagen" }.into(),
        |r| r.1.clone(),
    )
}

fn palabras(s: &str) -> BTreeSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|x| !x.is_empty())
        .map(Into::into)
        .collect()
}

/// Los videos de la carpeta elegida en Ajustes. Meta no siempre entrega el de los anuncios: se busca el original.
struct Originales {
    todos: Vec<(PathBuf, BTreeSet<String>)>,
    dura: Mutex<HashMap<PathBuf, f64>>,
}

impl Originales {
    fn buscar() -> Self {
        let (mut v, carpeta) = (vec![], texto(&ajustes::leer(), "videos"));
        if !carpeta.is_empty() {
            recorrer(Path::new(&carpeta), "mp4", &["node_modules"], &mut v);
        }
        let todos = v
            .into_iter()
            .map(|p| {
                let w = palabras(&p.file_stem().unwrap_or_default().to_string_lossy());
                (p, w)
            })
            .collect();
        Originales {
            todos,
            dura: Mutex::default(),
        }
    }

    fn dura(&self, p: &Path) -> f64 {
        if let Some(d) = self.dura.lock().unwrap().get(p) {
            return *d;
        }
        let d = programa("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(p)
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
            .unwrap_or(0.0);
        self.dura.lock().unwrap().insert(p.into(), d);
        d
    }

    /// Por nombre, y tiene que durar lo mismo.
    fn por_nombre(&self, nombre: &str, segundos: f64) -> Option<PathBuf> {
        let n = palabras(nombre);
        let clave: BTreeSet<_> = n
            .iter()
            .filter(|x| !RUIDO.contains(&x.as_str()))
            .cloned()
            .collect();
        let mut con: Vec<_> = self
            .todos
            .iter()
            .map(|(p, w)| (clave.intersection(w).count(), n.intersection(w).count(), p))
            .filter(|x| x.0 >= 2)
            .collect();
        con.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)).then_with(|| a.2.cmp(b.2)));
        con.into_iter()
            .take(40)
            .find(|x| (self.dura(x.2) - segundos).abs() < 0.25)
            .map(|x| x.2.clone())
    }

    /// Cuando el nombre no alcanza: dura exactamente lo mismo y la miniatura de Meta es uno de sus cuadros.
    fn por_cuadro(&self, imagen: &Path, segundos: f64) -> Option<PathBuf> {
        en_tandas(4, self.todos.iter().map(|x| &x.0).collect(), |p| {
            self.dura(p);
        });
        let mini = grises(imagen, None).into_iter().next()?;
        let lejos = |c: &Vec<u8>| {
            mini.iter()
                .zip(c)
                .map(|(a, b)| f64::from(a.abs_diff(*b)))
                .sum::<f64>()
                / 1296.0
        };
        self.todos
            .iter()
            .filter(|(p, _)| (self.dura(p) - segundos).abs() < 0.03)
            .map(|(p, _)| {
                (
                    grises(p, Some("fps=2"))
                        .iter()
                        .map(lejos)
                        .fold(99.0, f64::min),
                    p,
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)))
            .filter(|x| x.0 < 8.0)
            .map(|x| x.1.clone())
    }
}

/// Cuadros de 27 × 48 en grises.
fn grises(p: &Path, filtro: Option<&str>) -> Vec<Vec<u8>> {
    let vf = filtro.map_or("scale=27:48".into(), |f| format!("{f},scale=27:48"));
    let o = programa("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(p)
        .args(["-vf", &vf, "-pix_fmt", "gray", "-f", "rawvideo", "-"])
        .output();
    o.map(|o| {
        o.stdout
            .as_chunks::<1296>()
            .0
            .iter()
            .map(|c| c.to_vec())
            .collect()
    })
    .unwrap_or_default()
}

/// Reparte el trabajo en `k` hilos.
fn en_tandas<T: Send, F: Fn(T) + Sync>(k: usize, xs: Vec<T>, f: F) {
    let cola = Mutex::new(xs.into_iter());
    std::thread::scope(|s| {
        for _ in 0..k {
            s.spawn(|| {
                loop {
                    let Some(x) = cola.lock().unwrap().next() else {
                        break;
                    };
                    f(x);
                }
            });
        }
    });
}

fn ff(args: &[&str], entrada: &Path, salida: &Path, antes: &[&str]) {
    let _ = programa("ffmpeg")
        .args(["-v", "error", "-y"])
        .args(antes)
        .arg("-i")
        .arg(entrada)
        .args(args)
        .arg(salida)
        .output();
}

/// video: archivo de la PC o dirección de Meta. imagen: dirección de Meta (vencen, por eso se bajan).
fn preparar(
    clave: &str,
    nombre: &str,
    de_meta: &str,
    imagen: &str,
    segundos: f64,
    todos: &Originales,
) -> bool {
    let de = |ext: &str| web::de_anuncio(&format!("{clave}.{ext}"));
    let (crudo, mp4, jpg) = (de("tmp"), de("mp4"), de("jpg"));
    let bajar = |url: &str| !url.is_empty() && red::bajar(url, &crudo).is_ok();
    if cual("ffmpeg.exe").is_none() {
        // sin ffmpeg se guardan tal como llegan
        for (url, destino) in [(de_meta, &mp4), (imagen, &jpg)] {
            if bajar(url) {
                let _ = std::fs::rename(&crudo, destino);
            }
        }
        let _ = std::fs::remove_file(&crudo);
        return jpg.exists();
    }
    let mut video = if !de_meta.is_empty() && bajar(de_meta) {
        Some(crudo.clone())
    } else if segundos > 0.0 {
        todos.por_nombre(nombre, segundos)
    } else {
        None
    };
    if video.is_none() && segundos > 0.0 && bajar(imagen) {
        video = todos.por_cuadro(&crudo, segundos);
    }
    if let Some(v) = video {
        ff(
            &[
                "-vf",
                "scale=480:-2",
                "-r",
                "30",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "30",
                "-c:a",
                "aac",
                "-b:a",
                "64k",
                "-movflags",
                "+faststart",
                "-threads",
                "4",
            ],
            &v,
            &mp4,
            &[],
        );
        ff(
            &["-frames:v", "1", "-q:v", "4"],
            &mp4,
            &jpg,
            &["-ss", "2.5"],
        );
    }
    if !jpg.exists() && bajar(imagen) {
        ff(
            &["-vf", "scale='min(600,iw)':-2", "-q:v", "4"],
            &crudo,
            &jpg,
            &[],
        );
    }
    let _ = std::fs::remove_file(&crudo);
    jpg.exists()
}

/// Un campo directo o el primero de una lista de asset_feed_spec.
fn de_pieza(x: &Value, directo: &str, spec: &Value, listado: &str, campo: &str) -> String {
    let t = texto(x, directo);
    if !t.is_empty() {
        t
    } else {
        lista(spec, listado)
            .iter()
            .map(|i| texto(i, campo))
            .find(|t| !t.is_empty())
            .unwrap_or_default()
    }
}

/// guardadas: documento negocio/piezas. Prepara solo lo que falta. Devuelve (documento, costo, avisos).
pub fn actualizar(datos: &Value, guardadas: &Value) -> (Value, f64, Vec<String>) {
    let mut nuevas = if guardadas.is_object() {
        guardadas.clone()
    } else {
        json!({})
    };
    let _ = std::fs::create_dir_all(lugares::anuncios());
    let mut mejor: HashMap<String, (String, f64, String)> = HashMap::new(); // de cada pieza, el anuncio que más gastó
    for x in ["30", "7"]
        .iter()
        .flat_map(|n| lista(&datos[format!("anuncios_{n}")], "ad_entities"))
    {
        let (nombre, c, g) = (
            texto(x, "name"),
            texto(x, "creative_id"),
            n(x, "amount_spent"),
        );
        let k = pieza(&nombre);
        if !c.is_empty() && mejor.get(&k).is_none_or(|m| g > m.1) {
            mejor.insert(k, (c, g, nombre));
        }
    }
    let falta: Vec<(String, (String, f64, String))> = mejor
        .into_iter()
        .filter(|(k, _)| nuevas.get(k).is_none() || !web::de_anuncio(&format!("{k}.jpg")).exists())
        .collect();
    if falta.is_empty() {
        return (nuevas, 0.0, vec![]);
    }
    let cuenta = texto(&ajustes::leer(), "cuenta_meta");
    let pedido = |h: &str, mas: Value| {
        let mut a =
            json!({"advertiser_job": "report_measure_or_look_up", "scheduled_task_run": true});
        a.as_object_mut()
            .unwrap()
            .extend(mas.as_object().unwrap().clone());
        (format!("{META}{h}"), a)
    };
    let ids: Vec<&String> = falta.iter().map(|f| &f.1.0).collect();
    let p: r::Pedidos = ids.chunks(50).enumerate().map(|(i, c)| (format!("c{i}"), pedido("get_creatives", json!({"creative_ids": c, "fields": ["id", "title", "body", "video_id", "image_hash", "thumbnail_url", "asset_feed_spec"]})))).collect();
    let (d, _, costo) = r::pedir(&p, 1, 3, 8);
    let mut cr: HashMap<String, [String; 5]> = HashMap::new(); // título, texto, video, hash, miniatura
    for x in d.values().flat_map(|v| lista(v, "ad_creatives")) {
        let s = match &x["asset_feed_spec"] {
            Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
            s => s.clone(),
        };
        cr.insert(
            texto(x, "id"),
            [
                de_pieza(x, "title", &s, "titles", "text"),
                de_pieza(x, "body", &s, "bodies", "text"),
                de_pieza(x, "video_id", &s, "videos", "video_id"),
                de_pieza(x, "image_hash", &s, "images", "hash"),
                texto(x, "thumbnail_url"),
            ],
        );
    }
    let vs: BTreeSet<&String> = cr
        .values()
        .map(|x| &x[2])
        .filter(|v| !v.is_empty())
        .collect();
    let hs: BTreeSet<&String> = cr
        .values()
        .filter(|x| x[2].is_empty() && !x[3].is_empty())
        .map(|x| &x[3])
        .collect();
    let (vs, hs): (Vec<_>, Vec<_>) = (vs.into_iter().collect(), hs.into_iter().collect());
    let mut p: r::Pedidos = vs.chunks(25).enumerate().map(|(i, c)| (format!("v{i}"), pedido("get_ad_videos", json!({"ad_account_id": cuenta, "video_ids": c, "fields": ["id", "picture", "download_hd_url", "length"]})))).collect();
    p.extend(hs.chunks(50).enumerate().map(|(i, c)| {
        (
            format!("h{i}"),
            pedido(
                "get_ad_images",
                json!({"ad_account_id": cuenta, "hashes": c, "fields": ["hash", "url"]}),
            ),
        )
    }));
    let (d2, _, c2) = if p.is_empty() {
        Default::default()
    } else {
        r::pedir(&p, 1, 3, 8)
    };
    let videos: HashMap<String, &Value> = d2
        .values()
        .flat_map(|v| lista(v, "ad_videos"))
        .map(|v| (texto(v, "id"), v))
        .collect();
    let imagenes: HashMap<String, String> = d2
        .values()
        .flat_map(|v| {
            if v.get("ad_images").is_some() {
                lista(v, "ad_images")
            } else {
                lista(v, "images")
            }
        })
        .map(|i| (texto(i, "hash"), texto(i, "url")))
        .collect();
    let todos = if videos.is_empty() {
        Originales {
            todos: vec![],
            dura: Mutex::default(),
        }
    } else {
        Originales::buscar()
    };
    let hechas = Mutex::new((vec![], vec![]));
    en_tandas(3, falta, |(k, (creativo, _, nombre))| {
        let vacio: [String; 5] = Default::default();
        let x = cr.get(&creativo).unwrap_or(&vacio);
        let v = videos.get(&x[2]).copied().unwrap_or(&NADA);
        let imagen = [
            texto(v, "picture"),
            imagenes.get(&x[3]).cloned().unwrap_or_default(),
            x[4].clone(),
        ]
        .into_iter()
        .find(|u| !u.is_empty())
        .unwrap_or_default();
        let ok = preparar(
            &k,
            &nombre,
            &texto(v, "download_hd_url"),
            &imagen,
            n(v, "length"),
            &todos,
        );
        let mut h = hechas.lock().unwrap();
        if ok {
            let doc = json!({"titulo": x[0], "texto": x[1], "video": web::de_anuncio(&format!("{k}.mp4")).exists(), "segundos": v["length"]});
            h.0.push((k, doc));
        } else {
            h.1.push(k);
        }
    });
    let (hechas, sin) = hechas.into_inner().unwrap();
    for (k, v) in hechas {
        nuevas[k] = v;
    }
    let avisos = if sin.is_empty() {
        vec![]
    } else {
        vec![format!(
            "Faltó la imagen de {} anuncios: {}",
            sin.len(),
            sin.iter().take(5).cloned().collect::<Vec<_>>().join(", ")
        )]
    };
    (nuevas, costo + c2, avisos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn junta_la_misma_pieza() {
        for (n, k) in [
            ("Video balcón AR", "p-video-balcon"),
            ("video_balcon-mx", "p-video-balcon"),
            ("Video balcón - Copia 2", "p-video-balcon"),
            ("Video 2", "p-video-2"),
            ("con", "p-con"),
        ] {
            assert_eq!(pieza(n), k, "{n}");
        }
    }

    #[test]
    fn estilo_por_regla_o_formato() {
        let r = [("reto".to_string(), "Desafío".to_string())];
        assert_eq!(estilo("El RETO de abril", true, &r), "Desafío");
        assert_eq!(estilo("Foto", false, &r), "Imagen");
    }
}
