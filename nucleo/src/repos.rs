//! Trae repositorios de GitHub con la sesión de `gh`. El programa nunca ve la clave.
//!
//! Cada versión descargada queda en su propia carpeta y `vigente.txt` dice cuál se usa.
//! El programa no borra nada: si una descarga falla, la versión anterior sigue sirviendo.

use crate::procesos::{buscar, carpeta_datos, correr, preparar};
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Repo {
    /// `dueño/nombre`
    pub nombre: String,
    pub descripcion: String,
    pub lenguaje: String,
    pub privado: bool,
    /// Fecha ISO del último cambio subido.
    pub actualizado: String,
    pub descargado: bool,
}

static NOMBRE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.][A-Za-z0-9_.-]*$").unwrap());
static COMMIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{40}$").unwrap());
static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{40}-\d+$").unwrap());

/// Cuentas u organizaciones de GitHub que esta computadora nunca descarga ni muestra, por ejemplo la
/// de un trabajo con código ajeno. Se eligen en `~/.mapa-codigo/config.json`:
/// `{"organizaciones_bloqueadas": ["mi-empresa"]}`, o en la variable `MAPA_CODIGO_BLOQUEAR`
/// separadas por comas. Si el archivo existe pero no se puede leer, se bloquea todo: mejor no
/// descargar nada que descargar lo que no se debía.
pub fn bloqueadas() -> Result<Vec<String>> {
    let mut lista: Vec<String> = std::env::var("MAPA_CODIGO_BLOQUEAR")
        .unwrap_or_default()
        .split(',')
        .map(|x| x.trim().to_lowercase())
        .filter(|x| !x.is_empty())
        .collect();
    let archivo = carpeta_datos()?.join("config.json");
    if archivo.exists() {
        let texto = std::fs::read_to_string(&archivo).context("No se pudo leer config.json")?;
        let v: serde_json::Value = serde_json::from_str(&texto)
            .with_context(|| format!("{} no es JSON válido: corrígelo para seguir", archivo.display()))?;
        if let Some(l) = v.get("organizaciones_bloqueadas").and_then(|x| x.as_array()) {
            lista.extend(l.iter().filter_map(|x| x.as_str()).map(|x| x.trim().to_lowercase()));
        }
    }
    Ok(lista)
}

fn bloqueado_en(lista: &[String], nombre: &str) -> bool {
    let dueno = nombre.trim().split('/').next().unwrap_or("");
    lista.iter().any(|b| b.eq_ignore_ascii_case(dueno))
}

fn permitir_con<'a>(lista: &[String], nombres: impl IntoIterator<Item = &'a str>) -> Result<()> {
    if let Some(n) = nombres.into_iter().find(|n| bloqueado_en(lista, n)) {
        let dueno = n.trim().split('/').next().unwrap_or("");
        bail!("Los repositorios de {dueno} están bloqueados en esta computadora (config.json): no se descargan.");
    }
    Ok(())
}

fn permitir<'a>(nombres: impl IntoIterator<Item = &'a str>) -> Result<()> {
    permitir_con(&bloqueadas()?, nombres)
}

/// Acepta `dueño/nombre` o el enlace de GitHub pegado tal cual.
pub fn leer_nombre(texto: &str) -> Result<String> {
    let t = texto.trim();
    let t = ["https://github.com/", "http://github.com/", "github.com/", "git@github.com:"]
        .iter()
        .find_map(|p| t.strip_prefix(p))
        .unwrap_or(t);
    let corto = t.split(['?', '#']).next().unwrap_or(t).split('/').take(2).collect::<Vec<_>>().join("/");
    let corto = corto.strip_suffix(".git").unwrap_or(&corto);
    if !NOMBRE.is_match(corto) || corto.ends_with("/.") || corto.ends_with("/..") {
        bail!("«{}» no parece un repositorio. Usa el formato dueño/nombre o pega su enlace de GitHub.", texto.trim());
    }
    Ok(corto.to_owned())
}

fn gh() -> Result<PathBuf> {
    let otros = [PathBuf::from(r"C:\Program Files\GitHub CLI\gh.exe")];
    buscar("gh", &otros)
        .context("Falta GitHub CLI. Instálalo desde cli.github.com, o usa «Abrir carpeta» con un proyecto de tu PC.")
}

