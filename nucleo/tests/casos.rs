use nucleo::modelo::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn caso(nombre: &str) -> Analisis {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../casos").join(nombre);
    nucleo::analizar(&raiz, nombre, &BTreeMap::new()).unwrap()
}

fn rutas(a: &Analisis) -> Vec<&str> {
    a.rutas.iter().map(|r| r.id.as_str()).collect()
}

fn archivo<'a>(a: &'a Analisis, id: &str) -> &'a Archivo {
    a.archivos.iter().find(|f| f.id == id).unwrap_or_else(|| panic!("falta {id}"))
}

fn ruta<'a>(a: &'a Analisis, id: &str) -> &'a Ruta {
    a.rutas.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("falta {id}"))
}

/// Solo las conexiones confirmadas.
fn une(a: &Analisis, desde: &str, hacia: &str, tipo: TipoConexion) -> bool {
    a.conexiones.iter().any(|c| c.desde == desde && c.hacia == hacia && c.tipo == tipo && c.confirmada)
}

#[test]
fn fastify_arma_el_prefijo_por_funcion() {
    let a = caso("tienda");
    assert_eq!(
        rutas(&a),
        [
            "POST /api/panel/auth/entrar",
            "GET /api/panel/pedidos",
            "GET /api/panel/pedidos/:id",
            "POST /api/panel/pedidos/:id/aprobar",
            "POST /api/panel/pedidos/:id/foto",
            "POST /api/panel/pedidos/:id/rechazar",
            "GET /api/panel/pedidos/contador",
            "POST /api/tienda/pedidos",
            "GET /api/tienda/pedidos/:token",
            "GET /fotos/:archivo",
        ]
    );
    assert!(a.rutas.iter().all(|r| r.confirmada));
}

#[test]
fn el_front_se_conecta_con_su_api() {
    let a = caso("tienda");
    let p = "web/src/paginas/Pedidos.tsx";
    for r in [
        "GET /api/panel/pedidos",
        "GET /api/panel/pedidos/:id",
        "GET /api/panel/pedidos/contador",
        "POST /api/panel/pedidos/:id/foto",
    ] {
        assert!(une(&a, p, r, TipoConexion::Llama), "{r}");
    }
    assert!(une(&a, p, "web/src/lib/api.ts", TipoConexion::Importa));
    assert!(une(&a, p, "web/src/componentes/Boton.tsx", TipoConexion::Importa));
    assert!(une(&a, p, "wa.me", TipoConexion::Externo));
    assert!(une(&a, "api/src/app.ts", "api/src/modulos/pedidos.ts", TipoConexion::Importa));
}

#[test]
fn lo_que_no_se_sabe_queda_sin_confirmar() {
    let a = caso("tienda");
    let p = "web/src/paginas/Pedidos.tsx";
    for r in ["POST /api/panel/pedidos/:id/aprobar", "POST /api/panel/pedidos/:id/rechazar"] {
        assert!(a.conexiones.iter().any(|c| c.desde == p && c.hacia == r && !c.confirmada), "{r}");
    }
    assert_eq!(a.llamadas_sueltas.len(), 1);
    assert_eq!(a.llamadas_sueltas[0].camino, "/api/panel/no-existe");
}

#[test]
fn sigue_el_pedido_hasta_la_tabla() {
    let a = caso("tienda");
    let r = ruta(&a, "POST /api/tienda/pedidos");
    assert_eq!(r.tablas, ["pedidos"]);
    let pasos: Vec<&str> = r.pasos.iter().map(|p| p.simbolo.as_str()).collect();
    assert_eq!(pasos, ["guardarPedido", "consultar"]);
    assert_eq!(ruta(&a, "GET /api/panel/pedidos").tablas, ["clientes", "pedidos"]);
}

#[test]
fn clasifica_y_aparta() {
    let a = caso("tienda");
    for (id, parte) in [
        ("api/src/app.ts", Parte::Back),
        ("api/src/db/base.ts", Parte::Back),
        ("api/migraciones/001_inicial.sql", Parte::Datos),
        ("api/test/app.test.ts", Parte::Pruebas),
        ("api/package.json", Parte::Config),
        ("web/src/lib/api.ts", Parte::Front),
        ("web/src/paginas/Pedidos.tsx", Parte::Front),
        ("web/src/index.css", Parte::Front),
    ] {
        assert_eq!(archivo(&a, id).parte, parte, "{id}");
    }
    assert!(archivo(&a, "web/src/paginas/Pedidos.tsx").es_pantalla);
    assert!(archivo(&a, "api/src/modulos/pedidos.ts").declara_apis);
    assert!(archivo(&a, "api/.env.produccion").sensible);
    assert!(!archivo(&a, "api/.env.example").sensible);
    assert_eq!(
        archivo(&a, "api/src/app.ts").nota_autor.as_deref(),
        Some("Arma el servidor y publica las dos zonas: tienda y panel.")
    );
    let fuera: Vec<&str> = a.apartados.iter().map(|x| x.camino.as_str()).collect();
    assert_eq!(fuera, ["web/dist", "web/src/minificado.js"]);
    assert_eq!(a.tecnologias, ["React", "Vite", "Fastify", "PostgreSQL"]);
}

