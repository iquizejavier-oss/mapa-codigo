//! Cruza los hechos de todos los archivos: quién usa a quién y por dónde pasa un pedido.

use crate::hechos::{Hechos, TEXTO};
use crate::modelo::*;
use crate::resolver::Resolver;
use crate::rutas::{RutaLista, emparejar};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::LazyLock;

static USO_FUNCION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\b([A-Za-z_]\w*)\.)?\b([A-Za-z_]\w*)\s*(?:<[^<>()]*>)?\(").unwrap());
static USO_TABLA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\b(?:from|join|into|update)\s*(?:\(\s*)?["'`]?(?:\w+\.)?(\w+)"#).unwrap());
static PALABRA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[A-Z]\w*").unwrap());

const MAX_PASOS: usize = 12;

pub struct Cruce {
    pub rutas: Vec<Ruta>,
    pub conexiones: Vec<Conexion>,
    pub tablas: Vec<Tabla>,
    pub sueltas: Vec<LlamadaSuelta>,
}

struct Contexto<'a> {
    hechos: &'a BTreeMap<String, Hechos>,
    textos: &'a BTreeMap<&'a str, &'a str>,
    resolver: &'a Resolver,
    tablas: BTreeSet<String>,
    /// Clase de Python → tabla.
    modelos: BTreeMap<String, String>,
}

/// Una parada del pedido. `padre` es la parada que la llamó.
struct Parada {
    paso: Paso,
    padre: Option<usize>,
    tablas: BTreeSet<String>,
    plantillas: BTreeSet<String>,
}

impl Contexto<'_> {
    fn trozo(&self, archivo: &str, linea: usize, fin: usize) -> String {
        let Some(t) = self.textos.get(archivo) else {
            return String::new();
        };
        let cuantas = fin.saturating_sub(linea) + 1;
        t.lines().skip(linea.saturating_sub(1)).take(cuantas).collect::<Vec<_>>().join("\n")
    }

    fn tablas_en(&self, archivo: &str, texto: &str) -> BTreeSet<String> {
        let mut v: BTreeSet<String> =
            USO_TABLA.captures_iter(texto).filter_map(|c| self.tablas.get(&c[1]).cloned()).collect();
        if archivo.ends_with(".py") && !self.modelos.is_empty() {
            v.extend(PALABRA.find_iter(texto).filter_map(|m| self.modelos.get(m.as_str()).cloned()));
        }
        v
    }

    fn plantillas_en(&self, archivo: &str, linea: usize, fin: usize) -> BTreeSet<String> {
        self.hechos[archivo]
            .plantillas
            .iter()
            .filter(|(_, l)| (linea..=fin).contains(l))
            .filter_map(|(p, _)| self.resolver.plantilla(archivo, p))
            .collect()
    }

    /// Sigue un pedido función por función. La primera parada es la propia ruta.
    fn recorrer(&self, r: &RutaLista) -> Vec<Parada> {
        let parada = |archivo: &str, simbolo: &str, linea: usize, fin: usize, padre| Parada {
            paso: Paso { archivo: archivo.into(), simbolo: simbolo.into(), linea },
            padre,
            tablas: self.tablas_en(archivo, &self.trozo(archivo, linea, fin)),
            plantillas: self.plantillas_en(archivo, linea, fin),
        };
        let mut paradas = vec![parada(&r.archivo, "", r.linea, r.fin, None)];
        let mut vistos: BTreeSet<(String, usize)> = BTreeSet::from([(r.archivo.clone(), r.linea)]);
        let mut cola = VecDeque::from([(0, r.fin, 0)]);
        while let Some((i, fin, hondo)) = cola.pop_front() {
            if hondo >= 3 {
                continue;
            }
            let Paso { archivo, linea, .. } = paradas[i].paso.clone();
            let texto = self.trozo(&archivo, linea, fin);
            for c in USO_FUNCION.captures_iter(&texto) {
                let destino = match c.get(1) {
                    Some(objeto) => self
                        .resolver
                        .origen(self.hechos, &archivo, objeto.as_str())
                        .filter(|(_, n)| n == "*")
                        .map(|(f, _)| (f, c[2].to_owned())),
                    None => self.resolver.origen(self.hechos, &archivo, &c[2]),
                };
                let Some((f, nombre)) = destino else { continue };
                let simbolo = self.hechos.get(&f).and_then(|h| h.simbolos.iter().find(|s| s.nombre == nombre));
                let Some(s) = simbolo.filter(|s| matches!(s.tipo.as_str(), "función" | "componente" | "dato")) else {
                    continue;
                };
                // La función que contiene a la ruta no es un paso del pedido.
                let contiene = f == r.archivo && s.linea <= r.linea && s.fin >= r.fin;
                if contiene || !vistos.insert((f.clone(), s.linea)) {
                    continue;
                }
                paradas.push(parada(&f, &nombre, s.linea, s.fin, Some(i)));
                cola.push_back((paradas.len() - 1, s.fin, hondo + 1));
            }
        }
        paradas
    }
}

/// Quita los ayudantes que usan casi todas las rutas (dar formato, leer la hora, dibujar el marco):
/// no explican ninguna en particular. Lo que cuelga de ellos también se va.
fn sin_ayudantes(recorridos: &mut [Vec<Parada>]) {
    let mut usos: BTreeMap<(String, usize), usize> = BTreeMap::new();
    for p in recorridos.iter().flatten().filter(|p| p.padre.is_some()) {
        *usos.entry((p.paso.archivo.clone(), p.paso.linea)).or_default() += 1;
    }
    let limite = (recorridos.len() / 7).max(6);
    for r in recorridos.iter_mut() {
        let mut fuera = vec![false; r.len()];
        for i in 1..r.len() {
            let comun = usos[&(r[i].paso.archivo.clone(), r[i].paso.linea)] > limite;
            fuera[i] = comun || r[i].padre.is_some_and(|p| fuera[p]);
        }
        let mut i = 0;
        r.retain(|_| {
            i += 1;
            !fuera[i - 1]
        });
    }
}

pub fn cruzar(
    hechos: &BTreeMap<String, Hechos>,
    textos: &BTreeMap<&str, &str>,
    resolver: &Resolver,
    importados: &BTreeMap<&str, Vec<(String, usize)>>,
    partes: &BTreeMap<String, (Parte, String)>,
    listas: &[RutaLista],
) -> Cruce {
    let mut conexiones: BTreeMap<(String, String, TipoConexion), (usize, bool)> = BTreeMap::new();
    let mut unir = |desde: &str, hacia: &str, tipo, linea, confirmada: bool| {
        let e = conexiones.entry((desde.into(), hacia.into(), tipo)).or_insert((linea, confirmada));
        e.1 |= confirmada;
    };

    let mut tablas: Vec<Tabla> = Vec::new();
    let mut modelos = BTreeMap::new();
    for (id, h) in hechos.iter().filter(|(id, _)| partes[*id].0 != Parte::Pruebas) {
        for (nombre, linea) in &h.tablas {
            if !tablas.iter().any(|t| t.nombre == *nombre) {
                tablas.push(Tabla { nombre: nombre.clone(), archivo: id.clone(), linea: *linea });
            }
        }
        modelos.extend(h.modelos.iter().cloned());
    }
    let cx = Contexto { hechos, textos, resolver, tablas: tablas.iter().map(|t| t.nombre.clone()).collect(), modelos };

    let mut sueltas = Vec::new();
    for (id, h) in hechos {
        for (hacia, linea) in &importados[id.as_str()] {
            unir(id, hacia, TipoConexion::Importa, *linea, true);
        }
        for (nombre, linea) in &h.plantillas {
            if let Some(p) = resolver.plantilla(id, nombre).filter(|p| p != id) {
                unir(id, &p, TipoConexion::Plantilla, *linea, true);
            }
        }
        if !matches!(partes[id].0, Parte::Front | Parte::Back | Parte::Datos | Parte::Otros) {
            continue;
        }
        for (dominio, linea) in &h.externos {
            unir(id, dominio, TipoConexion::Externo, *linea, true);
        }
        if let Some(t) = textos.get(id.as_str()).filter(|_| h.tablas.is_empty() && !id.ends_with(".json")) {
            for tabla in cx.tablas_en(id, t) {
                unir(id, &tabla, TipoConexion::Tabla, 1, true);
            }
        }
        for l in &h.llamadas {
            // Los textos sueltos solo valen donde son enlaces: pantallas, o menús y saltos en Python.
            if l.funcion == TEXTO && partes[id].0 != Parte::Front && !id.ends_with(".py") {
                continue;
            }
            let metodo = l.metodo.clone().or_else(|| metodo_del_envoltorio(hechos, resolver, id, &l.funcion));
            let posibles = emparejar(listas, metodo.as_deref(), &l.camino);
            for r in &posibles {
                let segura = posibles.len() == 1 && r.confirmada;
                unir(id, &format!("{} {}", r.metodo, r.camino), TipoConexion::Llama, l.linea, segura);
            }
            let es_archivo = l.camino.rsplit('/').next().is_some_and(|x| x.contains('.'));
            // En el servidor, `cache.get("/x")` no es una petición; `fetch` sí.
            let es_peticion = l.segura && (partes[id].0 != Parte::Back || l.funcion.ends_with("fetch"));
            if posibles.is_empty() && es_peticion && !es_archivo {
                sueltas.push(LlamadaSuelta { archivo: id.clone(), linea: l.linea, metodo, camino: l.camino.clone() });
            }
        }
    }

    let mut recorridos: Vec<Vec<Parada>> = listas.iter().map(|r| cx.recorrer(r)).collect();
    sin_ayudantes(&mut recorridos);
    let rutas = listas
        .iter()
        .zip(recorridos)
        .map(|(r, paradas)| {
            let html = cx.trozo(&r.archivo, r.linea, r.linea).contains("HTMLResponse");
            let tablas: BTreeSet<String> = paradas.iter().flat_map(|p| p.tablas.iter().cloned()).collect();
            let plantillas: BTreeSet<String> = paradas.iter().flat_map(|p| p.plantillas.iter().cloned()).collect();
            Ruta {
                id: format!("{} {}", r.metodo, r.camino),
                metodo: r.metodo.clone(),
                camino: r.camino.clone(),
                archivo: r.archivo.clone(),
                linea: r.linea,
                fin: r.fin,
                es_pagina: html || !plantillas.is_empty(),
                confirmada: r.confirmada,
                tablas: tablas.into_iter().collect(),
                plantillas: plantillas.into_iter().collect(),
                pasos: paradas.into_iter().skip(1).take(MAX_PASOS).map(|p| p.paso).collect(),
            }
        })
        .collect();

    Cruce {
        rutas,
        conexiones: conexiones
            .into_iter()
            .map(|((desde, hacia, tipo), (linea, confirmada))| Conexion { desde, hacia, tipo, linea, confirmada })
            .collect(),
        tablas,
        sueltas,
    }
}

/// `api.subir(...)`: busca en el archivo que define `api` qué método usa `subir`.
fn metodo_del_envoltorio(
    hechos: &BTreeMap<String, Hechos>,
    resolver: &Resolver,
    id: &str,
    funcion: &str,
) -> Option<String> {
    let (objeto, resto) = funcion.split_once('.').map_or((funcion, None), |(a, b)| (a, Some(b)));
    let (archivo, nombre) = resolver.origen(hechos, id, objeto)?;
    let completo = resto.map_or(nombre.clone(), |r| format!("{nombre}.{r}"));
    hechos.get(&archivo)?.envoltorios.iter().find(|(n, _)| *n == completo).map(|(_, m)| m.clone())
}
