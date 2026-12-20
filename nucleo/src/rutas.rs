//! Arma la dirección completa de cada API y la empareja con quien la llama.

use crate::hechos::*;
use crate::resolver::{Resolver, carpeta};
use std::collections::{BTreeMap, BTreeSet};

/// (archivo, variable o función donde se cuelgan rutas)
type Clave = (String, String);

pub struct RutaLista {
    pub metodo: String,
    pub camino: String,
    pub archivo: String,
    pub linea: usize,
    pub fin: usize,
    pub confirmada: bool,
}

/// Next.js no declara rutas en el código: la dirección es la carpeta.
pub fn rutas_por_carpeta(id: &str, h: &Hechos) -> Vec<RutaCruda> {
    let nombre = id.rsplit('/').next().unwrap_or("");
    if !matches!(nombre, "route.ts" | "route.js" | "route.tsx") {
        return vec![];
    }
    let tramos: Vec<&str> = carpeta(id).split('/').collect();
    let Some(app) = tramos.iter().position(|t| *t == "app") else {
        return vec![];
    };
    let partes: Vec<String> = tramos[app + 1..]
        .iter()
        .filter(|t| !t.starts_with('(') && !t.starts_with('@'))
        .map(|t| match t.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            Some(x) if x.contains("...") => "*".into(),
            Some(x) => format!(":{x}"),
            None => (*t).to_owned(),
        })
        .collect();
    let camino = format!("/{}", partes.join("/"));
    h.simbolos
        .iter()
        .filter(|s| matches!(s.nombre.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE"))
        .map(|s| RutaCruda {
            metodo: s.nombre.clone(),
            camino: camino.clone(),
            ambito: Ambito { nombre: "(carpeta)".into(), es_raiz: true },
            prefijo: String::new(),
            linea: s.linea,
            fin: s.fin,
        })
        .collect()
}

#[derive(Default)]
struct Arbol {
    padres: BTreeMap<Clave, Vec<(Clave, String)>>,
    raices: BTreeSet<Clave>,
    /// `include_router` dentro de un bucle, por nombre de atributo.
    comodines: BTreeMap<String, Vec<(Clave, String)>>,
}

impl Arbol {
    /// Todos los prefijos con los que se publica un ámbito. Vacío si nadie lo publica.
    fn prefijos(&self, clave: &Clave, hondo: usize) -> Vec<String> {
        if self.raices.contains(clave) {
            return vec![String::new()];
        }
        if hondo > 10 {
            return vec![];
        }
        let Some(aristas) = self.padres.get(clave).or_else(|| self.comodines.get(&clave.1)) else {
            return vec![];
        };
        let mut v = Vec::new();
        for (padre, prefijo) in aristas.iter().filter(|(p, _)| p != clave) {
            for a in self.prefijos(padre, hondo + 1) {
                v.push(if prefijo.is_empty() { a } else { unir(&a, prefijo) });
            }
        }
        v.sort();
        v.dedup();
        v
    }
}

/// `ignorar`: archivos de prueba, cuyas rutas no son del programa.
pub fn completar(hechos: &BTreeMap<String, Hechos>, resolver: &Resolver, ignorar: &BTreeSet<String>) -> Vec<RutaLista> {
    let mut arbol = Arbol::default();
    let utiles = || hechos.iter().filter(|(id, _)| !ignorar.contains(*id));

    for (id, h) in utiles() {
        for a in h.rutas.iter().map(|r| &r.ambito).chain(h.montajes.iter().map(|m| &m.padre)) {
            if a.es_raiz {
                arbol.raices.insert((id.clone(), a.nombre.clone()));
            }
        }
        for m in &h.montajes {
            let padre = (id.clone(), m.padre.nombre.clone());
            let hijo = match &m.hijo {
                Hijo::Nombre(n) => resolver.origen(hechos, id, n),
                Hijo::Miembro(modulo, attr) => resolver.origen(hechos, id, modulo).map(|(f, _)| (f, attr.clone())),
                Hijo::Cualquiera(attr) => {
                    arbol.comodines.entry(attr.clone()).or_default().push((padre, m.prefijo.clone()));
                    continue;
                }
            };
            if let Some(hijo) = hijo {
                arbol.padres.entry(hijo).or_default().push((padre, m.prefijo.clone()));
            }
        }
    }

    let mut listas = Vec::new();
    let mut vistas = BTreeSet::new();
    for (id, h) in utiles() {
        for r in &h.rutas {
            let mut prefijos = arbol.prefijos(&(id.clone(), r.ambito.nombre.clone()), 0);
            let confirmada = !prefijos.is_empty();
            if !confirmada {
                prefijos.push(String::new());
            }
            for p in prefijos {
                let camino = unir(&unir(&p, &r.prefijo), &r.camino);
                if vistas.insert((r.metodo.clone(), camino.clone())) {
                    listas.push(RutaLista {
                        metodo: r.metodo.clone(),
                        camino,
                        archivo: id.clone(),
                        linea: r.linea,
                        fin: r.fin,
                        confirmada,
                    });
                }
            }
        }
    }
    listas.sort_by(|a, b| (&a.camino, &a.metodo).cmp(&(&b.camino, &b.metodo)));
    listas
}

/// Cuánto se parecen una llamada y una ruta. `None` si no pueden ser la misma.
fn parecido(llamada: &str, ruta: &str) -> Option<u32> {
    let a: Vec<&str> = llamada.trim_matches('/').split('/').collect();
    let b: Vec<&str> = ruta.trim_matches('/').split('/').collect();
    let mut puntos = 0;
    for (i, r) in b.iter().enumerate() {
        if r.starts_with('*') || r.ends_with(":path}") {
            return Some(puntos);
        }
        let c = a.get(i)?;
        let parametro = r.starts_with(':') || (r.starts_with('{') && r.ends_with('}'));
        puntos += match (c.contains(HUECO), parametro) {
            (true, true) => 3,
            (false, false) if c == r => 4,
            (false, true) if !c.is_empty() => 1,
            (true, false) if *c == HUECO => 1,
            _ => return None,
        };
    }
    (a.len() == b.len()).then_some(puntos)
}

/// Rutas que puede estar llamando: más de una significa que no se puede saber cuál.
pub fn emparejar<'a>(rutas: &'a [RutaLista], metodo: Option<&str>, camino: &str) -> Vec<&'a RutaLista> {
    let candidatas: Vec<(u32, &RutaLista)> = rutas
        .iter()
        .filter(|r| metodo.is_none_or(|m| r.metodo == m || r.metodo == "CUALQUIERA"))
        .filter_map(|r| parecido(camino, &r.camino).map(|p| (p, r)))
        .collect();
    let mejor = candidatas.iter().map(|c| c.0).max().unwrap_or(0);
    candidatas.into_iter().filter(|c| c.0 == mejor).map(|c| c.1).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_exacto_le_gana_al_parametro() {
        assert!(parecido("/pedidos/contador", "/pedidos/contador") > parecido("/pedidos/contador", "/pedidos/:id"));
        assert!(parecido("/pedidos/{}", "/pedidos/:id") > parecido("/pedidos/{}", "/pedidos/contador"));
        assert_eq!(parecido("/pedidos", "/pedidos/:id"), None);
        assert_eq!(parecido("/pedidos/{}/estado", "/pedidos/{id}"), None);
        assert!(parecido("/archivos/a/b/c", "/archivos/*").is_some());
    }

    #[test]
    fn limpia_direcciones() {
        let l = |s: &str| limpiar_camino(s);
        assert_eq!(l("/api/pedidos{}").as_deref(), Some("/api/pedidos"));
        assert_eq!(l("{}/api/x?a=1").as_deref(), Some("/api/x"));
        assert_eq!(l("/a/{}").as_deref(), Some("/a/{}"));
        assert_eq!(l("http://localhost:3000/api/x/").as_deref(), Some("/api/x"));
        assert_eq!(l("https://otro.com/api"), None);
        assert_eq!(l("//cdn.com/x"), None);
        assert_eq!(unir("/api/", "/"), "/api");
        assert_eq!(unir("", ""), "/");
    }
}
