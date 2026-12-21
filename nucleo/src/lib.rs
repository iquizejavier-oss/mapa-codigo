//! Lee un proyecto y arma su mapa: partes, rutas y conexiones. Nunca ejecuta nada del proyecto.

pub mod clasificar;
pub mod conexiones;
pub mod explicar;
pub mod hechos;
pub mod imagen;
pub mod inventario;
pub mod lenguajes;
pub mod modelo;
pub mod procesos;
pub mod repos;
pub mod resolver;
pub mod rutas;

use anyhow::Result;
use clasificar::Paquetes;
use hechos::Hechos;
use modelo::*;
use resolver::{Resolver, carpeta};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub type Correcciones = BTreeMap<String, Parte>;
type Partes = BTreeMap<String, (Parte, String)>;
type Importados<'a> = BTreeMap<&'a str, Vec<(String, usize)>>;

pub fn analizar(raiz: &Path, nombre: &str, correcciones: &Correcciones) -> Result<Analisis> {
    let inv = inventario::recorrer(raiz)?;
    let textos: BTreeMap<&str, &str> =
        inv.archivos.iter().filter_map(|a| Some((a.id.as_str(), a.texto.as_deref()?))).collect();

    let mut paquetes = Paquetes::new();
    for (id, t) in &textos {
        if id.rsplit('/').next() == Some("package.json")
            && let Some(p) = clasificar::leer_paquete(t)
        {
            paquetes.insert(carpeta(id).to_owned(), p);
        }
    }

    let mut hechos: BTreeMap<String, Hechos> = BTreeMap::new();
    for a in &inv.archivos {
        let mut h = a.texto.as_deref().map(|t| lenguajes::extraer(&a.id, t)).unwrap_or_default();
        let extra = rutas::rutas_por_carpeta(&a.id, &h);
        h.rutas.extend(extra);
        hechos.insert(a.id.clone(), h);
    }

    let resolver = Resolver::nuevo(inv.archivos.iter().map(|a| (a.id.as_str(), a.texto.as_deref())));
    let importados: Importados = hechos.iter().map(|(id, h)| (id.as_str(), resolver.importados(id, h))).collect();

    let mut partes: Partes =
        hechos.iter().map(|(id, h)| (id.clone(), clasificar::clasificar(id, h, &paquetes))).collect();
    for (id, parte) in correcciones {
        if let Some(p) = partes.get_mut(id) {
            *p = (*parte, "Lo corregiste tú".into());
        }
    }
    heredar(&mut partes, &importados);

    let ignorar: BTreeSet<String> = partes
        .iter()
        .filter(|(_, p)| matches!(p.0, Parte::Pruebas | Parte::Documentos))
        .map(|(id, _)| id.clone())
        .collect();
    let listas = rutas::completar(&hechos, &resolver, &ignorar);
    let cruce = conexiones::cruzar(&hechos, &textos, &resolver, &importados, &partes, &listas);

    let con_rutas: BTreeSet<&str> = listas.iter().map(|r| r.archivo.as_str()).collect();
    let archivos = inv
        .archivos
        .iter()
        .map(|a| {
            let h = &hechos[&a.id];
            let (parte, motivo) = partes[&a.id].clone();
            Archivo {
                parte,
                motivo,
                corregido: correcciones.contains_key(&a.id),
                lenguaje: lenguajes::nombre(&a.id).into(),
                lineas: a.texto.as_deref().map_or(0, |t| t.lines().count()),
                bytes: a.bytes,
                modulo: clasificar::modulo(&a.id),
                declara_apis: con_rutas.contains(a.id.as_str()),
                es_pantalla: es_pantalla(&a.id, parte, &cruce.rutas),
                simbolos: h.simbolos.clone(),
                nota_autor: h.nota_autor.clone(),
                sensible: inventario::es_sensible(&a.id),
                id: a.id.clone(),
            }
        })
        .collect();

    Ok(Analisis {
        nombre: nombre.into(),
        raiz: raiz.to_string_lossy().into(),
        archivos,
        rutas: cruce.rutas,
        conexiones: cruce.conexiones,
        tablas: cruce.tablas,
        llamadas_sueltas: cruce.sueltas,
        apartados: inv.apartados,
        tecnologias: tecnologias(&textos, &hechos),
    })
}