fn pedir(args: &[&str]) -> Result<String> {
    let mut c = preparar(&gh()?);
    c.args(args).env("GH_PROMPT_DISABLED", "1");
    let s = correr(c, "", Duration::from_secs(40))?;
    if !s.bien {
        bail!(explicar_error(&s.error));
    }
    Ok(s.texto)
}

fn explicar_error(error: &str) -> String {
    let e = error.to_ascii_lowercase();
    if e.contains("auth login") || e.contains("401") || e.contains("not logged") {
        "Falta entrar a GitHub en esta PC. Abre una terminal, escribe «gh auth login» y vuelve a intentar.".into()
    } else if e.contains("409") || e.contains("repository is empty") {
        "Ese repositorio está vacío: todavía no tiene código.".into()
    } else if e.contains("could not resolve to a repository") || e.contains("404") || e.contains("not found") {
        "GitHub no encuentra ese repositorio, o tu cuenta no tiene permiso para verlo.".into()
    } else if e.contains("dial tcp") || e.contains("could not resolve host") || e.contains("error connecting") {
        "No hay conexión con GitHub. Los proyectos ya descargados se pueden abrir igual.".into()
    } else {
        let ultima = error.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("sin detalles");
        format!("GitHub respondió con un error: {}", ultima.trim())
    }
}

fn carpeta_repos() -> Result<PathBuf> {
    Ok(carpeta_datos()?.join("repos"))
}

fn carpeta_de(nombre: &str) -> Result<PathBuf> {
    Ok(carpeta_repos()?.join(leer_nombre(nombre)?.replace('/', "__")))
}

/// La versión que se está usando, si ya se descargó.
fn vigente(nombre: &str) -> Option<PathBuf> {
    let carpeta = carpeta_de(nombre).ok()?;
    let version = std::fs::read_to_string(carpeta.join("vigente.txt")).ok()?;
    let version = version.trim();
    let completa = carpeta.join(version);
    (VERSION.is_match(version) && completa.is_dir()).then_some(completa)
}

pub fn listar() -> Result<Vec<Repo>> {
    const CAMPOS: &str = "nameWithOwner,description,primaryLanguage,visibility,pushedAt";
    // Solo los de la propia cuenta. A las organizaciones no se les pregunta nada.
    let mut repos = leer_lista(&pedir(&["repo", "list", "--limit", "200", "--json", CAMPOS])?)?;
    let lista = bloqueadas()?;
    repos.retain(|r| !bloqueado_en(&lista, &r.nombre));
    repos.sort_by(|a, b| (&b.actualizado, &a.nombre).cmp(&(&a.actualizado, &b.nombre)));
    Ok(repos)
}

fn leer_lista(json: &str) -> Result<Vec<Repo>> {
    let v: Vec<serde_json::Value> = serde_json::from_str(json).context("GitHub devolvió algo inesperado")?;
    let texto = |v: &serde_json::Value| v.as_str().unwrap_or("").to_owned();
    Ok(v.iter()
        .map(|r| {
            let nombre = texto(&r["nameWithOwner"]);
            Repo {
                descargado: vigente(&nombre).is_some(),
                descripcion: texto(&r["description"]),
                lenguaje: texto(&r["primaryLanguage"]["name"]),
                privado: r["visibility"] != "PUBLIC",
                actualizado: texto(&r["pushedAt"]),
                nombre,
            }
        })
        .collect())
}

/// Los que ya están en la PC, para cuando no hay internet.
pub fn descargados() -> Vec<Repo> {
    let Ok(entradas) = carpeta_repos().and_then(|c| Ok(std::fs::read_dir(c)?)) else { return vec![] };
    entradas
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.split_once("__").map(|(a, b)| format!("{a}/{b}")))
        .filter(|n| !bloqueadas().map_or(true, |l| bloqueado_en(&l, n)) && vigente(n).is_some())
        .map(|nombre| Repo {
            nombre,
            descripcion: String::new(),
            lenguaje: String::new(),
            privado: true,
            actualizado: String::new(),
            descargado: true,
        })
        .collect()
}

