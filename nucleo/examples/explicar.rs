//! `cargo run -p nucleo --example explicar -- <carpeta> [repo | parte back | archivo X | ruta "GET /x" | leer X | cuenta]`
use nucleo::explicar::{Objetivo, cuenta_claude, explicar, leer_paso_a_paso};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let carpeta = std::path::Path::new(args.first().expect("falta la carpeta"));
    let a = nucleo::analizar(carpeta, &carpeta.file_name().unwrap_or_default().to_string_lossy(), &Default::default())?;
    let id = || args.get(2).cloned().unwrap_or_default();
    match args.get(1).map(String::as_str) {
        Some("leer") => {
            println!("{}", serde_json::to_string_pretty(&leer_paso_a_paso(&a, &id())?)?);
            return Ok(());
        }
        Some("cuenta") => {
            println!("{}", serde_json::to_string(&cuenta_claude().map(|c| (c.entro, c.plan)))?);
            return Ok(());
        }
        _ => {}
    }
    let o = match args.get(1).map(String::as_str) {
        Some("parte") => Objetivo::Parte(serde_json::from_value(id().into())?),
        Some("archivo") => Objetivo::Archivo(id()),
        Some("ruta") => Objetivo::Ruta(id()),
        _ => Objetivo::Repo,
    };
    println!("{}", serde_json::to_string_pretty(&explicar(&a, &o)?)?);
    Ok(())
}