/// Un archivo sin pistas propias es de la parte que lo usa.
fn heredar(partes: &mut Partes, importados: &Importados) {
    for _ in 0..5 {
        let mut votos: BTreeMap<String, [usize; 2]> = BTreeMap::new();
        for (desde, hacia) in importados {
            let lado = match partes[*desde].0 {
                Parte::Front => 0,
                Parte::Back => 1,
                _ => continue,
            };
            for (id, _) in hacia {
                if partes[id].0 == Parte::Otros {
                    votos.entry(id.clone()).or_default()[lado] += 1;
                }
            }
        }
        if votos.is_empty() {
            return;
        }
        for (id, [front, back]) in votos {
            let nuevo = match (front, back) {
                (_, 0) => (Parte::Front, "Solo lo usan las pantallas".to_owned()),
                (0, _) => (Parte::Back, "Solo lo usa el servidor".to_owned()),
                _ if back >= front => {
                    (Parte::Back, format!("Lo comparten: {back} archivos del servidor y {front} de pantallas"))
                }
                _ => (Parte::Front, format!("Lo comparten: {front} archivos de pantallas y {back} del servidor")),
            };
            partes.insert(id, nuevo);
        }
    }
}

fn es_pantalla(id: &str, parte: Parte, rutas: &[Ruta]) -> bool {
    if parte != Parte::Front {
        return false;
    }
    let nombre = id.rsplit('/').next().unwrap_or(id);
    let en_paginas =
        carpeta(id).split('/').any(|t| matches!(t, "pages" | "paginas" | "screens" | "pantallas" | "views" | "vistas"));
    matches!(nombre, "page.tsx" | "page.jsx" | "index.html")
        || (en_paginas && [".tsx", ".jsx", ".vue"].iter().any(|f| id.ends_with(f)))
        || rutas.iter().any(|r| r.plantillas.iter().any(|p| p == id))
}

const CONOCIDAS: &[(&str, &str)] = &[
    ("react", "React"),
    ("next", "Next.js"),
    ("vue", "Vue"),
    ("svelte", "Svelte"),
    ("vite", "Vite"),
    ("tailwindcss", "Tailwind CSS"),
    ("fastify", "Fastify"),
    ("express", "Express"),
    ("hono", "Hono"),
    ("pg", "PostgreSQL"),
    ("postgres", "PostgreSQL"),
    ("psycopg", "PostgreSQL"),
    ("mysql2", "MySQL"),
    ("mongoose", "MongoDB"),
    ("prisma", "Prisma"),
    ("@supabase/supabase-js", "Supabase"),
    ("fastapi", "FastAPI"),
    ("flask", "Flask"),
    ("django", "Django"),
    ("sqlalchemy", "SQLAlchemy"),
    ("jinja2", "Jinja"),
    ("anthropic", "Claude"),
    ("openai", "OpenAI"),
    ("remotion", "Remotion"),
];

fn tecnologias(textos: &BTreeMap<&str, &str>, hechos: &BTreeMap<String, Hechos>) -> Vec<String> {
    let mut usadas: BTreeSet<String> = BTreeSet::new();
    for (id, t) in textos {
        let nombre = id.rsplit('/').next().unwrap_or(id);
        if nombre == "package.json" {
            let v: serde_json::Value = serde_json::from_str(t).unwrap_or_default();
            for g in ["dependencies", "devDependencies"] {
                let grupo = v.get(g).and_then(|d| d.as_object());
                usadas.extend(grupo.into_iter().flat_map(|o| o.keys().cloned()));
            }
        } else if nombre.starts_with("requirements") || nombre == "pyproject.toml" {
            let palabras = t.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'));
            usadas.extend(palabras.map(str::to_ascii_lowercase));
        }
    }
    for (_, h) in hechos.iter().filter(|(id, _)| id.ends_with(".py")) {
        usadas.extend(h.importa.iter().filter_map(|i| i.espec.split('.').next()).map(str::to_owned));
    }
    let mut v: Vec<String> = Vec::new();
    for (clave, nombre) in CONOCIDAS {
        if usadas.contains(*clave) && !v.iter().any(|x| x == nombre) {
            v.push((*nombre).into());
        }
    }
    v
}
