//! Lo que cada lenguaje encuentra en un archivo, antes de cruzarlo con los demás.

use crate::modelo::Simbolo;

/// Trozo variable de una dirección: `/pedidos/${id}` se guarda como `/pedidos/{}`.
pub const HUECO: &str = "{}";

#[derive(Debug, Clone, Default)]
pub struct Importa {
    pub espec: String,
    /// (nombre en este archivo, nombre original). `default` y `*` son especiales.
    pub nombres: Vec<(String, String)>,
    pub linea: usize,
}

/// Dónde se cuelgan rutas: una variable (`router`) o el parámetro de una función (`rutasPedidos`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ambito {
    pub nombre: String,
    /// `const app = express()`: aquí empieza todo, sin prefijo.
    pub es_raiz: bool,
}

#[derive(Debug, Clone)]
pub struct RutaCruda {
    pub metodo: String,
    pub camino: String,
    pub ambito: Ambito,
    /// Prefijo ya conocido dentro del mismo archivo.
    pub prefijo: String,
    pub linea: usize,
    pub fin: usize,
}

#[derive(Debug, Clone)]
pub enum Hijo {
    /// `include_router(router)` o `app.use('/x', router)`
    Nombre(String),
    /// `include_router(venta.router)`
    Miembro(String, String),
    /// Dentro de un bucle: se sabe el atributo (`.router`) pero no el módulo.
    Cualquiera(String),
}

#[derive(Debug, Clone)]
pub struct Montaje {
    pub padre: Ambito,
    pub prefijo: String,
    pub hijo: Hijo,
}

/// Dirección escrita como texto suelto: `Cola.guardar("venta", "/api/ventas", …)`.
pub const TEXTO: &str = "(texto)";

#[derive(Debug, Clone)]
pub struct Llamada {
    pub metodo: Option<String>,
    /// `api.subir`: para buscar el método en el envoltorio.
    pub funcion: String,
    pub camino: String,
    pub linea: usize,
    /// Es claramente una petición (`fetch`, `api.get`), no un texto que parece dirección.
    pub segura: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Hechos {
    pub importa: Vec<Importa>,
    /// `export { x } from './y'`: (nombre que sale, nombre original, de dónde).
    pub reexporta: Vec<(String, String, String)>,
    pub exporta_por_defecto: Option<String>,
    pub simbolos: Vec<Simbolo>,
    pub rutas: Vec<RutaCruda>,
    pub montajes: Vec<Montaje>,
    pub llamadas: Vec<Llamada>,
    /// `api.subir` → `POST`
    pub envoltorios: Vec<(String, String)>,
    /// Plantillas que arma o incluye: (nombre, línea).
    pub plantillas: Vec<(String, usize)>,
    pub externos: Vec<(String, usize)>,
    /// Tablas que crea este archivo: (nombre, línea).
    pub tablas: Vec<(String, usize)>,
    /// Clase del modelo → tabla, para Python: `Venta` → `ventas`.
    pub modelos: Vec<(String, String)>,
    pub nota_autor: Option<String>,
    pub usa_react: bool,
    pub usa_navegador: bool,
    pub en_servidor: bool,
}

pub fn dominio(texto: &str) -> Option<String> {
    let resto = texto.strip_prefix("https://").or_else(|| texto.strip_prefix("http://"))?;
    let host = resto.split(['/', '?', '#', ':']).next()?.to_ascii_lowercase();
    let valido = host.contains('.')
        && !host.starts_with("127.")
        && !host.contains('{')
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && !matches!(host.as_str(), "www.w3.org" | "schema.org" | "example.com" | "json-schema.org");
    valido.then_some(host)
}

/// Deja una dirección lista para comparar: sin dominio propio, sin `?…` y sin `/` al final.
pub fn limpiar_camino(crudo: &str) -> Option<String> {
    let mut c = crudo.trim();
    for local in ["http://localhost", "http://127.0.0.1"] {
        if let Some(resto) = c.strip_prefix(local) {
            c = resto.find('/').map_or("/", |i| &resto[i..]);
        }
    }
    // `${API}/pedidos`: la base es una variable, el resto es la dirección.
    if let Some(resto) = c.strip_prefix(HUECO)
        && resto.starts_with('/')
    {
        c = resto;
    }
    if !c.starts_with('/') || c.starts_with("//") {
        return None;
    }
    let c = c.split(['?', '#']).next().unwrap_or(c);
    let mut tramos: Vec<String> = c.split('/').map(str::to_owned).collect();
    // `/pedidos${filtros}`: lo que va pegado al final son filtros, no parte de la dirección.
    if let Some(ultimo) = tramos.last_mut()
        && ultimo != HUECO
        && let Some(antes) = ultimo.strip_suffix(HUECO)
        && !antes.contains(HUECO)
        && !antes.ends_with(['-', '_', '.'])
    {
        *ultimo = antes.to_owned();
    }
    let unido = tramos.join("/");
    let unido = if unido.len() > 1 { unido.trim_end_matches('/') } else { &unido };
    if unido.contains(char::is_whitespace) || unido.len() > 300 {
        return None;
    }
    Some(if unido.is_empty() { "/".into() } else { unido.to_owned() })
}

pub fn unir(prefijo: &str, camino: &str) -> String {
    let a = prefijo.trim_end_matches('/');
    let b = camino.trim_matches('/');
    let todo = if b.is_empty() { a.to_owned() } else { format!("{a}/{b}") };
    if todo.is_empty() {
        "/".into()
    } else if todo.starts_with('/') {
        todo
    } else {
        format!("/{todo}")
    }
}

/// Primer comentario, recortado a una idea.
pub fn recortar_nota(texto: &str) -> Option<String> {
    let mut lineas = Vec::new();
    for l in texto.lines() {
        let l = l.trim().trim_start_matches(['/', '*', '#', '"', '\'', '!', '-', '=']).trim();
        let l = l.trim_end_matches("*/").trim_end_matches("\"\"\"").trim();
        if l.is_empty() || l.starts_with('|') {
            if lineas.is_empty() {
                continue;
            }
            break;
        }
        lineas.push(l.to_owned());
    }
    let nota = lineas.join(" ");
    let aburrida = ["eslint", "@ts-", "prettier", "coding:", "license", "copyright", "usr/bin", "generated"]
        .iter()
        .any(|p| nota.to_ascii_lowercase().contains(p));
    if nota.chars().count() < 12 || aburrida {
        return None;
    }
    if nota.chars().count() <= 320 {
        return Some(nota);
    }
    let corta: String = nota.chars().take(317).collect();
    Some(format!("{}…", corta.trim_end()))
}
