//! Python: FastAPI, Flask y SQLAlchemy.

use crate::hechos::*;
use crate::modelo::Simbolo;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser};

static PLANTILLA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\w./-]+\.(html|htm|jinja|j2)$").unwrap());

/// Funciones que comparan o cortan texto: no llevan a ninguna dirección.
const DE_TEXTO: &[&str] = &[
    "startswith",
    "endswith",
    "replace",
    "split",
    "rsplit",
    "strip",
    "join",
    "match",
    "search",
    "Path",
    "open",
    "mount",
];

struct Lector<'a> {
    src: &'a str,
    h: Hechos,
    /// variable → (ámbito, prefijo propio)
    receptores: HashMap<String, (Ambito, String)>,
}

pub fn extraer(texto: &str) -> Hechos {
    let mut parser = Parser::new();
    if parser.set_language(&tree_sitter_python::LANGUAGE.into()).is_err() {
        return Hechos::default();
    }
    let Some(arbol) = parser.parse(texto, None) else {
        return Hechos::default();
    };
    let raiz = arbol.root_node();
    let mut l = Lector { src: texto, h: Hechos::default(), receptores: HashMap::new() };
    for n in hijos(raiz) {
        l.simbolo(n);
    }
    if let Some(primero) = raiz.named_child(0)
        && matches!(primero.kind(), "expression_statement" | "comment")
    {
        l.h.nota_autor = recortar_nota(l.t(primero));
    }
    l.visitar(raiz, &[]);
    l.h
}

fn hijos<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}

fn linea(n: Node) -> usize {
    n.start_position().row + 1
}

