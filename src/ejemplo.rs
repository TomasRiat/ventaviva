//! Un negocio inventado para probar el panel sin conectar nada.
//!
//! Arma respuestas con el mismo formato que las de Impultienda y Meta, y las pasa por las mismas cuentas que las reales.
//! Nada de esto existe: ni las tiendas, ni los anuncios, ni las ventas.
use crate::util::*;
use crate::{avisos, base, calcular, cambios};
use chrono::{Datelike, Local, NaiveDate, Timelike};
use serde_json::{Value, json};
use std::collections::BTreeMap;

struct Tienda {
    nombre: &'static str,
    url: &'static str,
    producto: &'static str,
    precio: f64,
    casilla: (&'static str, f64),
    post: (&'static str, f64),
    directas: f64, // ventas por día sin anuncio
}

const TIENDAS: [Tienda; 4] = [
    Tienda {
        nombre: "Huerta en Casa",
        url: "https://huerta-en-casa.example",
        producto: "Huerta en balcón, paso a paso",
        precio: 14.9,
        casilla: ("Calendario de siembra", 4.9),
        post: ("Compost sin olor", 7.9),
        directas: 0.7,
    },
    Tienda {
        nombre: "Viandas de Domingo",
        url: "https://viandas-de-domingo.example",
        producto: "30 viandas en dos horas",
        precio: 11.9,
        casilla: ("Lista de compras", 3.9),
        post: ("Desayunos para la semana", 6.9),
        directas: 0.5,
    },
    Tienda {
        nombre: "Perro Tranquilo",
        url: "https://perro-tranquilo.example",
        producto: "Paseos sin tirones",
        precio: 17.9,
        casilla: ("Diario de paseos", 4.9),
        post: ("Solo en casa sin ladrar", 9.9),
        directas: 0.3,
    },
    Tienda {
        nombre: "Acuarela Fácil",
        url: "https://acuarela-facil.example",
        producto: "Primeras 20 acuarelas",
        precio: 12.9,
        casilla: ("Láminas para practicar", 3.9),
        post: ("Flores en acuarela", 6.9),
        directas: 0.12,
    },
];

const CAMPANAS: [&str; 5] = [
    "Huerta - ventas",
    "Viandas - ventas",
    "Perro - ventas",
    "Viandas - prueba",
    "Perro - España",
];

struct Anuncio {
    nombre: &'static str,
    tienda: usize,
    campana: usize,
    gasto: f64, // por día
    cpa: f64,
    ctr: f64,
    video: bool,
    creado: i64,          // hace cuántos días
    apagado: Option<i64>, // hace cuántos días
    paises: &'static [(usize, f64)],
    texto: (&'static str, &'static str),
}

const LATAM: &[(usize, f64)] = &[(0, 0.36), (1, 0.30), (2, 0.17), (3, 0.10), (4, 0.07)];
const SUR: &[(usize, f64)] = &[(0, 0.70), (6, 0.16), (3, 0.14)];
const MEXICO: &[(usize, f64)] = &[(1, 0.80), (7, 0.20)];
const ESPANA: &[(usize, f64)] = &[(5, 1.0)];

const ANUNCIOS: [Anuncio; 12] = [
    Anuncio {
        nombre: "Video balcón chico AR",
        tienda: 0,
        campana: 0,
        gasto: 15.0,
        cpa: 6.6,
        ctr: 2.6,
        video: true,
        creado: 58,
        apagado: None,
        paises: SUR,
        texto: (
            "Tu balcón da más de lo que creés",
            "Lechuga, tomate y aromáticas en dos metros. Una guía con fotos de cada paso.",
        ),
    },
    Anuncio {
        nombre: "Video balcón chico MX",
        tienda: 0,
        campana: 0,
        gasto: 9.0,
        cpa: 7.8,
        ctr: 2.2,
        video: true,
        creado: 44,
        apagado: None,
        paises: MEXICO,
        texto: (
            "Tu balcón da más de lo que crees",
            "Lechuga, tomate y aromáticas en dos metros. Una guía con fotos de cada paso.",
        ),
    },
    Anuncio {
        nombre: "Foto cosecha",
        tienda: 0,
        campana: 0,
        gasto: 7.0,
        cpa: 9.6,
        ctr: 1.7,
        video: false,
        creado: 61,
        apagado: None,
        paises: LATAM,
        texto: (
            "Esto salió de una maceta",
            "Qué sembrar cada mes y con qué tierra, sin gastar de más.",
        ),
    },
    Anuncio {
        nombre: "Reto 7 días de siembra",
        tienda: 0,
        campana: 0,
        gasto: 5.0,
        cpa: 13.5,
        ctr: 1.5,
        video: true,
        creado: 20,
        apagado: None,
        paises: LATAM,
        texto: (
            "Siete días, siete macetas",
            "Empezá hoy con lo que tenés en la cocina.",
        ),
    },
    Anuncio {
        nombre: "Video heladera llena",
        tienda: 1,
        campana: 1,
        gasto: 14.0,
        cpa: 6.2,
        ctr: 2.9,
        video: true,
        creado: 60,
        apagado: None,
        paises: LATAM,
        texto: (
            "Cocinás el domingo, comés toda la semana",
            "30 recetas pensadas para hacerse juntas, con la lista de compras lista.",
        ),
    },
    Anuncio {
        nombre: "Reto dos horas",
        tienda: 1,
        campana: 1,
        gasto: 9.0,
        cpa: 7.4,
        ctr: 2.1,
        video: true,
        creado: 37,
        apagado: None,
        paises: SUR,
        texto: (
            "¿Diez viandas en dos horas?",
            "El orden exacto para que todo salga a la vez.",
        ),
    },
    Anuncio {
        nombre: "Foto tuppers",
        tienda: 1,
        campana: 3,
        gasto: 5.5,
        cpa: 22.0,
        ctr: 0.9,
        video: false,
        creado: 12,
        apagado: None,
        paises: LATAM,
        texto: (
            "La semana resuelta",
            "Viandas ricas, sin repetir y sin vivir en la cocina.",
        ),
    },
    Anuncio {
        nombre: "Video delivery caro",
        tienda: 1,
        campana: 3,
        gasto: 4.0,
        cpa: 900.0,
        ctr: 0.8,
        video: true,
        creado: 8,
        apagado: None,
        paises: MEXICO,
        texto: (
            "Lo que gastás en delivery",
            "Hacé la cuenta de un mes y después mirá esto.",
        ),
    },
    Anuncio {
        nombre: "Video correa floja",
        tienda: 2,
        campana: 2,
        gasto: 12.0,
        cpa: 9.0,
        ctr: 2.0,
        video: true,
        creado: 55,
        apagado: None,
        paises: LATAM,
        texto: (
            "Tu perro no tira por terco",
            "Un plan de tres semanas para volver a disfrutar el paseo.",
        ),
    },
    Anuncio {
        nombre: "Foto antes y después",
        tienda: 2,
        campana: 2,
        gasto: 6.0,
        cpa: 15.0,
        ctr: 1.2,
        video: false,
        creado: 33,
        apagado: None,
        paises: LATAM,
        texto: (
            "De arrastrarte a caminar al lado",
            "Ejercicios cortos, sin castigos ni collares raros.",
        ),
    },
    Anuncio {
        nombre: "Reto cinco paseos",
        tienda: 2,
        campana: 4,
        gasto: 6.5,
        cpa: 10.5,
        ctr: 1.8,
        video: true,
        creado: 16,
        apagado: None,
        paises: ESPANA,
        texto: (
            "Cinco paseos y lo notas",
            "Un ejercicio por día, explicado en vídeo y en papel.",
        ),
    },
    Anuncio {
        nombre: "Video plaza",
        tienda: 2,
        campana: 2,
        gasto: 5.0,
        cpa: 26.0,
        ctr: 0.9,
        video: true,
        creado: 48,
        apagado: Some(9),
        paises: LATAM,
        texto: (
            "La plaza ya no es una batalla",
            "Lo que hacen los adiestradores en los primeros minutos.",
        ),
    },
];

const PAISES: [&str; 8] = ["AR", "MX", "CO", "CL", "PE", "ES", "UY", "EC"];
const REGIONES: [(&str, &[(&str, f64)]); 6] = [
    (
        "AR",
        &[
            ("Buenos Aires", 0.34),
            ("Ciudad Autónoma de Buenos Aires", 0.17),
            ("Córdoba", 0.13),
            ("Santa Fe", 0.12),
            ("Mendoza", 0.08),
            ("Tucumán", 0.05),
            ("Entre Ríos", 0.04),
            ("Salta", 0.03),
            ("Neuquén", 0.02),
            ("Chubut", 0.02),
        ],
    ),
    (
        "MX",
        &[
            ("Ciudad de México", 0.26),
            ("Jalisco", 0.18),
            ("Nuevo León", 0.17),
            ("Puebla", 0.11),
            ("Guanajuato", 0.10),
            ("Veracruz", 0.09),
            ("Yucatán", 0.09),
        ],
    ),
    (
        "CO",
        &[
            ("Antioquia", 0.38),
            ("Valle del Cauca", 0.27),
            ("Santander", 0.19),
            ("Cundinamarca", 0.16),
        ],
    ),
    ("CL", &[("Valparaíso", 0.55), ("Antofagasta", 0.45)]),
    ("PE", &[("Arequipa", 0.6), ("Cusco", 0.4)]),
    ("ES", &[("Madrid", 1.0)]),
];
const METODOS: [&str; 3] = ["mercadopago", "impulpay", "paypal"];
const HORAS: [f64; 24] = [
    1.6, 0.8, 0.4, 0.2, 0.2, 0.3, 0.7, 1.4, 2.2, 3.0, 3.6, 3.8, 3.6, 3.9, 3.7, 3.4, 3.5, 3.9, 4.4,
    5.0, 5.9, 6.4, 5.4, 3.3,
];

/// Números al azar, siempre los mismos para el mismo día: actualizar no cambia lo que ya pasó.
struct Azar(u64);

impl Azar {
    fn de(semilla: &str) -> Self {
        Azar(
            semilla.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            }) | 1,
        )
    }

