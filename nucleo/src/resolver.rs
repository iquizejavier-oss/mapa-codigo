//! Encuentra a qué archivo del repo se refiere un `import`.

use crate::hechos::Hechos;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

static ALIAS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([^"*]+)\*"\s*:\s*\[\s*"([^"*]*)\*""#).unwrap());

const TERMINACIONES: &[&str] = &[
    "",
    ".ts",
    ".tsx",
    ".js",
    ".jsx",
    ".mjs",
    ".cjs",
    ".json",
    ".css",
    ".vue",
    ".svelte",
    "/index.ts",
    "/index.tsx",
    "/index.js",
    "/index.jsx",
];

pub struct Resolver {
    ids: BTreeSet<String>,
    /// carpeta del tsconfig → (prefijo del alias, carpeta real)
    alias: BTreeMap<String, Vec<(String, String)>>,
}

pub fn carpeta(id: &str) -> &str {
    id.rsplit_once('/').map_or("", |(a, _)| a)
}

fn juntar(base: &str, relativo: &str) -> Option<String> {
    let mut tramos: Vec<&str> = base.split('/').filter(|t| !t.is_empty()).collect();
    for t in relativo.split('/') {
        match t {
            "" | "." => {}
            ".." => {
                tramos.pop()?;
            }
            t => tramos.push(t),
        }
    }
    Some(tramos.join("/"))
}

impl Resolver {
    pub fn nuevo<'a>(archivos: impl Iterator<Item = (&'a str, Option<&'a str>)>) -> Self {
        let mut ids = BTreeSet::new();
        let mut alias: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for (id, texto) in archivos {
            ids.insert(id.to_owned());
            let nombre = id.rsplit('/').next().unwrap_or(id);
            if !(nombre.starts_with("tsconfig") || nombre.starts_with("jsconfig")) {
                continue;
            }
            let base = carpeta(id);
            for c in ALIAS.captures_iter(texto.unwrap_or("")) {
                if let Some(real) = juntar(base, &c[2]) {
                    alias.entry(base.to_owned()).or_default().push((c[1].to_owned(), real));
                }
            }
        }
        Self { ids, alias }
    }

    fn con_terminacion(&self, camino: &str) -> Option<String> {
        // En TypeScript moderno se escribe `./db.js` aunque el archivo sea `db.ts`.
        let sin_js = camino.strip_suffix(".js").or_else(|| camino.strip_suffix(".jsx"));
        for base in [Some(camino), sin_js].into_iter().flatten() {
            for t in TERMINACIONES {
                let intento = format!("{base}{t}");
                if self.ids.contains(&intento) {
                    return Some(intento);
                }
            }
        }
        None
    }

    pub fn js(&self, desde: &str, espec: &str) -> Option<String> {
        if espec.starts_with('.') {
            return self.con_terminacion(&juntar(carpeta(desde), espec)?);
        }
        let mut c = carpeta(desde);
        loop {
            for (prefijo, real) in self.alias.get(c).into_iter().flatten() {
                if let Some(resto) = espec.strip_prefix(prefijo.as_str())
                    && let Some(x) = self.con_terminacion(&juntar(real, resto)?)
                {
                    return Some(x);
                }
            }
            if c.is_empty() {
                return None;
            }
            c = carpeta(c);
        }
    }

    /// `/static/cola.js` o `cola.js` en una página HTML.
    pub fn web(&self, desde: &str, direccion: &str) -> Option<String> {
        let limpia = direccion.split(['?', '#']).next()?;
        let Some(sin_barra) = limpia.strip_prefix('/') else {
            let x = juntar(carpeta(desde), limpia)?;
            return self.ids.contains(&x).then_some(x);
        };
        if self.ids.contains(sin_barra) {
            return Some(sin_barra.to_owned());
        }
        self.ids.iter().filter(|i| i.ends_with(limpia)).min_by_key(|i| i.len()).cloned()
    }

    pub fn plantilla(&self, desde: &str, nombre: &str) -> Option<String> {
        let sufijo = format!("/{nombre}");
        let comun = |a: &str| a.split('/').zip(desde.split('/')).take_while(|(x, y)| x == y).count();
        self.ids.iter().filter(|i| i.ends_with(&sufijo) || *i == nombre).max_by_key(|i| comun(i)).cloned()
    }

    fn modulo_py(&self, camino: &str) -> Option<String> {
        [format!("{camino}.py"), format!("{camino}/__init__.py")].into_iter().find(|x| self.ids.contains(x))
    }

    /// Carpetas o archivos a los que puede apuntar `from X import …`.
    fn bases_py(&self, desde: &str, espec: &str) -> Vec<String> {
        let puntos = espec.chars().take_while(|c| *c == '.').count();
        let resto = espec[puntos..].replace('.', "/");
        if puntos > 0 {
            let mut c = carpeta(desde).to_owned();
            for _ in 1..puntos {
                c = carpeta(&c).to_owned();
            }
            return juntar(&c, &resto).into_iter().collect();
        }
        let mut v = Vec::new();
        let mut c = carpeta(desde);
        loop {
            v.extend(juntar(c, &resto));
            if c.is_empty() {
                return v;
            }
            c = carpeta(c);
        }
    }

    /// Archivo del módulo, o del submódulo `nombre` si existe.
    pub fn py(&self, desde: &str, espec: &str, nombre: Option<&str>) -> Option<String> {
        let bases = self.bases_py(desde, espec);
        if let Some(n) = nombre.filter(|n| *n != "*") {
            let sub = bases
                .iter()
                .find_map(|b| self.modulo_py(&if b.is_empty() { n.to_owned() } else { format!("{b}/{n}") }));
            if sub.is_some() {
                return sub;
            }
        }
        bases.iter().filter(|b| !b.is_empty()).find_map(|b| self.modulo_py(b))
    }

    /// Archivos que importa `desde`: (archivo, línea).
    pub fn importados(&self, desde: &str, h: &Hechos) -> Vec<(String, usize)> {
        let es = |fines: &[&str]| fines.iter().any(|f| desde.ends_with(f));
        let mut v = Vec::new();
        for i in &h.importa {
            if es(&[".py"]) {
                if i.nombres.is_empty() {
                    v.extend(self.py(desde, &i.espec, None).map(|x| (x, i.linea)));
                }
                for (_, original) in &i.nombres {
                    v.extend(self.py(desde, &i.espec, Some(original)).map(|x| (x, i.linea)));
                }
            } else if es(&[".html", ".htm", ".jinja", ".j2"]) {
                v.extend(self.web(desde, &i.espec).map(|x| (x, i.linea)));
            } else {
                v.extend(self.js(desde, &i.espec).map(|x| (x, i.linea)));
            }
        }
        v.retain(|(x, _)| x != desde);
        v.sort();
        v.dedup_by(|a, b| a.0 == b.0);
        v
    }

    /// Sigue un nombre hasta el archivo donde se define: (archivo, nombre allá).
    /// El nombre `*` significa el archivo entero.
    pub fn origen(&self, hechos: &BTreeMap<String, Hechos>, archivo: &str, nombre: &str) -> Option<(String, String)> {
        self.origen_hondo(hechos, archivo, nombre, 0)
    }

    fn origen_hondo(
        &self,
        hechos: &BTreeMap<String, Hechos>,
        archivo: &str,
        nombre: &str,
        hondo: usize,
    ) -> Option<(String, String)> {
        if hondo > 6 {
            return None;
        }
        let h = hechos.get(archivo)?;
        let py = archivo.ends_with(".py");
        for i in &h.importa {
            let Some((_, original)) = i.nombres.iter().find(|(local, _)| local == nombre) else {
                continue;
            };
            let destino = if py { self.py(archivo, &i.espec, Some(original)) } else { self.js(archivo, &i.espec) }?;
            if original == "*" {
                return Some((destino, "*".into()));
            }
            if original == "default" && !py {
                let allá = hechos.get(&destino)?.exporta_por_defecto.clone().unwrap_or_else(|| "default".into());
                return self.origen_hondo(hechos, &destino, &allá, hondo + 1);
            }
            // `from . import venta`: el nombre es un archivo, no algo dentro de él.
            if py && destino.ends_with(&format!("/{original}.py")) {
                return Some((destino, "*".into()));
            }
            return self.origen_hondo(hechos, &destino, original, hondo + 1);
        }
        for (sale, original, espec) in &h.reexporta {
            if sale == nombre || (sale == "*" && !h.simbolos.iter().any(|s| s.nombre == nombre)) {
                let Some(destino) = self.js(archivo, espec) else {
                    continue;
                };
                let buscado = if sale == "*" { nombre } else { original };
                if let Some(x) = self.origen_hondo(hechos, &destino, buscado, hondo + 1) {
                    return Some(x);
                }
            }
        }
        Some((archivo.to_owned(), nombre.to_owned()))
    }
}
