//! Decide a qué parte pertenece cada archivo y guarda el porqué.

use crate::hechos::Hechos;
use crate::inventario::extension;
use crate::modelo::Parte;
use std::collections::BTreeMap;

/// Lo que dice el `package.json` más cercano.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paquete {
    Front,
    Back,
    /// Next.js, Remix: la misma carpeta tiene pantallas y servidor.
    Mixto,
}

pub type Paquetes = BTreeMap<String, (Paquete, String)>;

pub fn leer_paquete(texto: &str) -> Option<(Paquete, String)> {
    let v: serde_json::Value = serde_json::from_str(texto).ok()?;
    let tiene = |n: &str| ["dependencies", "devDependencies"].iter().any(|g| v.get(g).and_then(|d| d.get(n)).is_some());
    let primero = |lista: &[&str]| lista.iter().find(|n| tiene(n)).map(|n| (*n).to_owned());
    if let Some(n) = primero(&["next", "@remix-run/react", "nuxt", "@sveltejs/kit", "astro"]) {
        return Some((Paquete::Mixto, n));
    }
    let front = primero(&["react", "vue", "svelte", "preact", "@angular/core", "vite"]);
    let back = primero(&["fastify", "express", "koa", "hono", "@nestjs/core"]);
    match (front, back) {
        (Some(f), Some(_)) => Some((Paquete::Mixto, f)),
        (Some(f), None) => Some((Paquete::Front, f)),
        (None, Some(b)) => Some((Paquete::Back, b)),
        _ => None,
    }
}

fn paquete_de<'a>(id: &str, paquetes: &'a Paquetes) -> Option<&'a (Paquete, String)> {
    let mut carpeta = id;
    loop {
        carpeta = carpeta.rsplit_once('/').map_or("", |(a, _)| a);
        if let Some(p) = paquetes.get(carpeta) {
            return Some(p);
        }
        if carpeta.is_empty() {
            return None;
        }
    }
}

const CARPETAS_PRUEBA: &[&str] =
    &["test", "tests", "__tests__", "e2e", "spec", "specs", "pruebas", "cypress", "playwright"];
const CARPETAS_DATOS: &[&str] = &["migrations", "migraciones", "datos", "data", "seeds", "prisma", "alembic"];
const CARPETAS_CONFIG: &[&str] = &[
    ".github",
    ".githooks",
    ".vscode",
    ".claude",
    ".husky",
    "despliegue",
    "deploy",
    "infra",
    "scripts",
    "herramientas",
    "tools",
];
const CARPETAS_FRONT: &[&str] = &[
    "web",
    "front",
    "frontend",
    "client",
    "cliente",
    "ui",
    "static",
    "public",
    "templates",
    "plantillas",
    "components",
    "componentes",
    "pages",
    "paginas",
    "styles",
    "estilos",
];
const CARPETAS_BACK: &[&str] =
    &["api", "back", "backend", "server", "servidor", "services", "servicios", "routes", "rutas", "controllers"];

