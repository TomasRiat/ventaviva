//! La ventana del programa y su ícono en la bandeja, al lado del reloj.
//!
//! Cerrar la ventana la destruye (así no ocupa memoria), pero el programa sigue en la bandeja: actualiza los
//! datos y atiende la página. Para apagarlo del todo está «Salir».
use crate::negocio::{self, Consejos};
use crate::util::*;
use crate::{lugares, servidor};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::NewWindowResponse;
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, RunEvent, Url, WebviewUrl,
    WebviewWindowBuilder, WindowEvent,
};

const NOMBRE: &str = "Ventaviva";
const CLAVE_INICIO: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// Dónde estaba la ventana al cerrarla: posición, tamaño y si estaba maximizada.
/// Posición, tamaño y si estaba maximizada.
type Lugar = (PhysicalPosition<i32>, PhysicalSize<u32>, bool);
static LUGAR: Mutex<Option<Lugar>> = Mutex::new(None);
static ABRIENDO: AtomicBool = AtomicBool::new(false);

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(w: isize, texto: *const u16, titulo: *const u16, tipo: u32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn AttachConsole(pid: u32) -> i32;
}

/// El programa no tiene consola propia: para las órdenes usa la de quien lo llamó.
pub fn consola() {
    unsafe { AttachConsole(u32::MAX) };
}

fn cartel(texto: &str) {
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, w(texto).as_ptr(), w(NOMBRE).as_ptr(), 0x30) };
}

/// Los links de afuera se abren en el navegador de siempre.
fn en_navegador(u: &Url) {
    if ["http", "https", "mailto"].contains(&u.scheme()) {
        let _ = programa("rundll32")
            .args(["url.dll,FileProtocolHandler", u.as_str()])
            .spawn();
    }
}

fn crear(app: &AppHandle) -> tauri::Result<()> {
    let url: Url = format!("http://localhost:{}/", lugares::puerto())
        .parse()
        .expect("dirección local");
    let propio = url.clone();
    let w = WebviewWindowBuilder::new(app, "panel", WebviewUrl::External(url))
        .title(NOMBRE)
        .inner_size(1360.0, 860.0)
        .min_inner_size(420.0, 520.0)
        .background_color(tauri::window::Color(8, 17, 31, 255))
        .zoom_hotkeys_enabled(true)
        .visible(false)
        .on_navigation(move |u| {
            let adentro =
                u.origin() == propio.origin() || ["about", "blob", "data"].contains(&u.scheme());
            if !adentro {
                en_navegador(u);
            }
            adentro
        })
        .on_new_window(|u, _| {
            en_navegador(&u);
            NewWindowResponse::Deny
        })
        .build()?;
    match *LUGAR.lock().unwrap() {
        Some((p, t, max)) => {
            w.set_position(p)?;
            w.set_size(t)?;
            if max {
                w.maximize()?;
            }
        }
        None => w.maximize()?,
    }
    w.show()?;
    w.set_focus()
}

/// Aparte del hilo principal: crear una ventana desde un evento lo traba.
fn mostrar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("panel") {
        let _ = w
            .unminimize()
            .and_then(|()| w.show())
            .and_then(|()| w.set_focus());
        return;
    }
    if ABRIENDO.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(e) = crear(&app) {
            cartel(&format!(
                "No se pudo abrir la ventana: {e}\n\nEl panel igual anda en http://localhost:{}",
                lugares::puerto()
            ));
        }
        ABRIENDO.store(false, Ordering::SeqCst);
    });
}

fn con_windows() -> bool {
    programa("reg")
        .args(["query", CLAVE_INICIO, "/v", "Ventaviva"])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn poner_con_windows(si: bool) {
    let mut c = programa("reg");
    if si {
        let exe = std::env::current_exe().unwrap_or_default();
        c.args([
            "add",
            CLAVE_INICIO,
            "/v",
            "Ventaviva",
            "/t",
            "REG_SZ",
            "/f",
            "/d",
        ])
        .arg(format!("\"{}\" --oculto", exe.display()));
    } else {
        c.args(["delete", CLAVE_INICIO, "/v", "Ventaviva", "/f"]);
    }
    let _ = c.output();
}

fn bandeja(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, t: &str| MenuItem::with_id(app, id, t, true, None::<&str>);
    let inicio = CheckMenuItem::with_id(
        app,
        "inicio",
        "Arrancar con Windows",
        true,
        con_windows(),
        None::<&str>,
    )?;
    let raya = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &item("abrir", "Abrir el panel")?,
            &item("actualizar", "Actualizar ahora")?,
            &raya,
            &inicio,
            &item("salir", "Salir")?,
        ],
    )?;
    TrayIconBuilder::with_id("ventaviva")
        .icon(app.default_window_icon().cloned().expect("ícono"))
        .tooltip(NOMBRE)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, e| match e.id.as_ref() {
            "abrir" => mostrar(app),
            "actualizar" => {
                std::thread::spawn(|| negocio::actualizar(Consejos::SiToca, false)); // si falla, el motivo queda en el registro
            }
            "inicio" => {
                poner_con_windows(!con_windows());
                let _ = inicio.set_checked(con_windows());
            }
            "salir" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|t, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                mostrar(t.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn abrir(oculto: bool) {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|a| a == "--oculto") {
                mostrar(app);
            }
        }))
        .setup(move |app| {
            let l = match servidor::tomar() {
                Ok(l) => l,
                Err(e) => {
                    cartel(&format!("Otro programa está usando el lugar que necesita Ventaviva (el puerto {}). Cerralo y volvé a abrir este.\n\n({e})", lugares::puerto()));
                    std::process::exit(1);
                }
            };
            std::thread::spawn(|| {
                if let Err(e) = servidor::atender(l) {
                    cartel(&format!("La página del panel se cortó: {e}"));
                }
            });
            std::thread::spawn(|| negocio::ciclo());
            bandeja(app.handle())?;
            if !oculto {
                mostrar(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { .. } = e {
                let max = w.is_maximized().unwrap_or(false);
                if let (Ok(p), Ok(t), false) = (w.outer_position(), w.inner_size(), w.is_minimized().unwrap_or(false)) {
                    *LUGAR.lock().unwrap() = Some((p, t, max));
                }
            }
        })
        .build(tauri::generate_context!());
    match app {
        // sin código: se cerró la ventana, y el programa sigue en la bandeja
        Ok(app) => app.run(|_, e| {
            if let RunEvent::ExitRequested {
                api, code: None, ..
            } = e
            {
                api.prevent_exit();
            }
        }),
        Err(e) => cartel(&format!("No se pudo abrir el panel: {e}")),
    }
}
