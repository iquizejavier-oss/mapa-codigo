//! `cargo run -p nucleo --example analizar -- <carpeta> [rutas|partes|json]`

use nucleo::modelo::{Parte, TipoConexion};
use std::collections::BTreeMap;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let carpeta = std::path::Path::new(args.first().expect("falta la carpeta"));
    let inicio = std::time::Instant::now();
    let nombre = carpeta.file_name().unwrap_or_default().to_string_lossy();
    let a = nucleo::analizar(carpeta, &nombre, &Default::default())?;
    match args.get(1).map(String::as_str) {
        Some("json") => println!("{}", serde_json::to_string(&a)?),
        Some("rutas") => {
            for r in &a.rutas {
                println!("{}{}", r.id, if r.confirmada { "" } else { "  (sin confirmar)" });
            }
        }
        Some("partes") => a.archivos.iter().for_each(|f| println!("{:?}\t{}\t{}", f.parte, f.id, f.motivo)),
        _ => {
            let mut partes: BTreeMap<Parte, usize> = BTreeMap::new();
            a.archivos.iter().for_each(|f| *partes.entry(f.parte).or_default() += 1);
            let mut tipos: BTreeMap<TipoConexion, usize> = BTreeMap::new();
            a.conexiones.iter().for_each(|c| *tipos.entry(c.tipo).or_default() += 1);
            let dudosas = a.rutas.iter().filter(|r| !r.confirmada).count();
            println!("== {} en {:?}", a.nombre, inicio.elapsed());
            println!("partes: {partes:?}\ntecnologías: {:?}", a.tecnologias);
            println!("rutas: {} ({dudosas} sin confirmar), tablas: {}", a.rutas.len(), a.tablas.len());
            println!("conexiones: {tipos:?}");
            for c in a.conexiones.iter().filter(|c| c.tipo == TipoConexion::Llama && !c.confirmada) {
                println!("  dudosa: {}:{} -> {}", c.desde, c.linea, c.hacia);
            }
            for l in &a.llamadas_sueltas {
                println!("  sin destino: {}:{} {:?} {}", l.archivo, l.linea, l.metodo, l.camino);
            }
            for x in &a.apartados {
                println!("  apartado: {} ({}) {}", x.camino, x.archivos, x.motivo);
            }
        }
    }
    Ok(())
}