impl<'a> Lector<'a> {
    fn t(&self, n: Node) -> &'a str {
        &self.src[n.byte_range()]
    }

    fn texto_de(&self, n: Node) -> Option<String> {
        match n.kind() {
            "string" => {
                let mut s = String::new();
                for h in hijos(n) {
                    match h.kind() {
                        "string_content" => s.push_str(self.t(h)),
                        "interpolation" => s.push_str(HUECO),
                        _ => {}
                    }
                }
                Some(s)
            }
            "concatenated_string" => Some(hijos(n).into_iter().filter_map(|h| self.texto_de(h)).collect()),
            _ => None,
        }
    }

    fn simbolo(&mut self, n: Node) {
        let d = if n.kind() == "decorated_definition" { n.child_by_field_name("definition").unwrap_or(n) } else { n };
        let tipo = match d.kind() {
            "function_definition" => "función",
            "class_definition" => "clase",
            _ => return,
        };
        let Some(nom) = d.child_by_field_name("name") else {
            return;
        };
        self.h.simbolos.push(Simbolo {
            nombre: self.t(nom).into(),
            tipo: tipo.into(),
            linea: linea(n),
            fin: n.end_position().row + 1,
        });
    }

    /// `bucles`: variables de los `for` en los que estamos metidos.
    fn visitar(&mut self, n: Node, bucles: &[String]) {
        match n.kind() {
            "import_statement" => return self.importar(n),
            "import_from_statement" => return self.importar_de(n),
            "assignment" => self.asignacion(n),
            "class_definition" => self.clase(n),
            "decorated_definition" => self.decorada(n),
            "call" => self.llamada(n, bucles),
            "string" => {
                if let Some(s) = self.texto_de(n)
                    && let Some(d) = dominio(&s)
                {
                    self.h.externos.push((d, linea(n)));
                }
            }
            "for_statement" => {
                let mut dentro = bucles.to_vec();
                if let Some(v) = n.child_by_field_name("left") {
                    dentro.push(self.t(v).to_owned());
                }
                for h in hijos(n) {
                    self.visitar(h, &dentro);
                }
                return;
            }
            _ => {}
        }
        for h in hijos(n) {
            self.visitar(h, bucles);
        }
    }

    fn importar(&mut self, n: Node) {
        for h in hijos(n) {
            let (modulo, alias) = if h.kind() == "aliased_import" {
                (h.child_by_field_name("name"), h.child_by_field_name("alias"))
            } else {
                (Some(h), None)
            };
            let Some(modulo) = modulo.map(|m| self.t(m).to_owned()) else {
                continue;
            };
            let local = alias.map(|a| self.t(a).to_owned()).unwrap_or_else(|| modulo.clone());
            self.h.importa.push(Importa { espec: modulo, nombres: vec![(local, "*".into())], linea: linea(n) });
        }
    }

    fn importar_de(&mut self, n: Node) {
        let Some(modulo) = n.child_by_field_name("module_name") else {
            return;
        };
        let espec = self.t(modulo).to_owned();
        let mut nombres = Vec::new();
        let mut c = n.walk();
        for h in n.children_by_field_name("name", &mut c) {
            if h.kind() == "aliased_import" {
                if let (Some(a), Some(b)) = (h.child_by_field_name("alias"), h.child_by_field_name("name")) {
                    nombres.push((self.t(a).to_owned(), self.t(b).to_owned()));
                }
            } else {
                nombres.push((self.t(h).to_owned(), self.t(h).to_owned()));
            }
        }
        self.h.importa.push(Importa { espec, nombres, linea: linea(n) });
    }

    fn argumento<'t>(&self, llamada: Node<'t>, nombre: &str) -> Option<Node<'t>> {
        hijos(llamada.child_by_field_name("arguments")?).into_iter().find_map(|a| {
            (a.kind() == "keyword_argument" && a.child_by_field_name("name").map(|x| self.t(x)) == Some(nombre))
                .then(|| a.child_by_field_name("value"))?
        })
    }

    fn posicionales<'t>(&self, llamada: Node<'t>) -> Vec<Node<'t>> {
        llamada
            .child_by_field_name("arguments")
            .map(hijos)
            .unwrap_or_default()
            .into_iter()
            .filter(|a| !matches!(a.kind(), "keyword_argument" | "comment"))
            .collect()
    }

    fn asignacion(&mut self, n: Node) {
        let (Some(izq), Some(der)) = (n.child_by_field_name("left"), n.child_by_field_name("right")) else {
            return;
        };
        if izq.kind() != "identifier" || der.kind() != "call" {
            return;
        }
        let nombre = self.t(izq).to_owned();
        let Some(f) = der.child_by_field_name("function") else {
            return;
        };
        let es_raiz = match self.t(f).rsplit('.').next().unwrap_or("") {
            "FastAPI" | "Flask" | "Starlette" => true,
            "APIRouter" | "Blueprint" => false,
            "Table" => {
                if let Some(t) = self.posicionales(der).first().and_then(|a| self.texto_de(*a)) {
                    self.h.tablas.push((t, linea(n)));
                }
                return;
            }
            _ => return,
        };
        let prefijo = self
            .argumento(der, "prefix")
            .or_else(|| self.argumento(der, "url_prefix"))
            .and_then(|v| self.texto_de(v))
            .unwrap_or_default();
        self.receptores.insert(nombre.clone(), (Ambito { nombre, es_raiz }, prefijo));
    }

    fn clase(&mut self, n: Node) {
        let (Some(nom), Some(cuerpo)) = (n.child_by_field_name("name"), n.child_by_field_name("body")) else {
            return;
        };
        for s in hijos(cuerpo) {
            let Some(a) = s.named_child(0).filter(|a| a.kind() == "assignment") else {
                continue;
            };
            if a.child_by_field_name("left").map(|x| self.t(x)) != Some("__tablename__") {
                continue;
            }
            if let Some(tabla) = a.child_by_field_name("right").and_then(|v| self.texto_de(v)) {
                self.h.tablas.push((tabla.clone(), linea(n)));
                self.h.modelos.push((self.t(nom).to_owned(), tabla));
            }
        }
    }

    fn decorada(&mut self, n: Node) {
        for d in hijos(n).into_iter().filter(|x| x.kind() == "decorator") {
            let Some(c) = d.named_child(0).filter(|c| c.kind() == "call") else {
                continue;
            };
            let Some(f) = c.child_by_field_name("function").filter(|f| f.kind() == "attribute") else {
                continue;
            };
            let objeto = f.child_by_field_name("object").map(|o| self.t(o)).unwrap_or("");
            let verbo = f.child_by_field_name("attribute").map(|o| self.t(o)).unwrap_or("");
            let Some((ambito, prefijo)) = self.receptores.get(objeto).cloned() else {
                continue;
            };
            let metodos: Vec<String> = match verbo {
                "get" | "post" | "put" | "patch" | "delete" | "head" | "options" => {
                    vec![verbo.to_ascii_uppercase()]
                }
                "websocket" => vec!["WS".into()],
                "api_route" | "route" => match self.argumento(c, "methods") {
                    Some(l) => {
                        hijos(l).into_iter().filter_map(|x| self.texto_de(x)).map(|m| m.to_ascii_uppercase()).collect()
                    }
                    None => vec!["GET".into()],
                },
                _ => continue,
            };
            let camino = self
                .posicionales(c)
                .first()
                .copied()
                .or_else(|| self.argumento(c, "path"))
                .and_then(|a| self.texto_de(a));
            let Some(camino) = camino else { continue };
            for metodo in metodos {
                self.h.rutas.push(RutaCruda {
                    metodo,
                    camino: camino.clone(),
                    ambito: ambito.clone(),
                    prefijo: prefijo.clone(),
                    linea: linea(d),
                    fin: n.end_position().row + 1,
                });
            }
        }
    }

    fn llamada(&mut self, n: Node, bucles: &[String]) {
        let Some(f) = n.child_by_field_name("function") else {
            return;
        };
        for a in self.posicionales(n) {
            if let Some(s) = self.texto_de(a).filter(|s| PLANTILLA.is_match(s)) {
                self.h.plantillas.push((s, linea(a)));
            }
        }
        for clave in ["name", "template_name"] {
            if let Some(s) = self.argumento(n, clave).and_then(|a| self.texto_de(a)).filter(|s| PLANTILLA.is_match(s)) {
                self.h.plantillas.push((s, linea(n)));
            }
        }
        let nombre = self.t(f).rsplit('.').next().unwrap_or("");
        let es_decorador = n.parent().is_some_and(|p| p.kind() == "decorator");
        if !es_decorador && !DE_TEXTO.contains(&nombre) {
            // `RedirectResponse("/caja")` o un menú: `_item("hoy", "/hoy", "Hoy")`.
            for a in self.posicionales(n) {
                if let Some(camino) = self.texto_de(a).and_then(|s| limpiar_camino(&s)).filter(|c| c.len() > 1) {
                    self.h.llamadas.push(Llamada {
                        metodo: Some("GET".into()),
                        funcion: TEXTO.into(),
                        camino,
                        linea: linea(a),
                        segura: false,
                    });
                }
            }
        }
        if f.kind() != "attribute" {
            return;
        }
        let objeto = f.child_by_field_name("object").map(|o| self.t(o)).unwrap_or("");
        let metodo = f.child_by_field_name("attribute").map(|o| self.t(o)).unwrap_or("");
        if !matches!(metodo, "include_router" | "register_blueprint") {
            return;
        }
        let Some((padre, propio)) = self.receptores.get(objeto).cloned() else {
            return;
        };
        let extra = self
            .argumento(n, "prefix")
            .or_else(|| self.argumento(n, "url_prefix"))
            .and_then(|v| self.texto_de(v))
            .unwrap_or_default();
        let prefijo = if extra.is_empty() { propio } else { unir(&propio, &extra) };
        let Some(a) = self.posicionales(n).first().copied().or_else(|| self.argumento(n, "router")) else {
            return;
        };
        let hijo = if a.kind() == "attribute" {
            let modulo = a.child_by_field_name("object").map(|o| self.t(o)).unwrap_or("").to_owned();
            let attr = a.child_by_field_name("attribute").map(|o| self.t(o)).unwrap_or("").to_owned();
            if bucles.contains(&modulo) { Hijo::Cualquiera(attr) } else { Hijo::Miembro(modulo, attr) }
        } else if bucles.iter().any(|b| b == self.t(a)) {
            Hijo::Cualquiera("router".into())
        } else {
            Hijo::Nombre(self.t(a).to_owned())
        };
        self.h.montajes.push(Montaje { padre, prefijo, hijo });
    }
}
