//! El servidor contestado como lo haría una IA: mensajes JSON-RPC, uno por línea.

use mapa_codigo_mcp::{Servidor, responder};
use serde_json::{Value, json};

fn tienda() -> String {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../casos/tienda").canonicalize().unwrap().to_string_lossy().into_owned()
}

fn usar(s: &mut Servidor, herramienta: &str, args: Value) -> (String, bool) {
    let pedido = json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": herramienta, "arguments": args}});
    let r = responder(s, &pedido.to_string()).unwrap();
    assert_eq!(r["id"], 7);
    (r["result"]["content"][0]["text"].as_str().unwrap().to_owned(), r["result"]["isError"].as_bool().unwrap())
}

#[test]
fn saluda_y_lista_sus_herramientas() {
    let mut s = Servidor::default();
    let hola = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "prueba", "version": "1"}}});
    let r = responder(&mut s, &hola.to_string()).unwrap();
    assert_eq!(r["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(r["result"]["serverInfo"]["name"], "mapa-codigo");
    // Las notificaciones no llevan respuesta.
    assert!(responder(&mut s, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
    let r = responder(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
    let nombres: Vec<&str> = r["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(nombres, ["listar_proyectos", "abrir_proyecto", "mapa", "leer_archivo", "recorrido", "buscar"]);
    let r = responder(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"no/existe"}"#).unwrap();
    assert_eq!(r["error"]["code"], -32601);
}

#[test]
fn explica_un_proyecto_de_la_pc() {
    let mut s = Servidor::default();
    let (t, error) = usar(&mut s, "abrir_proyecto", json!({"proyecto": tienda()}));
    assert!(!error, "{t}");
    assert!(t.contains("Pantallas: web/src/paginas/Pedidos.tsx"), "{t}");
    assert!(t.contains("leer en este orden: web/src/paginas/Pedidos.tsx → GET /api/panel/pedidos (dirección) → api/src/modulos/pedidos.ts"), "{t}");

    let (t, _) = usar(&mut s, "mapa", json!({"proyecto": tienda()}));
    assert!(t.contains("- POST /api/tienda/pedidos → api/src/modulos/pedidos.ts:12 · tablas pedidos"), "{t}");
    assert!(t.contains("Front pide datos a APIs"), "{t}");

    let (t, _) = usar(&mut s, "leer_archivo", json!({"proyecto": tienda(), "archivo": "api/src/modulos/pedidos.ts"}));
    assert!(t.starts_with("<material>") && t.contains("   6| async function guardarPedido"), "{t}");

    let (t, _) = usar(&mut s, "recorrido", json!({"proyecto": tienda(), "direccion": "get  /api/panel/pedidos"}));
    assert!(t.contains("GET /api/panel/pedidos la atiende api/src/modulos/pedidos.ts:17"), "{t}");
    assert!(t.contains("La usan: web/src/paginas/Pedidos.tsx:7"), "{t}");

    let (t, _) = usar(&mut s, "buscar", json!({"proyecto": tienda(), "texto": "pedido"}));
    assert!(t.contains("guardarPedido (función) en api/src/modulos/pedidos.ts:6"), "{t}");
}

#[test]
fn no_entrega_claves() {
    let mut s = Servidor::default();
    let (t, error) = usar(&mut s, "leer_archivo", json!({"proyecto": tienda(), "archivo": "api/.env.produccion"}));
    assert!(error && t.contains("claves"), "{t}");
    let (t, error) = usar(&mut s, "leer_archivo", json!({"proyecto": tienda(), "archivo": "../../secreto.txt"}));
    assert!(error && t.contains("no es un archivo del proyecto"), "{t}");
}

/// El programa de verdad, con una organización bloqueada: se corta antes de preguntar nada a GitHub.
#[test]
fn respeta_las_organizaciones_bloqueadas() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_mapa-codigo-mcp"))
        .env("MAPA_CODIGO_BLOQUEAR", "mi-trabajo")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    for nombre in ["mi-trabajo/lo-que-sea", "https://github.com/Mi-Trabajo/otro"] {
        let p = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "abrir_proyecto", "arguments": {"proyecto": nombre}}});
        writeln!(entrada, "{p}").unwrap();
    }
    drop(entrada);
    let salida = String::from_utf8(hijo.wait_with_output().unwrap().stdout).unwrap();
    let respuestas: Vec<Value> = salida.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(respuestas.len(), 2);
    for r in respuestas {
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("bloqueados en esta computadora"), "{r}");
    }
}
