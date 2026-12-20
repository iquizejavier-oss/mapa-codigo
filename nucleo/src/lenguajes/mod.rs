pub mod html;
pub mod python;
pub mod sql;
pub mod typescript;

use crate::hechos::Hechos;
use crate::inventario::extension;

pub fn nombre(id: &str) -> &'static str {
    let archivo = id.rsplit('/').next().unwrap_or(id);
    match extension(id).as_str() {
        "ts" | "mts" | "cts" => "TypeScript",
        "tsx" => "TypeScript (React)",
        "js" | "mjs" | "cjs" => "JavaScript",
        "jsx" => "JavaScript (React)",
        "py" => "Python",
        "html" | "htm" | "jinja" | "j2" => "HTML",
        "css" | "scss" | "sass" | "less" => "CSS",
        "sql" => "SQL",
        "json" | "jsonc" | "webmanifest" => "JSON",
        "md" | "mdx" => "Markdown",
        "yml" | "yaml" => "YAML",
        "toml" => "TOML",
        "sh" | "bash" => "Shell",
        "ps1" | "bat" | "cmd" => "Script de Windows",
        "rs" => "Rust",
        "go" => "Go",
        "java" => "Java",
        "kt" => "Kotlin",
        "php" => "PHP",
        "rb" => "Ruby",
        "cs" => "C#",
        "c" | "h" => "C",
        "cpp" | "hpp" | "cc" => "C++",
        "swift" => "Swift",
        "dart" => "Dart",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "svg" | "png" | "jpg" | "jpeg" | "webp" | "gif" | "ico" | "avif" => "Imagen",
        "woff" | "woff2" | "ttf" | "otf" => "Letra",
        "txt" => "Texto",
        _ if archivo.starts_with("Dockerfile") => "Docker",
        _ => "Otro",
    }
}

pub fn extraer(id: &str, texto: &str) -> Hechos {
    match extension(id).as_str() {
        "ts" | "mts" | "cts" | "tsx" | "js" | "mjs" | "cjs" | "jsx" => typescript::extraer(id, texto),
        "py" => python::extraer(texto),
        "html" | "htm" | "jinja" | "j2" => html::extraer(texto),
        "sql" => sql::extraer(texto),
        _ => Hechos::default(),
    }
}
