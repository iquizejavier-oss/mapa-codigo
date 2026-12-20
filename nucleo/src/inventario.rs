//! Recorre la carpeta y decide qué archivos vale la pena mirar.

use crate::modelo::Apartado;
use anyhow::{Result, bail};
use ignore::WalkBuilder;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Un archivo más grande que esto casi nunca lo escribió una persona.
const MAX_BYTES: u64 = 1_500_000;
const MAX_ARCHIVOS: usize = 20_000;

pub struct Encontrado {
    pub id: String,
    pub bytes: u64,
    /// `None` si es binario (imagen, fuente, Excel…).
    pub texto: Option<String>,
}

pub struct Inventario {
    pub archivos: Vec<Encontrado>,
    pub apartados: Vec<Apartado>,
}

fn carpeta_apartada(nombre: &str) -> Option<&'static str> {
    Some(match nombre {
        "node_modules" | "bower_components" | "site-packages" | ".venv" | "venv" | "vendor" => {
            "Código de otras personas (dependencias)"
        }
        "_next" | ".next" | "dist" | "build" | "out" | "target" | ".svelte-kit" | ".nuxt" => {
            "Código compilado: lo genera una máquina"
        }
        "__pycache__" | ".pytest_cache" | ".mypy_cache" | ".turbo" | "coverage" => "Archivos temporales",
        _ => return None,
    })
}

const BINARIOS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "avif", "ico", "bmp", "mp4", "webm", "mov", "mp3", "wav", "woff", "woff2",
    "ttf", "otf", "eot", "pdf", "zip", "gz", "7z", "rar", "xlsx", "xls", "docx", "pptx", "db", "sqlite", "sqlite3",
    "exe", "dll", "wasm", "pyc",
];

pub fn extension(id: &str) -> String {
    let nombre = id.rsplit('/').next().unwrap_or(id);
    match nombre.rsplit_once('.') {
        Some((antes, ext)) if !antes.is_empty() => ext.to_ascii_lowercase(),
        _ => String::new(),
    }
}

/// Líneas larguísimas en JS o CSS: está minificado aunque no lo diga el nombre.
fn parece_minificado(id: &str, texto: &str) -> bool {
    if !matches!(extension(id).as_str(), "js" | "mjs" | "cjs" | "css") {
        return false;
    }
    if id.ends_with(".min.js") || id.ends_with(".min.css") {
        return true;
    }
    let lineas = texto.lines().count().max(1);
    texto.len() > 5_000 && texto.len() / lineas > 400
}

pub fn recorrer(raiz: &Path) -> Result<Inventario> {
    if !raiz.is_dir() {
        bail!("No existe la carpeta {}", raiz.display());
    }
    let mut archivos = Vec::new();
    let mut apartados: BTreeMap<(String, &'static str), usize> = BTreeMap::new();

    // No se siguen accesos directos: un repo ajeno podría apuntar a archivos privados de la PC.
    let caminante = WalkBuilder::new(raiz)
        .hidden(false)
        .follow_links(false)
        .require_git(false)
        .git_global(false)
        // La carpeta elegida manda: no se aplican reglas de las carpetas de arriba.
        .parents(false)
        .filter_entry(|e| e.file_name() != ".git")
        .sort_by_file_path(|a, b| a.cmp(b))
        .build();

    for entrada in caminante {
        let Ok(entrada) = entrada else { continue };
        if !entrada.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let Ok(relativa) = entrada.path().strip_prefix(raiz) else {
            continue;
        };
        let id = relativa.to_string_lossy().replace('\\', "/");

        let mut acumulado = String::new();
        let mut apartado = None;
        for tramo in id.split('/').take(id.matches('/').count()) {
            if !acumulado.is_empty() {
                acumulado.push('/');
            }
            acumulado.push_str(tramo);
            if let Some(motivo) = carpeta_apartada(tramo) {
                apartado = Some((acumulado.clone(), motivo));
                break;
            }
        }
        if let Some(clave) = apartado {
            *apartados.entry(clave).or_default() += 1;
            continue;
        }

        let bytes = entrada.metadata().map(|m| m.len()).unwrap_or(0);
        let binario = BINARIOS.contains(&extension(&id).as_str());
        if !binario && bytes > MAX_BYTES {
            *apartados.entry((id, "Archivo demasiado grande")).or_default() += 1;
            continue;
        }
        let texto = if binario { None } else { leer_texto(entrada.path()) };
        if texto.as_deref().is_some_and(|t| parece_minificado(&id, t)) {
            let clave = (id, "Código compilado: lo genera una máquina");
            *apartados.entry(clave).or_default() += 1;
            continue;
        }
        archivos.push(Encontrado { id, bytes, texto });
        if archivos.len() > MAX_ARCHIVOS {
            bail!("La carpeta tiene más de {MAX_ARCHIVOS} archivos. Abre una carpeta más chica.");
        }
    }
    Ok(Inventario {
        archivos,
        apartados: apartados
            .into_iter()
            .map(|((camino, motivo), archivos)| Apartado { camino, motivo: motivo.into(), archivos })
            .collect(),
    })
}

fn leer_texto(camino: &Path) -> Option<String> {
    let datos = std::fs::read(camino).ok()?;
    if datos.iter().take(4_000).any(|b| *b == 0) {
        return None;
    }
    let texto = String::from_utf8_lossy(&datos);
    Some(texto.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}

/// Une la raíz con un id comprobando que no se salga de la carpeta.
pub fn ubicar(raiz: &Path, id: &str) -> Result<PathBuf> {
    let raiz = raiz.canonicalize()?;
    let camino = raiz.join(id).canonicalize()?;
    if !camino.starts_with(&raiz) {
        bail!("El archivo está fuera del proyecto");
    }
    Ok(camino)
}

/// Archivos que suelen guardar claves.
pub fn es_sensible(id: &str) -> bool {
    let nombre = id.rsplit('/').next().unwrap_or(id).to_ascii_lowercase();
    let ejemplo = ["example", "ejemplo", "sample", "template"].iter().any(|p| nombre.contains(p));
    if nombre.starts_with(".env") || nombre.ends_with(".env") {
        return !ejemplo;
    }
    matches!(extension(&nombre).as_str(), "pem" | "key" | "pfx" | "p12" | "jks" | "keystore" | "ppk")
        || nombre.starts_with("id_rsa")
        || nombre.starts_with("id_ed25519")
        || matches!(nombre.as_str(), ".npmrc" | ".pypirc" | ".netrc" | ".pgpass")
        || (matches!(extension(&nombre).as_str(), "json" | "yml" | "yaml" | "toml" | "ini" | "txt")
            && !ejemplo
            && ["credential", "credencial", "secret", "service-account", "token"].iter().any(|p| nombre.contains(p)))
}
