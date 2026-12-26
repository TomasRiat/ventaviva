//! Ventaviva: ventas reales, gasto en anuncios y qué conviene tocar, en tu propia PC.
//!
//! Sin nada, abre la ventana. Con órdenes, hace una sola cosa y termina (ver AYUDA).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ajustes;
mod avisos;
mod base;
mod calcular;
mod cambios;
mod ejemplo;
mod ganancia;
mod lugares;
mod mcp;
mod negocio;
mod piezas;
mod recolectar;
mod red;
mod servidor;
mod util;
mod ventana;
mod web;

use negocio::Consejos;
use util::{Res, ahora, n};

const AYUDA: &str = "Ventaviva

  ventaviva                          abre el panel
  ventaviva --oculto                 arranca en la bandeja, sin ventana
  ventaviva --servidor               solo la página, sin ventana ni bandeja
  ventaviva --servidor --ejemplo     igual, con una tienda inventada
  ventaviva --actualizar             trae las ventas y los anuncios
      --rapido                         si lo demás es de hace menos de una hora, solo las ventas
      --consejos | --solo-datos        fuerza o saltea los consejos
  ventaviva mcp                      le da los números a Claude Code (lo abre él solo)";

fn servir(ejemplo: bool) -> Res<()> {
    let l = servidor::tomar()?;
    if ejemplo {
        lugares::poner_ejemplo(true, false);
        negocio::actualizar(Consejos::No, false)?;
    }
    std::thread::spawn(|| negocio::ciclo());
    println!("http://localhost:{}", lugares::puerto());
    servidor::atender(l)
}

/// Lo que hay que escribir en la consola. None: hay que abrir la ventana.
fn orden(args: &[String]) -> Option<Res<String>> {
    let esta = |k: &str| args.iter().any(|a| a == k);
    Some(match args.first().map(String::as_str).unwrap_or_default() {
        "" | "--oculto" => return None,
        "--servidor" => servir(esta("--ejemplo")).map(|()| String::new()),
        "--actualizar" => {
            let c = if esta("--consejos") {
                Consejos::Pedir
            } else if esta("--solo-datos") {
                Consejos::No
            } else {
                Consejos::SiToca
            };
            negocio::actualizar(c, esta("--rapido")).and_then(|hecho| {
                if !hecho {
                    return Ok("Ya hay una actualización en curso.".into());
                }
                let d = base::leer("negocio", "ultimo")?;
                Ok(format!(
                    "Listo ({}): hoy USD {} en {} ventas. Datos que faltaron: {}.",
                    ahora(),
                    n(&d["hoy"], "ingresos"),
                    n(&d["hoy"], "ventas"),
                    util::lista(&d, "fallas").len()
                ))
            })
        }
        "--ayuda" | "--help" | "-h" => Ok(AYUDA.into()),
        _ => Err(format!("No conozco esa orden.\n\n{AYUDA}")),
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "mcp") {
        // antes que nada: habla por la entrada y la salida estándar y no tiene que tocar la consola
        if let Err(e) = mcp::servir() {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if args
        .first()
        .is_some_and(|a| a.starts_with('-') && a != "--oculto")
    {
        ventana::consola();
    }
    let Some(r) = orden(&args) else {
        return ventana::abrir(args.iter().any(|a| a == "--oculto"));
    };
    ventana::consola();
    match r {
        Ok(t) => println!("{t}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
