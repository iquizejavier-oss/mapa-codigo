//! Imágenes del proyecto, para verlas en la pestaña Código. Se leen en la PC y nunca se envían a una IA.

use crate::inventario::{extension, ubicar};
use crate::modelo::Archivo;
use anyhow::{Result, bail};
use std::path::Path;

/// Las que se pueden ver. Letras, PDF y videos siguen sin mostrarse.
const TIPOS: &[(&str, &str)] = &[
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("avif", "image/avif"),
    ("bmp", "image/bmp"),
    ("ico", "image/x-icon"),
    ("svg", "image/svg+xml"),
];

/// Más pesadas que esto no se cargan: harían lenta la ventana.
pub const MAX_BYTES: u64 = 20 * 1024 * 1024;

pub fn es_imagen(id: &str) -> bool {
    tipo(id).is_some()
}

fn tipo(id: &str) -> Option<&'static str> {
    let e = extension(id);
    TIPOS.iter().find(|(x, _)| *x == e).map(|(_, t)| *t)
}

/// La imagen como dirección `data:`, para un `<img>`. Un `<img>` solo dibuja: no ejecuta nada de lo
/// que la imagen traiga dentro, tampoco el código que pueda tener un SVG.
pub fn leer(raiz: &Path, f: &Archivo) -> Result<String> {
    let Some(tipo) = tipo(&f.id) else {
        bail!("Este archivo no es una imagen que se pueda mostrar.");
    };
    if f.sensible {
        bail!("Este archivo puede tener claves, así que no se muestra.");
    }
    let camino = ubicar(raiz, &f.id)?;
    let bytes = std::fs::metadata(&camino)?.len();
    if bytes > MAX_BYTES {
        bail!("La imagen pesa {} MB: es demasiado grande para mostrarla aquí.", bytes / (1024 * 1024));
    }
    Ok(format!("data:{tipo};base64,{}", base64(&std::fs::read(&camino)?)))
}

fn base64(datos: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(datos.len().div_ceil(3) * 4);
    for trozo in datos.chunks(3) {
        let n = trozo.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            s.push(if i <= trozo.len() { LETRAS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn codifica_como_el_estandar() {
        for (entra, sale) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(entra.as_bytes()), sale);
        }
        assert_eq!(base64(&[0xff, 0xfe, 0x00]), "//4A");
    }

    #[test]
    fn reconoce_las_imagenes() {
        assert!(es_imagen("web/public/Logo.PNG") && es_imagen("a/b.svg") && es_imagen("x.jpeg"));
        assert!(!es_imagen("letra.woff2") && !es_imagen("manual.pdf") && !es_imagen("png") && !es_imagen("app.ts"));
    }
}
