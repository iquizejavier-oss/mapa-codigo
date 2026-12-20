//! `mapa-codigo-mcp`: lo arranca la IA (Claude Desktop, Claude Code, Cursor…) y le habla por la entrada estándar.
//! Por la salida solo van respuestas MCP; los problemas se anotan en la salida de errores.

use std::io::{BufRead, Write};

fn main() {
    let mut servidor = mapa_codigo_mcp::Servidor::default();
    let stdin = std::io::stdin();
    let mut salida = std::io::stdout().lock();
    for linea in stdin.lock().lines() {
        let Ok(linea) = linea else { break };
        if linea.trim().is_empty() {
            continue;
        }
        if let Some(r) = mapa_codigo_mcp::responder(&mut servidor, &linea)
            && writeln!(salida, "{r}").and_then(|()| salida.flush()).is_err()
        {
            break;
        }
    }
}