#[test]
fn las_correcciones_mandan() {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../casos/tienda");
    let c = BTreeMap::from([("web/src/lib/api.ts".to_owned(), Parte::Back)]);
    let a = nucleo::analizar(&raiz, "x", &c).unwrap();
    let f = archivo(&a, "web/src/lib/api.ts");
    assert!(f.corregido && f.parte == Parte::Back);
}

#[test]
fn fastapi_con_bucle_prefijos_y_plantillas() {
    let a = caso("ventas");
    assert_eq!(
        rutas(&a),
        [
            "GET /admin/informes",
            "POST /api/ventas",
            "POST /api/ventas/{venta_id}/anular",
            "POST /api/ventas/{venta_id}/revisada",
            "GET /robots.txt",
            "GET /salir",
            "POST /salir",
            "GET /vender",
            "GET /venta/{venta_id}"
        ]
    );
    assert!(a.rutas.iter().all(|r| r.confirmada));
    let vender = ruta(&a, "GET /vender");
    assert!(vender.es_pagina);
    assert_eq!(vender.plantillas, ["app/templates/vender.html"]);
    assert_eq!(ruta(&a, "POST /api/ventas").tablas, ["ventas"]);
    assert_eq!(ruta(&a, "GET /venta/{venta_id}").tablas, ["ventas"]);
    assert!(archivo(&a, "app/templates/vender.html").es_pantalla);
    assert!(!archivo(&a, "app/templates/base.html").es_pantalla);
}

#[test]
fn las_paginas_html_se_conectan() {
    let a = caso("ventas");
    let v = "app/templates/vender.html";
    assert!(une(&a, v, "POST /api/ventas", TipoConexion::Llama));
    assert!(une(&a, v, "GET /venta/{venta_id}", TipoConexion::Llama));
    assert!(une(&a, v, "app/templates/base.html", TipoConexion::Plantilla));
    assert!(une(&a, "app/templates/base.html", "app/static/cola.js", TipoConexion::Importa));
    assert!(une(&a, "app/templates/base.html", "app/static/estilo.css", TipoConexion::Importa));
    assert!(une(&a, "app/static/cola.js", "POST /api/ventas", TipoConexion::Llama));
    assert!(une(&a, "app/telegram.py", "api.telegram.org", TipoConexion::Externo));
    assert!(une(&a, "app/ventas.py", "app/models.py", TipoConexion::Importa));
}

#[test]
fn encuentra_direcciones_escritas_de_otras_formas() {
    let a = caso("ventas");
    let v = "app/templates/vender.html";
    assert!(une(&a, v, "POST /api/ventas/{venta_id}/revisada", TipoConexion::Llama), "data-url");
    assert!(une(&a, "app/static/cola.js", "POST /api/ventas/{venta_id}/anular", TipoConexion::Llama), "suma");
    assert!(une(&a, "app/rutas/venta.py", "GET /venta/{venta_id}", TipoConexion::Llama), "redirección");
    let dudosa = a.conexiones.iter().find(|c| c.desde == v && c.hacia == "POST /api/ventas/{venta_id}/anular").unwrap();
    assert!(!dudosa.confirmada, "con una condición no se sabe cuál de las dos es");
}

#[test]
fn next_usa_las_carpetas() {
    let a = caso("siguiente");
    assert_eq!(rutas(&a), ["GET /api/reto", "GET /archivos/:id"]);
    assert_eq!(archivo(&a, "lib/reto.ts").parte, Parte::Back);
    assert_eq!(archivo(&a, "lib/texto.ts").parte, Parte::Front);
    assert!(archivo(&a, "app/(publico)/personas/[id]/page.tsx").es_pantalla);
}

#[test]
fn express_con_require() {
    let a = caso("express");
    assert_eq!(rutas(&a), ["GET /api/clientes", "DELETE /api/clientes/:id"]);
    assert!(a.rutas.iter().all(|r| r.confirmada));
}

#[test]
fn muestra_imagenes_del_proyecto_sin_salirse_de_el() {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../casos/tienda");
    let a = caso("tienda");
    let archivo = |id: &str| a.archivos.iter().find(|f| f.id == id).unwrap().clone();
    let png = nucleo::imagen::leer(&raiz, &archivo("web/public/portada.png")).unwrap();
    assert!(png.starts_with("data:image/png;base64,iVBORw0KGgo"), "{}", &png[..40]);
    let svg = nucleo::imagen::leer(&raiz, &archivo("web/public/logo.svg")).unwrap();
    assert!(svg.starts_with("data:image/svg+xml;base64,"));
    assert!(nucleo::imagen::leer(&raiz, &archivo("web/src/index.css")).is_err());
    let mut afuera = archivo("web/public/portada.png");
    afuera.id = "../../README.md.png".into();
    assert!(nucleo::imagen::leer(&raiz, &afuera).is_err());
    let mut con_claves = archivo("web/public/portada.png");
    con_claves.sensible = true;
    assert!(nucleo::imagen::leer(&raiz, &con_claves).unwrap_err().to_string().contains("claves"));
}
