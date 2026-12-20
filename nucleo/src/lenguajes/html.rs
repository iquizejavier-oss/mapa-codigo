//! HTML y plantillas Jinja. Con expresiones regulares: la mezcla de HTML, Jinja y JavaScript
//! no la entiende bien ninguna gramática, y aquí solo interesan los enlaces.

use crate::hechos::*;
use regex::Regex;
use std::sync::LazyLock;

macro_rules! re {
    ($n:ident, $p:expr) => {
        static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($p).unwrap());
    };
}

re!(INCLUYE, r#"\{%-?\s*(?:extends|include|import|from)\s+["']([^"']+)["']"#);
re!(FORM, r#"(?is)<form\b[^>]*>"#);
re!(ACCION, r#"(?is)\baction\s*=\s*(?:"([^"]*)"|'([^']*)')"#);
re!(METODO, r#"(?is)\bmethod\s*=\s*["']?(\w+)"#);
re!(ENLACE, r#"(?i)(?:\s(href|src|hx-(get|post|put|patch|delete)|formaction))\s*=\s*(?:"([^"]*)"|'([^']*)')"#);
re!(FETCH, r#"fetch\(\s*(?:"([^"\n]*)"|'([^'\n]*)'|`([^`\n]*)`)\s*(,\s*\{[^}]{0,300})?"#);
re!(METODO_JS, r#"method\s*:\s*["'](\w+)["']"#);
re!(SUELTO, r#"["'`](/[A-Za-z][^"'`\s<>]*)["'`]"#);
re!(SUMA_MEDIO, r#"["']\s*\+\s*[^"'+;,\n]+?\s*\+\s*["']"#);
re!(SUMA_FINAL, r#"["']\s*\+\s*[(\w$]"#);
re!(SALIDA, r"(?s)\{\{.*?\}\}|\$\{[^}]*\}");
re!(BLOQUE, r"(?s)\{%.*?%\}");
re!(NOTA, r"(?s)^\s*(?:\{#(.*?)#\}|<!--(.*?)-->)");

/// `/venta/{{ v.id }}` → `/venta/{}`
fn normalizar(crudo: &str) -> Option<String> {
    let s = SALIDA.replace_all(crudo, HUECO);
    limpiar_camino(&BLOQUE.replace_all(&s, ""))
}

pub fn extraer(texto: &str) -> Hechos {
    let mut h = Hechos { usa_navegador: true, ..Hechos::default() };
    let inicios: Vec<usize> = std::iter::once(0).chain(texto.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let linea = |byte: usize| inicios.partition_point(|i| *i <= byte);
    let alguno = |c: &regex::Captures, grupos: &[usize]| -> String {
        grupos.iter().find_map(|g| c.get(*g)).map(|m| m.as_str().to_owned()).unwrap_or_default()
    };

    if let Some(c) = NOTA.captures(texto) {
        h.nota_autor = recortar_nota(&alguno(&c, &[1, 2]));
    }
    for c in INCLUYE.captures_iter(texto) {
        h.plantillas.push((c[1].to_owned(), linea(c.get(0).unwrap().start())));
    }
    for m in FORM.find_iter(texto) {
        let Some(a) = ACCION.captures(m.as_str()) else {
            continue;
        };
        let metodo = METODO.captures(m.as_str()).map_or("GET".into(), |x| x[1].to_ascii_uppercase());
        if let Some(camino) = normalizar(&alguno(&a, &[1, 2])) {
            h.llamadas.push(Llamada {
                metodo: Some(metodo),
                funcion: "form".into(),
                camino,
                linea: linea(m.start()),
                segura: true,
            });
        }
    }
    for c in ENLACE.captures_iter(texto) {
        let crudo = alguno(&c, &[3, 4]);
        let atributo = c[1].to_ascii_lowercase();
        let l = linea(c.get(0).unwrap().start());
        if atributo == "src" && crudo.ends_with(".js") && !crudo.starts_with("http") {
            h.importa.push(Importa { espec: crudo.clone(), nombres: vec![], linea: l });
        }
        if atributo == "href"
            && crudo.split('?').next().is_some_and(|x| x.ends_with(".css"))
            && !crudo.starts_with("http")
        {
            h.importa.push(Importa { espec: crudo.clone(), nombres: vec![], linea: l });
        }
        if atributo == "src"
            && let Some(d) = dominio(&crudo)
        {
            h.externos.push((d, l));
        }
        let metodo = match c.get(2) {
            Some(m) => m.as_str().to_ascii_uppercase(),
            None if atributo == "formaction" => "POST".into(),
            None => "GET".into(),
        };
        if let Some(camino) = normalizar(&crudo) {
            let segura = c.get(2).is_some();
            h.llamadas.push(Llamada { metodo: Some(metodo), funcion: String::new(), camino, linea: l, segura });
        }
    }
    for c in FETCH.captures_iter(texto) {
        let opciones = c.get(4).map_or("", |m| m.as_str());
        let metodo = METODO_JS.captures(opciones).map_or("GET".into(), |m| m[1].to_ascii_uppercase());
        if let Some(camino) = normalizar(&alguno(&c, &[1, 2, 3])) {
            h.llamadas.push(Llamada {
                metodo: Some(metodo),
                funcion: "fetch".into(),
                camino,
                linea: linea(c.get(0).unwrap().start()),
                segura: true,
            });
        }
    }
    // Lo demás que parece dirección: `data-url="/…"`, `api("/…")`, `"/ventas/" + id + "/anular"`.
    for (i, renglon) in texto.lines().enumerate() {
        if !renglon.contains('/') {
            continue;
        }
        let s = SALIDA.replace_all(renglon, HUECO);
        let s = SUMA_MEDIO.replace_all(&s, HUECO);
        let s = SUMA_FINAL.replace_all(&s, "{}\" ");
        for c in SUELTO.captures_iter(&s) {
            let Some(camino) = normalizar(&c[1]).filter(|c| c.len() > 1) else {
                continue;
            };
            if h.llamadas.iter().any(|l| l.linea == i + 1 && l.camino == camino) {
                continue;
            }
            h.llamadas.push(Llamada { metodo: None, funcion: TEXTO.into(), camino, linea: i + 1, segura: false });
        }
    }
    h
}