pub fn clasificar(id: &str, h: &Hechos, paquetes: &Paquetes) -> (Parte, String) {
    let minusculas = id.to_ascii_lowercase();
    let mut tramos: Vec<&str> = minusculas.split('/').collect();
    let nombre = tramos.pop().unwrap_or("");
    let ext = extension(&minusculas);
    let ext = ext.as_str();
    let en = |lista: &[&str]| tramos.iter().find(|t| lista.contains(t)).map(|t| (*t).to_owned());
    let codigo = matches!(
        ext,
        "ts" | "tsx"
            | "mts"
            | "cts"
            | "js"
            | "jsx"
            | "mjs"
            | "cjs"
            | "py"
            | "rs"
            | "go"
            | "java"
            | "kt"
            | "php"
            | "rb"
            | "cs"
            | "c"
            | "cpp"
            | "cc"
            | "h"
            | "hpp"
            | "swift"
            | "dart"
            | "vue"
            | "svelte"
    );

    // 1. Pruebas
    let nombre_prueba = nombre.contains(".test.")
        || nombre.contains(".spec.")
        || nombre == "conftest.py"
        || nombre == "pytest.ini"
        || (ext == "py" && (nombre.starts_with("test_") || nombre.ends_with("_test.py")));
    if nombre_prueba {
        return (Parte::Pruebas, "El nombre indica que es una prueba automática".into());
    }
    if let Some(c) = en(CARPETAS_PRUEBA) {
        return (Parte::Pruebas, format!("Está en la carpeta de pruebas «{c}»"));
    }
    // 2. Documentos
    let es_requisitos = nombre.starts_with("requirements") && ext == "txt";
    if matches!(ext, "md" | "mdx" | "rst" | "pdf" | "docx")
        || (ext == "txt" && !es_requisitos)
        || nombre.starts_with("license")
    {
        return (Parte::Documentos, "Es un texto para leer, no código".into());
    }
    // 3. Datos
    if ext == "sql" {
        return (Parte::Datos, "Contiene instrucciones para la base de datos".into());
    }
    if !h.tablas.is_empty() {
        return (Parte::Datos, "Define las tablas donde se guarda la información".into());
    }
    if matches!(ext, "prisma" | "db" | "sqlite" | "sqlite3") {
        return (Parte::Datos, "Es parte de la base de datos".into());
    }
    if (codigo || matches!(ext, "json" | "csv"))
        && let Some(c) = en(CARPETAS_DATOS)
    {
        return (Parte::Datos, format!("Está en la carpeta de datos «{c}»"));
    }
    // 4. Configuración y despliegue
    let config = matches!(
        ext,
        "yml" | "yaml" | "toml" | "ini" | "cfg" | "sh" | "bash" | "ps1" | "bat" | "cmd" | "service" | "lock" | "conf"
    ) || nombre.starts_with('.')
        || nombre.starts_with("dockerfile")
        || nombre.starts_with("caddyfile")
        || nombre.contains(".config.")
        || nombre.starts_with("tsconfig")
        || nombre.ends_with(".d.ts")
        || es_requisitos
        || matches!(nombre, "package.json" | "package-lock.json" | "makefile" | "procfile" | "components.json");
    if config {
        return (Parte::Config, "Ajusta cómo se arma, se revisa o se publica el proyecto".into());
    }
    if let Some(c) = en(CARPETAS_CONFIG) {
        return (Parte::Config, format!("Está en «{c}»: herramientas para quien mantiene el proyecto"));
    }
    // 5. Por contenido
    if !h.rutas.is_empty() {
        return (Parte::Back, "Declara direcciones (APIs) que atienden pedidos".into());
    }
    if h.en_servidor && !h.usa_navegador {
        return (Parte::Back, "Usa herramientas que solo existen en el servidor".into());
    }
    if matches!(ext, "html" | "htm" | "jinja" | "j2") {
        return (Parte::Front, "Es una página o parte de una página".into());
    }
    if matches!(ext, "css" | "scss" | "sass" | "less") {
        return (Parte::Front, "Define colores, tamaños y estilo visual".into());
    }
    if matches!(
        ext,
        "svg"
            | "png"
            | "jpg"
            | "jpeg"
            | "webp"
            | "gif"
            | "ico"
            | "avif"
            | "woff"
            | "woff2"
            | "ttf"
            | "otf"
            | "mp4"
            | "webm"
    ) {
        return (Parte::Front, "Imagen, video o letra que se ve en pantalla".into());
    }
    if matches!(ext, "tsx" | "jsx" | "vue" | "svelte" | "swift" | "dart") || h.usa_react {
        return (Parte::Front, "Dibuja pantallas o partes de pantallas".into());
    }
    if h.usa_navegador && matches!(ext, "js" | "ts" | "mjs") {
        return (Parte::Front, "Trabaja dentro del navegador".into());
    }
    if matches!(ext, "py" | "rs" | "go" | "java" | "kt" | "php" | "rb" | "cs" | "c" | "cpp" | "cc" | "h" | "hpp") {
        return (Parte::Back, "Lógica que corre en el servidor o en la computadora".into());
    }
    // 6. Por el paquete más cercano y por carpeta
    if codigo {
        match paquete_de(id, paquetes) {
            Some((Paquete::Front, n)) => {
                return (Parte::Front, format!("Su proyecto usa {n}, que es de pantallas"));
            }
            Some((Paquete::Back, n)) => {
                return (Parte::Back, format!("Su proyecto usa {n}, que es de servidor"));
            }
            _ => {}
        }
    }
    if let Some(c) = en(CARPETAS_FRONT) {
        return (Parte::Front, format!("Está en la carpeta «{c}»"));
    }
    if let Some(c) = en(CARPETAS_BACK) {
        return (Parte::Back, format!("Está en la carpeta «{c}»"));
    }
    if matches!(ext, "json" | "csv") && paquete_de(id, paquetes).is_some_and(|p| p.0 == Paquete::Front) {
        return (Parte::Front, "Datos fijos que usan las pantallas".into());
    }
    (Parte::Otros, "No hay pistas claras de a qué parte pertenece".into())
}

/// Grupo al que pertenece dentro de su parte: la carpeta, hasta tres niveles.
pub fn modulo(id: &str) -> String {
    match id.rsplit_once('/') {
        Some((carpeta, _)) => carpeta.split('/').take(3).collect::<Vec<_>>().join("/"),
        None => "(raíz)".into(),
    }
}
