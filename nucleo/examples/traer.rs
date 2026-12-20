//! `cargo run -p nucleo --example traer -- [dueño/nombre] [actualizar]`
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first() {
        Some(n) => println!("{}", nucleo::repos::traer(n, args.get(1).is_some())?.display()),
        None => {
            for r in nucleo::repos::listar()? {
                println!("{}\t{}\t{}\tdescargado={}", r.nombre, r.lenguaje, r.actualizado, r.descargado);
            }
        }
    }
    Ok(())
}