    fn uno(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn entre(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.uno()
    }

    fn elegir(&mut self, pesos: impl Iterator<Item = f64> + Clone) -> usize {
        let mut x = self.uno() * pesos.clone().sum::<f64>();
        pesos
            .clone()
            .position(|p| {
                x -= p;
                x < 0.0
            })
            .unwrap_or(0)
    }

    /// Cuántas veces pasa algo que en promedio pasa `media` veces.
    fn cuantas(&mut self, media: f64) -> usize {
        let (limite, mut p, mut k) = ((-media).exp(), 1.0, 0);
        loop {
            p *= self.uno();
            if p <= limite || k > 200 {
                return k;
            }
            k += 1;
        }
    }
}

struct Venta {
    hace: i64,
    hora: u32,
    minuto: u32,
    tienda: usize,
    anuncio: Option<usize>,
    total: f64,
    metodo: usize,
    casilla: bool,
    post: bool,
}

/// gasto, impresiones, clics, página, pago, compras, valor
type Medidas = [f64; 7];

fn mas(a: &mut Medidas, b: &Medidas) {
    a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
}

fn fila(m: &Medidas, extra: Value) -> Value {
    let mut o = json!({"amount_spent": {"value": format!("{:.2}", m[0])}, "impressions": m[1].round().to_string(), "link_click": m[2].round().to_string(), "omni_landing_page_view": m[3].round().to_string(),
        "omni_initiated_checkout": m[4].round().to_string(), "omni_purchase": m[5].round().to_string(), "omni_purchase_values": {"value": format!("{:.2}", m[6])}});
    o.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    o
}

fn dolares(x: f64) -> Value {
    json!([{"moneda": "USD", "total": r2(x)}])
}

fn id_anuncio(a: usize) -> String {
    format!("9000{a:02}")
}
fn id_campana(c: usize) -> String {
    format!("7000{c:02}")
}
fn id_conjunto(c: usize) -> String {
    format!("8000{c:02}")
}
fn id_tienda(t: usize) -> String {
    format!("ejemplo-{t}")
}

/// Todo lo que pasó en 61 días: (ventas, gasto por día × anuncio × país, visitas por tienda y día).
struct Pasado {
    ventas: Vec<Venta>,
    celdas: Vec<(i64, usize, usize, Medidas)>,
    visitas: Vec<[f64; 61]>,
}

fn pasado(hoy: NaiveDate, hora: u32) -> Pasado {
    let (mut ventas, mut celdas, mut visitas) = (vec![], vec![], vec![[0.0; 61]; TIENDAS.len()]);
    for hace in (0..=60).rev() {
        let fecha = menos(hoy, hace);
        let mut r = Azar::de(&iso(fecha));
        let parte = if hace == 0 {
            HORAS[..hora as usize].iter().sum::<f64>() / HORAS.iter().sum::<f64>()
        } else {
            1.0
        };
        let dia = [1.10, 1.02, 1.0, 0.97, 0.92, 0.90, 1.12]
            [fecha.weekday().num_days_from_monday() as usize]
            * (1.12 - 0.006 * hace as f64)
            * r.entre(0.92, 1.08);
        let mut vender = |r: &mut Azar, tienda: usize, anuncio: Option<usize>| -> f64 {
            let (t, h) = (
                &TIENDAS[tienda],
                r.elegir(HORAS.iter().copied().take(if hace == 0 {
                    hora.max(1) as usize
                } else {
                    24
                })) as u32,
            );
            let precio = if tienda == 0 && hace > 21 {
                12.9
            } else {
                t.precio
            }; // la Huerta subió el precio hace 21 días
            let (casilla, minuto, metodo) = (
                r.uno() < 0.34,
                r.entre(0.0, 60.0) as u32,
                r.elegir([0.62, 0.27, 0.11].into_iter()),
            );
            let total = r2(precio + if casilla { t.casilla.1 } else { 0.0 });
            ventas.push(Venta {
                hace,
                hora: h,
                minuto,
                tienda,
                anuncio,
                total,
                metodo,
                casilla,
                post: false,
            });
            if r.uno() < 0.11 {
                ventas.push(Venta {
                    hace,
                    hora: h,
                    minuto: (minuto + 1).min(59),
                    tienda,
                    anuncio,
                    total: t.post.1,
                    metodo,
                    casilla: false,
                    post: true,
                });
            }
            total
        };
        for (a, x) in ANUNCIOS.iter().enumerate() {
            if hace > x.creado || x.apagado.is_some_and(|d| hace < d) {
                continue;
            }
            let subio = if x.campana == 1 && hace < 13 {
                1.2
            } else {
                1.0
            }; // presupuesto +20 % hace 13 días
            let cansado = if a == 2 && hace <= 7 { 0.6 } else { 1.0 };
            let gasto = x.gasto * dia * subio * parte * r.entre(0.88, 1.12);
            for (p, peso) in x.paises {
                let g = r2(gasto * peso);
                let impresiones = (g / r.entre(3.6, 5.2) * 1000.0).round();
                let clics = (impresiones * x.ctr * cansado * r.entre(0.9, 1.1) / 100.0).round();
                let n = r.cuantas(g / x.cpa);
                let totales: Vec<f64> = (0..n).map(|_| vender(&mut r, x.tienda, Some(a))).collect();
                let pagina = (clics * 0.84).round().max(n as f64);
                let pago = (pagina * r.entre(0.10, 0.16)).round().max(n as f64);
                visitas[x.tienda][60 - hace as usize] += pagina;
                celdas.push((
                    hace,
                    a,
                    *p,
                    [
                        g,
                        impresiones,
                        clics.max(n as f64),
                        pagina,
                        pago,
                        n as f64,
                        totales.iter().sum(),
                    ],
                ));
            }
        }
        for (t, x) in TIENDAS.iter().enumerate() {
            let n = r.cuantas(x.directas * parte);
            visitas[t][60 - hace as usize] +=
                (n * 14 + r.cuantas(18.0 * x.directas * parte)) as f64;
            (0..n).for_each(|_| {
                vender(&mut r, t, None);
            });
        }
    }
    Pasado {
        ventas,
        celdas,
        visitas,
    }
}

/// Reparte un total entre varias filas. `rinde` hace que unas conviertan mejor que otras.
fn repartir(total: &Medidas, partes: &[(Value, f64, f64)]) -> Vec<Value> {
    let compras: f64 = partes.iter().map(|p| p.1 * p.2).sum();
    partes
        .iter()
        .map(|(extra, peso, rinde)| {
            let c = peso * rinde / compras;
            fila(
                &[
                    total[0] * peso,
                    total[1] * peso,
                    total[2] * peso,
                    total[3] * peso,
                    total[4] * c,
                    total[5] * c,
                    total[6] * c,
                ],
                extra.clone(),
            )
        })
        .collect()
}

/// Las respuestas de las dos plataformas, como si se hubieran pedido hoy a esa hora.
pub fn crudo(hoy: NaiveDate, hora: u32) -> Value {
    let Pasado {
        ventas,
        celdas,
        visitas,
    } = pasado(hoy, hora);
    let fecha = |hace: i64| iso(menos(hoy, hace));
    let ent = |filas: Vec<Value>| json!({"ad_entities": filas});
    type Fila = (i64, usize, usize, Medidas);
    let suma_de = |f: &dyn Fn(&Fila) -> bool| {
        let mut m = [0.0; 7];
        celdas
            .iter()
            .filter(|c| f(c))
            .for_each(|c| mas(&mut m, &c.3));
        m
    };
    let mut d = Obj::new();

    // --- Meta
    d.insert(
        "cuenta_dia".into(),
        ent((0..=60)
            .rev()
            .map(|h| fila(&suma_de(&|c| c.0 == h), json!({"date_start": fecha(h)})))
            .collect()),
    );
    d.insert(
        "pais_dia".into(),
        ent((0..=30)
            .rev()
            .flat_map(|h| PAISES.iter().enumerate().map(move |(p, n)| (h, p, *n)))
            .map(|(h, p, n)| (suma_de(&|c| c.0 == h && c.2 == p), h, n))
            .filter(|x| x.0[0] > 0.0)
            .map(|(m, h, n)| fila(&m, json!({"date_start": fecha(h), "country": n})))
            .collect()),
    );
    d.insert(
        "anuncio_dia".into(),
        ent((0..=14)
            .flat_map(|h| (0..ANUNCIOS.len()).map(move |a| (h, a)))
            .map(|(h, a)| (suma_de(&|c| c.0 == h && c.1 == a), h, a))
            .filter(|x| x.0[0] > 0.0)
            .map(|(m, h, a)| fila(&m, json!({"date_start": fecha(h), "id": id_anuncio(a)})))
            .collect()),
    );
    d.insert(
        "campana_dia".into(),
        ent((0..=60)
            .flat_map(|h| (0..CAMPANAS.len()).map(move |k| (h, k)))
            .map(|(h, k)| (suma_de(&|c| c.0 == h && ANUNCIOS[c.1].campana == k), h, k))
            .filter(|x| x.0[0] > 0.0)
            .map(|(m, h, k)| {
                fila(
                    &m,
                    json!({"date_start": fecha(h), "id": id_campana(k), "name": CAMPANAS[k]}),
                )
            })
            .collect()),
    );
    let presupuesto = |k: usize| {
        r2(ANUNCIOS
            .iter()
            .filter(|a| a.campana == k && a.apagado.is_none())
            .map(|a| a.gasto)
            .sum::<f64>()
            * if k == 1 { 1.2 } else { 1.0 })
    };
    let siete = |k: usize| suma_de(&|c| (1..=7).contains(&c.0) && ANUNCIOS[c.1].campana == k);
    d.insert("campanas".into(), ent((0..CAMPANAS.len()).map(|k| fila(&siete(k), json!({"id": id_campana(k), "name": CAMPANAS[k], "effective_status": "ACTIVE", "daily_budget": presupuesto(k).to_string(), "start_time": fecha(ANUNCIOS.iter().filter(|a| a.campana == k).map(|a| a.creado).max().unwrap_or(0))}))).collect()));
    let conjuntos: Vec<Value> = (0..CAMPANAS.len()).map(|k| fila(&siete(k), json!({"id": id_conjunto(k), "name": "Público amplio", "campaign_id": id_campana(k), "campaign_name": CAMPANAS[k], "updated_time": fecha([21, 13, 9, 8, 16][k]), "frequency": "1.6"}))).collect();
    d.insert("conjunto_de".into(), ent(conjuntos.clone()));
    d.insert("conjuntos".into(), ent(conjuntos));
    d.insert("errores".into(), json!({"errors": "[]"}));
    d.insert("puntaje".into(), json!({"opportunity_score": 78, "recommendations": [
        {"recommendation_content": {"lift_estimate": "Sumá formatos verticales", "body": "Dos anuncios de imagen no tienen versión para historias y reels.", "opportunity_score_lift": "9"}},
        {"recommendation_content": {"lift_estimate": "Juntá conjuntos parecidos", "body": "Dos conjuntos compiten por el mismo público.", "opportunity_score_lift": "6"}}]}));
    let cuando = |hace: i64, h: &str| format!("{} a las {h}", menos(hoy, hace).format("%d/%m/%Y"));
    let cambio = |que: &str, id: String, nombre: &str, hace: i64, extra: Value| json!({"event_type": que, "actor_name": "Vos", "object_id": id, "object_name": nombre, "datetime": cuando(hace, "10:24"), "extra_data": extra.to_string()});
    d.insert("cambios|campaign".into(), json!({"result": [cambio("Se actualizó el presupuesto de la campaña", id_campana(1), CAMPANAS[1], 13, json!({"old_value": {"old_value": 2300}, "new_value": {"new_value": 2760}}))]}));
    d.insert("cambios|ad_set".into(), json!({"result": []}));
    let mut de_anuncios: Vec<Value> = ANUNCIOS
        .iter()
        .enumerate()
        .filter(|(_, a)| a.creado < 30)
        .map(|(i, a)| {
            cambio(
                "Anuncio creado",
                id_anuncio(i),
                a.nombre,
                a.creado,
                json!({"campaign_id": id_conjunto(a.campana)}),
            )
        })
        .collect();
    de_anuncios.push(cambio(
        "Se actualizó el estado del anuncio",
        id_anuncio(11),
        ANUNCIOS[11].nombre,
        9,
        json!({"campaign_id": id_conjunto(2), "old_value": "Activo", "new_value": "Inactivo"}),
    ));
    d.insert("cambios|ad".into(), json!({"result": de_anuncios}));
    for per in [7i64, 30] {
        let dentro = |h: i64| (1..=per).contains(&h);
        let total = suma_de(&|c| dentro(c.0));
        let ads = (0..ANUNCIOS.len()).map(|a| (a, suma_de(&|c| dentro(c.0) && c.1 == a))).filter(|x| x.1[0] > 0.0).map(|(i, m)| {
            let (a, v) = (&ANUNCIOS[i], if ANUNCIOS[i].video { m[1] * 0.42 } else { 0.0 });
            let frecuencia = if i == 2 { 3.2 } else { 1.0 + per as f64 / 30.0 + a.gasto / 40.0 };
            fila(&m, json!({"id": id_anuncio(i), "name": a.nombre, "effective_status": if a.apagado.is_some() { "PAUSED" } else { "ACTIVE" }, "created_time": fecha(a.creado), "campaign_name": CAMPANAS[a.campana], "adset_name": "Público amplio",
                "frequency": format!("{frecuencia:.2}"), "video_play_actions": v.round().to_string(), "video_p50_watched_actions": (v * a.ctr * 0.11).round().to_string(), "video_p100_watched_actions": (v * a.ctr * 0.04).round().to_string(),
                "video_avg_time_watched_actions": if a.video { json!((a.ctr * 3.0).round()) } else { Value::Null }, "post_reaction": (m[2] * 0.4).round(), "comment": (m[2] * 0.03).round(), "post_shares": (m[2] * 0.05).round(), "post_save": (m[2] * 0.09).round()}))
        }).collect();
        d.insert(format!("anuncios_{per}"), ent(ads));
        d.insert(
            format!("anuncio_pais_{per}"),
            ent((0..ANUNCIOS.len())
                .flat_map(|a| (0..PAISES.len()).map(move |p| (a, p)))
                .map(|(a, p)| (suma_de(&|c| dentro(c.0) && c.1 == a && c.2 == p), a, p))
                .filter(|x| x.0[0] > 0.0)
                .map(|(m, a, p)| fila(&m, json!({"id": id_anuncio(a), "country": PAISES[p]})))
                .collect()),
        );
        let regiones = PAISES
            .iter()
            .enumerate()
            .flat_map(|(p, pais)| {
                let partes: Vec<_> = REGIONES.iter().find(|r| r.0 == *pais).map_or(
                    vec![(json!({"country": pais, "region": "Unknown"}), 1.0, 1.0)],
                    |r| {
                        r.1.iter()
                            .map(|(n, w)| (json!({"country": pais, "region": n}), *w, 1.0))
                            .collect()
                    },
                );
                repartir(&suma_de(&|c| dentro(c.0) && c.2 == p), &partes)
            })
            .collect();
        d.insert(format!("region_{per}"), ent(regiones));
        let edades = [
            ("18-24", 0.10, 0.6),
            ("25-34", 0.27, 1.0),
            ("35-44", 0.27, 1.25),
            ("45-54", 0.20, 1.15),
            ("55-64", 0.11, 0.9),
            ("65+", 0.05, 0.6),
        ];
        let edad: Vec<_> = edades
            .iter()
            .flat_map(|(e, w, k)| {
                [("female", 0.62, 1.08), ("male", 0.38, 0.87)]
                    .map(|(g, x, y)| (json!({"age": e, "gender": g}), w * x, k * y))
            })
            .collect();
        d.insert(format!("edad_{per}"), ent(repartir(&total, &edad)));
        let lugares: Vec<_> = [
            ("instagram", "instagram_reels", 0.34, 1.05),
            ("facebook", "feed", 0.24, 1.2),
            ("instagram", "feed", 0.17, 1.05),
            ("instagram", "instagram_stories", 0.12, 0.8),
            ("facebook", "facebook_reels", 0.09, 0.75),
            ("audience_network", "an_classic", 0.04, 0.2),
        ]
        .map(|(r, l, w, k)| {
            (
                json!({"publisher_platform": r, "platform_position": l}),
                w,
                k,
            )
        })
        .into();
        d.insert(format!("ubicacion_{per}"), ent(repartir(&total, &lugares)));
        let aparatos: Vec<_> = [
            ("android_smartphone", 0.71, 0.95),
            ("iphone", 0.21, 1.25),
            ("desktop", 0.06, 1.0),
            ("android_tablet", 0.02, 0.6),
        ]
        .map(|(x, w, k)| (json!({"impression_device": x}), w, k))
        .into();
        d.insert(format!("aparato_{per}"), ent(repartir(&total, &aparatos)));
        let todas: f64 = HORAS.iter().sum();
        let horas: Vec<_> = HORAS.iter().enumerate().map(|(h, w)| (json!({"hourly_stats_aggregated_by_advertiser_time_zone": format!("{h:02}:00:00 - {h:02}:59:59")}), w / todas, 0.8 + w / 14.0)).collect();
        d.insert(format!("hora_{per}"), ent(repartir(&total, &horas)));
    }

    // --- Impultienda
    let orden = |k: usize, v: &Venta| json!({"orden": 10_000 + k, "fecha": format!("{}T{:02}:{:02}:00-03:00", fecha(v.hace), v.hora, v.minuto), "total": v.total, "moneda": "USD", "metodo_pago": METODOS[v.metodo], "post_compra": v.post});
    let de = |t: usize, desde: i64, hasta: i64| {
        ventas
            .iter()
            .enumerate()
            .filter(move |(_, v)| v.tienda == t && (hasta..=desde).contains(&v.hace))
    };
    let todas = || 0..TIENDAS.len();
    d.insert("tiendas".into(), json!({"tiendas": todas().map(|t| json!({"id": id_tienda(t), "nombre": TIENDAS[t].nombre, "url": TIENDAS[t].url})).collect::<Vec<_>>()}));
    d.insert("vivo".into(), json!({"generado": Local::now().to_rfc3339(), "total": 7, "tiendas": [
        {"store_id": id_tienda(0), "activos": 4, "por_pais": [{"pais": "AR", "activos": 3}, {"pais": "MX", "activos": 1}]}, {"store_id": id_tienda(1), "activos": 2, "por_pais": [{"pais": "CO", "activos": 2}]}, {"store_id": id_tienda(2), "activos": 1, "por_pais": [{"pais": "ES", "activos": 1}]}]}));
    d.insert("plan".into(), json!({"comision_pct": 2}));
    d.insert(
        "cobros_plan".into(),
        json!({"proximo_cobro": {"total": "USD 50.00", "fecha": iso(menos(hoy, -12))}}),
    );
    d.insert("resumen_hoy".into(), json!({"tiendas": todas().map(|t| {
        let o: Vec<Value> = de(t, 0, 0).map(|(k, v)| {
            let mut o = orden(k, v);
            o["estado"] = json!("aprobada");
            o["utm"] = json!({"campaign": v.anuncio.map(|a| CAMPANAS[ANUNCIOS[a].campana])});
            o
        }).collect();
        json!({"store_id": id_tienda(t), "nombre": TIENDAS[t].nombre, "dia": fecha(0), "ordenes": o, "reembolsos": {"cantidad": 0}})
    }).collect::<Vec<_>>()}));
    for t in todas() {
        let (x, i) = (&TIENDAS[t], id_tienda(t));
        let contar = |a: i64, b: i64| {
            (
                de(t, a, b).filter(|v| !v.1.post).count(),
                suma(de(t, a, b).map(|v| v.1.total)),
            )
        };
        d.insert(format!("serie|{i}"), json!({"por_dia": (0..=60).rev().map(|h| {
            let (n, ing) = contar(h, h);
            json!({"dia": fecha(h), "entradas": visitas[t][60 - h as usize].max(n as f64), "ventas": n, "ingresos": dolares(ing)})
        }).collect::<Vec<_>>()}));
        let detalle: Vec<Value> = de(t, 30, 0).map(|(k, v)| orden(k, v)).collect();
        for (p, trozo) in detalle.chunks(200).enumerate() {
            d.insert(
                format!("ventas|{i}|{}", p * 200),
                json!({"detalle": {"total": detalle.len(), "ventas": trozo}}),
            );
        }
        d.insert(format!("tests|{i}"), json!({"tests": if t == 1 { json!([{"id": "1", "nombre": "Título de la página", "estado": "activo"}]) } else { json!([]) }}));
        d.insert(format!("pagos|{i}"), json!({"puede_cobrar": true, "pasarelas": METODOS.iter().map(|m| json!({"pasarela": m, "configurada": true, "operativa": t != 3 || *m != "paypal"})).collect::<Vec<_>>()}));
        d.insert(format!("productos|{i}"), json!({"productos": [{"id": "1", "titulo": x.producto, "precio": x.precio, "activo": true}, {"id": "2", "titulo": x.casilla.0, "precio": x.casilla.1, "activo": true}, {"id": "3", "titulo": x.post.0, "precio": x.post.1, "activo": true}]}));
        d.insert(format!("html|{i}"), json!({"versiones": if t == 2 { json!([{"guardada": format!("{} 18:05", fecha(11))}]) } else { json!([]) }}));
        for per in [7i64, 30] {
            let (n, ing) = contar(per, 1);
            let vs = || de(t, per, 1).map(|v| v.1);
            let entradas: f64 =
                suma((1..=per).map(|h| visitas[t][60 - h as usize].max(contar(h, h).0 as f64)));
            let pago = (n as f64 / 0.42).ceil();
            let con = |f: &dyn Fn(&Venta) -> bool| {
                (
                    vs().filter(|v| f(v)).count(),
                    suma(vs().filter(|v| f(v)).map(|v| v.total)),
                )
            };
            let (casillas, posts) = (con(&|v| v.casilla), con(&|v| v.post));
            let pct = |a: f64, b: f64| if b > 0.0 { r2(a / b * 100.0) } else { 0.0 };
            let productos: Vec<Value> = [
                (
                    x.producto,
                    n,
                    ing - posts.1 - casillas.0 as f64 * x.casilla.1,
                ),
                (x.casilla.0, casillas.0, casillas.0 as f64 * x.casilla.1),
                (x.post.0, posts.0, posts.1),
            ]
            .iter()
            .filter(|p| p.1 > 0)
            .map(|p| json!({"nombre": p.0, "unidades": p.1, "ingresos": dolares(p.2)}))
            .collect();
            d.insert(format!("est|{i}|{per}"), json!({"ventas": {"cantidad": n, "ingresos": dolares(ing)}, "visitas": {"checkout": pago}, "conversion": {"entradas_a_compra_pct": pct(n as f64, entradas), "landing_a_checkout_pct": pct(pago, entradas), "checkout_a_compra_pct": pct(n as f64, pago)},
                "order_bump": {"compras_principales": n, "con_bump": casillas.0, "tasa_pct": pct(casillas.0 as f64, n as f64)},
                "por_metodo_pago": METODOS.iter().enumerate().map(|(m, nombre)| (nombre, con(&|v| v.metodo == m))).filter(|x| x.1.0 > 0).map(|(nombre, (c, s))| json!({"metodo": nombre, "cobros": c, "ingresos": dolares(s)})).collect::<Vec<_>>(),
                "top_productos": productos}));
            let mut filas: BTreeMap<usize, (usize, usize, f64)> = BTreeMap::new();
            let mut sueltas = (0, 0.0);
            for v in vs() {
                match v.anuncio {
                    Some(a) => {
                        let f = filas.entry(a).or_default();
                        *f = (
                            f.0 + usize::from(!v.post),
                            f.1 + usize::from(v.post),
                            f.2 + v.total,
                        );
                    }
                    None => sueltas = (sueltas.0 + usize::from(!v.post), sueltas.1 + v.total),
                }
            }
            d.insert(format!("utm|{i}|{per}"), json!({"utm": {"filas": filas.iter().map(|(a, f)| json!({"anuncio": id_anuncio(*a), "ventas": f.0, "post_compra": f.1, "ingresos": r2(f.2)})).collect::<Vec<_>>(), "sin_utm": {"ventas": sueltas.0, "ingresos": r2(sueltas.1)}}}));
            let origenes: Vec<Value> = (0..CAMPANAS.len()).map(|k| (k, vs().filter(|v| !v.post && v.anuncio.is_some_and(|a| ANUNCIOS[a].campana == k)).count())).filter(|o| o.1 > 0).map(|(k, c)| {
                let s = (c as f64 / 0.42).ceil();
                json!({"utm_campaign": CAMPANAS[k], "sesiones_checkout": s, "ventas": c, "sin_comprar": s - c as f64})
            }).collect();
            let dejaron = (pago * 0.16).round();
            d.insert(format!("carritos|{i}|{per}"), json!({"total_carritos": dejaron, "por_estado": {"abandonado": dejaron, "rechazado": (dejaron * 0.2).floor()}, "monto_por_moneda": dolares(dejaron * x.precio), "abandono_real": {"sesiones_checkout": pago, "sin_comprar": pago - n as f64, "por_origen": origenes}}));
            let vistas = (n as f64 * 0.94).round();
            let oferta = json!({"nombre": x.post.0, "vistas": vistas, "pagadas": posts.0, "facturado": r2(posts.1)});
            d.insert(
                format!("post|{i}|{per}"),
                json!({"totales": oferta, "ofertas": [oferta]}),
            );
        }
    }
    let f = json!({"HOY": fecha(0), "AYER": fecha(1), "D7": fecha(7), "D14": fecha(14), "D30": fecha(30), "D60": fecha(60), "META": true});
    json!({"f": f, "datos": d, "fallas": {}})
}

fn estilos() -> Vec<(String, String)> {
    vec![("reto".into(), "Reto".into())]
}

fn consejos(doc: &Value) -> Value {
    let ads = lista(&doc["periodos"]["7"], "anuncios");
    let de = |i: usize| {
        ads.iter()
            .find(|a| a["id"] == id_anuncio(i).as_str())
            .unwrap_or(&NADA)
    };
    let (mudo, cansado, bueno, t) = (de(7), de(2), de(4), &doc["periodos"]["7"]["total"]);
    let conv = |i: usize| {
        texto(
            &lista(doc, "tiendas")
                .iter()
                .find(|x| x["id"] == id_tienda(i).as_str())
                .unwrap_or(&NADA)["p"]["30"],
            "casilla",
        )
        .parse::<f64>()
        .unwrap_or(0.0)
        .round()
    };
    let c = |titulo: &str,
             tema: &str,
             impacto: &str,
             ve: String,
             hacer: String,
             riesgo: &str,
             vuelta: &str| json!({"titulo": titulo, "tema": tema, "impacto": impacto, "que_se_ve": ve, "que_hacer": hacer, "riesgo": riesgo, "vuelta_atras": vuelta});
    json!({"generado": ahora(),
    "resumen": format!("La semana cerró con {} facturados y {} de gasto. El mejor lugar para crecer es la campaña de Viandas, que ya absorbió una suba sin perder rendimiento.", us(n(t, "ingresos"), 0), us(n(t, "gasto"), 0)),
    "alertas": [{"nivel": "atencion", "texto": format!("«{}» lleva {} gastados en 7 días sin una venta.", texto(mudo, "nombre"), us(n(mudo, "gasto"), 0))}],
    "vence": [{"fecha": iso(menos(dia(&texto(&doc["fechas"], "HOY")).unwrap_or_default(), -3)), "texto": "Prueba A/B del título en Viandas de Domingo."}],
    "consejos": [
        c("Subir 20 % la campaña de Viandas", "anuncios", "alto", format!("«{}» tiene un ROAS de {} en 7 días y el último cambio de presupuesto fue hace 13 días.", texto(bueno, "nombre"), miles(n(bueno, "roas"), 2)), "En Meta, pasar el presupuesto de US$ 27,60 a US$ 33 por día. Mirarlo de nuevo a los 7 días.".into(), "Al gastar más, cada venta puede salir más cara.", "Volver a US$ 27,60 si el ROAS de 7 días baja de 1,5."),
        c("Pausar el video del delivery", "anuncios", "medio", format!("Gastó {} y no vendió, con un CTR de {} %.", us(n(mudo, "gasto"), 2), miles(n(mudo, "ctr"), 1)), "En Meta, apagar solo ese anuncio y dejar el resto del conjunto como está.".into(), "Bajo: hoy no aporta ventas.", "Volver a prenderlo desde el mismo lugar."),
        c("Renovar la foto de la cosecha", "anuncios", "medio", format!("Cada persona ya la vio {} veces y el CTR bajó {} % contra la semana anterior.", miles(n(cansado, "frecuencia"), 1), miles(-n(cansado, "baja_ctr"), 0)), "Sumar una foto nueva con otro ángulo en el mismo conjunto. No apagar la actual hasta tener 7 días de la nueva.".into(), "La nueva puede rendir menos.", "Apagar la nueva y dejar la que está."),
        c("Probar otra casilla en Perro Tranquilo", "conversion", "bajo", format!("En 30 días, {} de cada 100 compradores llevaron el diario de paseos.", conv(2)), "En Impultienda, armar una prueba A/B con un plan de 21 días en vez del diario. Dejarla correr al menos dos semanas.".into(), "Mientras dura la prueba, la mitad ve una opción que puede vender menos.", "Terminar la prueba y dejar el diario."),
    ]})
}

/// Vuelve a armar todo el ejemplo. No usa internet ni Claude.
pub fn armar() -> Res<()> {
    let ahora_ = Local::now();
    let (hoy, hora) = (ahora_.date_naive(), ahora_.hour());
    let crudo = crudo(hoy, hora);
    let doc = calcular::calcular(&crudo, &ahora(), &estilos())?;
    base::guardar("negocio", "ultimo", &doc)?;
    base::guardar("negocio", "consejos", &consejos(&doc))?;
    // primero la foto con el precio viejo, para que el cambio de precio se detecte como en la vida real
    let tiendas: Vec<_> = lista(&doc, "tiendas")
        .iter()
        .map(|t| (texto(t, "id"), texto(t, "corto")))
        .collect();
    let mut viejo = crudo["datos"].clone();
    viejo[format!("productos|{}", id_tienda(0))]["productos"][0]["precio"] = json!(12.9);
    let foto = cambios::sumar(
        &viejo,
        &Value::Null,
        &tiendas,
        &format!("{}T09:00:00", iso(menos(hoy, 40))),
    );
    base::guardar(
        "negocio",
        "cambios",
        &cambios::sumar(
            &crudo["datos"],
            &foto,
            &tiendas,
            &format!("{}T09:30:00", iso(menos(hoy, 21))),
        ),
    )?;
    let piezas: Obj = ANUNCIOS
        .iter()
        .map(|a| {
            (
                crate::piezas::pieza(a.nombre),
                json!({"titulo": a.texto.0, "texto": a.texto.1, "video": false}),
            )
        })
        .collect();
    base::guardar("negocio", "piezas", &Value::Object(piezas))?;
    if base::leer("config", "general")?.is_null() {
        base::guardar(
            "config",
            "general",
            &json!({"listo": true, "negocio": "Negocio de ejemplo", "objetivo_dia": 250, "tope_dia": 130, "estilos": "reto = Reto"}),
        )?;
        base::guardar(
            "config",
            "costos",
            &json!({"fijos": [{"nombre": "Diseño", "monto": 15}]}),
        )?;
        base::guardar(
            "notas",
            "ejemplo",
            &json!({"cuando": format!("{}T16:20", iso(menos(hoy, 18))), "texto": "Cambié la foto principal de la página de Viandas"}),
        )?;
        for (i, (g, t, h)) in [
            ("hoy", "Responder los mails de soporte", false),
            ("semana", "Grabar un video nuevo para la Huerta", false),
            ("semana", "Revisar la prueba A/B de Viandas", false),
            ("hoy", "Subir la lista de compras corregida", true),
        ]
        .iter()
        .enumerate()
        {
            base::guardar(
                "tareas",
                &format!("ejemplo-{i}"),
                &json!({"texto": t, "grupo": g, "hecha": h, "orden": i}),
            )?;
        }
        for (i, (t, e, tipo)) in [
            ("Guía de riego para vacaciones", "idea", "producto"),
            ("Viandas sin horno", "validando", "producto"),
            (
                "Video con preguntas de compradores",
                "aprobada",
                "contenido",
            ),
        ]
        .iter()
        .enumerate()
        {
            base::guardar(
                "ideas",
                &format!("ejemplo-{i}"),
                &json!({"titulo": t, "estado": e, "tipo": tipo, "prioridad": i + 1, "origen": "Compradores"}),
            )?;
        }
    }
    avisos::revisar(&doc)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El ejemplo pasa por las mismas comprobaciones que los datos reales: si algo no cierra, aparece en «fallas».
    #[test]
    fn las_cuentas_cierran() {
        for (fecha, hora) in [("2026-12-25", 21), ("2027-03-01", 0), ("2028-02-29", 9)] {
            let c = crudo(dia(fecha).unwrap(), hora);
            let doc = calcular::calcular(&c, "2026-12-25T21:00:00", &estilos()).unwrap();
            assert_eq!(doc["fallas"], json!([]), "{fecha}");
            let t = &doc["periodos"]["30"]["total"];
            assert!((1.3..3.2).contains(&n(t, "roas")), "ROAS {}", t["roas"]);
            let g = crate::ganancia::calcular(&doc, &Value::Null);
            assert!(n(&g["periodos"]["30"], "queda") < n(t, "ganancia"));
        }
    }

    #[test]
    fn hay_de_todo_para_mostrar() {
        let doc =
            calcular::calcular(&crudo(dia("2026-12-25").unwrap(), 21), "x", &estilos()).unwrap();
        let ads = lista(&doc["periodos"]["30"], "anuncios");
        for s in ["ganador", "flojo"] {
            assert!(ads.iter().any(|a| a["senal"] == s), "falta {s}");
        }
        assert!(ads.iter().any(|a| a["cansado"] == true));
        assert_eq!(consejos(&doc)["consejos"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn el_mismo_dia_da_lo_mismo() {
        let h = dia("2026-12-25").unwrap();
        let v = |x: &Value| x["datos"]["cuenta_dia"]["ad_entities"][10].clone();
        assert_eq!(v(&crudo(h, 10)), v(&crudo(h, 20)));
    }

    #[test]
    fn sin_meta_tambien_anda() {
        let mut c = crudo(dia("2026-12-25").unwrap(), 21);
        c["f"]["META"] = json!(false);
        let deja = ["tiendas", "vivo", "resumen_hoy", "plan", "cobros_plan"];
        c["datos"].as_object_mut().unwrap().retain(|k, _| {
            k.contains('|') && !k.starts_with("cambios") || deja.contains(&k.as_str())
        });
        let doc = calcular::calcular(&c, "x", &[]).unwrap();
        assert_eq!(doc["fallas"], json!([]));
        assert!(n(&doc["periodos"]["30"]["total"], "ingresos") > 0.0);
    }
}