/// Devuelve la carpeta del repo. Con `actualizar`, baja la última versión solo si cambió.
pub fn traer(nombre: &str, actualizar: bool) -> Result<PathBuf> {
    let nombre = leer_nombre(nombre)?;
    // Antes de cualquier pedido a GitHub.
    permitir([nombre.as_str()])?;
    let actual = vigente(&nombre);
    if let Some(c) = actual.as_ref().filter(|_| !actualizar) {
        return Ok(c.clone());
    }
    // Un nombre viejo puede llevar a otro dueño, y una copia (fork) trae el código del original.
    let origen =
        pedir(&["api", &format!("repos/{nombre}"), "--jq", ".full_name, .parent.full_name, .source.full_name"])?;
    permitir(origen.lines())?;
    let commit = pedir(&["api", &format!("repos/{nombre}/commits/HEAD"), "--jq", ".sha"])?.trim().to_owned();
    if !COMMIT.is_match(&commit) {
        bail!("GitHub no dijo cuál es la última versión. Prueba otra vez.");
    }
    if let Some(c) = actual
        && c.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&commit))
    {
        return Ok(c);
    }

    let carpeta = carpeta_de(&nombre)?;
    std::fs::create_dir_all(&carpeta)?;
    let momento = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let version = format!("{commit}-{momento}");
    let destino = carpeta.join(&version);
    let mut c = preparar(&gh()?);
    c.args(["repo", "clone", &nombre])
        .arg(&destino)
        .args(["--", "--depth", "1", "--single-branch", "--no-tags", "--quiet"])
        // Nada del repo se ejecuta ni apunta fuera de su carpeta.
        .args(["-c", "core.symlinks=false", "-c", "core.longpaths=true", "-c", "core.hooksPath=/dev/null"])
        .env("GIT_LFS_SKIP_SMUDGE", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GH_PROMPT_DISABLED", "1");
    let s = correr(c, "", Duration::from_secs(300))?;
    if !s.bien {
        bail!(explicar_error(&s.error));
    }
    // Recién ahora pasa a ser la versión vigente.
    std::fs::write(carpeta.join("vigente.txt"), version)?;
    Ok(destino)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entiende_enlaces_y_rechaza_trampas() {
        let bien = |s: &str| leer_nombre(s).unwrap();
        assert_eq!(bien("ana/tienda"), "ana/tienda");
        assert_eq!(bien(" https://github.com/ana/tienda.git "), "ana/tienda");
        assert_eq!(bien("https://github.com/ana/tienda/tree/main/src?x=1"), "ana/tienda");
        assert_eq!(bien("git@github.com:ana/tienda.git"), "ana/tienda");
        for mal in
            ["", "tienda", "../x", "ana/..", "--upload-pack=x/y", "ana/ti enda", "https://otro.com/a/b", "ana/-x"]
        {
            assert!(leer_nombre(mal).is_err(), "{mal}");
        }
    }

    #[test]
    fn nunca_descarga_de_organizaciones_bloqueadas() {
        let lista = vec!["mi-trabajo".to_owned()];
        for n in ["Mi-Trabajo/algo", "mi-trabajo/algo", "MI-TRABAJO/algo"] {
            let e = permitir_con(&lista, [n]).unwrap_err().to_string();
            assert!(e.contains("bloqueados"), "{n}");
        }
        // Renombrado o copiado: lo que cuenta es de quién es de verdad.
        assert!(permitir_con(&lista, "ana/copia\nmi-trabajo/algo\nmi-trabajo/algo\n".lines()).is_err());
        assert!(permitir_con(&lista, "ana/tienda\nnull\nnull\n".lines()).is_ok());
        assert!(permitir_con(&lista, ["ana/mi-trabajo"]).is_ok());
        assert!(permitir_con(&[], ["mi-trabajo/algo"]).is_ok());
    }

    #[test]
    fn explica_los_errores_en_simple() {
        assert!(explicar_error("gh: Not Found (HTTP 404)").contains("permiso"));
        assert!(explicar_error("To get started, please run: gh auth login").contains("entrar a GitHub"));
        assert!(explicar_error("gh: Git Repository is empty. (HTTP 409)").contains("vacío"));
        assert!(explicar_error("dial tcp: lookup api.github.com").contains("conexión"));
    }
}
