//! Un diario corto en `~/.mapa-codigo/registro.txt`: cuándo se abrió, por qué se cerró y qué falló.
//! No guarda nombres de proyectos ni código.

use nucleo::procesos::carpeta_datos;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Window, WindowEvent};

pub fn anotar(texto: &str) {
    let Ok(carpeta) = carpeta_datos() else { return };
    let _ = std::fs::create_dir_all(&carpeta);
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // Si no se puede escribir, el programa sigue: el diario es solo una ayuda.
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(carpeta.join("registro.txt")) {
        let _ = writeln!(f, "{ahora} [{}] {texto}", std::process::id());
    }
}

pub fn anotar_fallas() {
    let antes = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |falla| {
        anotar(&format!("falla: {falla}"));
        antes(falla);
    }));
}

pub fn evento(ventana: &Window, evento: &WindowEvent) {
    match evento {
        WindowEvent::CloseRequested { .. } => {
            // Con el cursor sobre la «X» la cerró la persona; si está en otro lado, fue el teclado u otro programa.
            let sobre_la_x = (|| {
                let (c, p, t) =
                    (ventana.cursor_position().ok()?, ventana.outer_position().ok()?, ventana.outer_size().ok()?);
                let derecha = f64::from(p.x) + f64::from(t.width);
                let alto = c.y - f64::from(p.y);
                Some((derecha - 80.0..=derecha).contains(&c.x) && (0.0..=60.0).contains(&alto))
            })();
            anotar(match sobre_la_x {
                Some(true) => "pidieron cerrar la ventana, con el cursor sobre la X",
                Some(false) => "pidieron cerrar la ventana, sin el cursor sobre la X",
                None => "pidieron cerrar la ventana",
            });
        }
        WindowEvent::Destroyed => anotar("la ventana se cerró"),
        _ => {}
    }
}
