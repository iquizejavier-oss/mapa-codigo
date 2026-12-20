//! SQL: qué tablas crea.

use crate::hechos::{Hechos, recortar_nota};
use crate::modelo::Simbolo;
use regex::Regex;
use std::sync::LazyLock;

static CREA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?im)^\s*create\s+table\s+(?:if\s+not\s+exists\s+)?(?:["`]?\w+["`]?\.)?["`]?(\w+)"#).unwrap()
});

pub fn extraer(texto: &str) -> Hechos {
    let mut h = Hechos::default();
    let comentario: String = texto
        .lines()
        .take_while(|l| l.trim().is_empty() || l.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n");
    h.nota_autor = recortar_nota(&comentario);
    for c in CREA.captures_iter(texto) {
        let m = c.get(1).unwrap();
        let linea = texto[..m.start()].matches('\n').count() + 1;
        let largo = texto[m.start()..].find(';').map_or(0, |i| texto[m.start()..m.start() + i].matches('\n').count());
        h.tablas.push((m.as_str().to_owned(), linea));
        h.simbolos.push(Simbolo { nombre: m.as_str().into(), tipo: "tabla".into(), linea, fin: linea + largo });
    }
    h
}
