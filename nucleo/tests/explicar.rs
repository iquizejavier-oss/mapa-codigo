use nucleo::explicar::{Explicacion, Objetivo, armar_pedido, armar_pedido_lectura, preguntar};
use nucleo::modelo::{Analisis, Parte};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn tienda() -> Analisis {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../casos/tienda");
    nucleo::analizar(&raiz, "tienda", &Default::default()).unwrap()
}

#[test]
fn lo_sensible_nunca_se_envia() {
    let a = tienda();
    let e = armar_pedido(&a, &Objetivo::Archivo("api/.env.produccion".into())).unwrap_err();
    assert!(e.to_string().contains("claves"));
    for o in [Objetivo::Repo, Objetivo::Parte(Parte::Config), Objetivo::Ruta("POST /api/tienda/pedidos".into())] {
        let t = armar_pedido(&a, &o).unwrap();
        assert!(!t.contains("no-debe-salir") && !t.contains(".env.produccion"), "{o:?}");
    }
}

#[test]
fn la_lectura_numera_las_lineas_y_respeta_lo_sensible() {
    let a = tienda();
    let t = armar_pedido_lectura(&a, "api/src/modulos/pedidos.ts").unwrap();
    assert!(t.contains("   6| async function guardarPedido"), "{t}");
    let rutas = t.lines().find(|l| l.starts_with("Direcciones que atiende:")).unwrap();
    assert!(rutas.contains("POST /api/tienda/pedidos") && rutas.contains("GET /api/panel/pedidos"), "{rutas}");
    assert!(armar_pedido_lectura(&a, "api/.env.produccion").unwrap_err().to_string().contains("claves"));
    assert!(armar_pedido_lectura(&a, "no/existe.ts").is_err());
}

#[test]
fn no_sale_de_la_carpeta_del_proyecto() {
    let mut a = tienda();
    let mut f = a.archivos[0].clone();
    f.id = "../ventas/requirements.txt".into();
    a.archivos.push(f);
    assert!(armar_pedido(&a, &Objetivo::Archivo("../ventas/requirements.txt".into())).is_err());
}

#[test]
fn la_ruta_lleva_el_codigo_de_sus_pasos() {
    let t = armar_pedido(&tienda(), &Objetivo::Ruta("POST /api/tienda/pedidos".into())).unwrap();
    assert!(t.contains("== guardarPedido en api/src/modulos/pedidos.ts"));
    assert!(t.contains("insert into pedidos"));
    assert!(t.starts_with("<material>") && t.ends_with("</material>"));
    assert_eq!(t.matches("</material>").count(), 1);
}

#[test]
fn si_claude_falta_lo_dice() {
    let e =
        preguntar::<Explicacion>(Path::new("no-existe-claude.exe"), "x", "{}", "", Duration::from_secs(5)).unwrap_err();
    assert!(e.to_string().contains("No se pudo abrir"), "{e}");
}

#[cfg(windows)]
#[test]
fn si_tarda_demasiado_lo_detiene() {
    use nucleo::procesos::{correr, preparar};
    use std::time::Instant;
    let inicio = Instant::now();
    let mut c = preparar(Path::new(r"C:\Windows\System32\ping.exe"));
    c.args(["-n", "20", "127.0.0.1"]);
    let e = correr(c, "", Duration::from_millis(400)).err().expect("debía detenerse");
    assert!(e.to_string().contains("Tardó"));
    assert!(inicio.elapsed() < Duration::from_secs(5));
}
