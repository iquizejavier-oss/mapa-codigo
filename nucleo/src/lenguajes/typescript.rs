//! TypeScript, JavaScript y React.

use crate::hechos::*;
use crate::modelo::Simbolo;
use std::collections::{HashMap, HashSet};
use tree_sitter::{Node, Parser};

#[derive(Clone)]
struct Receptor {
    ambito: Ambito,
    prefijo: String,
}

type Entorno = HashMap<String, Receptor>;

struct Lector<'a> {
    src: &'a str,
    h: Hechos,
    constantes: HashMap<String, String>,
    /// Textos que ya se contaron como ruta o petición (posición en el archivo).
    usados: HashSet<usize>,
}

const CREAN_APP: &[&str] = &["Fastify", "fastify", "express", "Hono", "Koa", "createServer"];
const CREAN_ROUTER: &[&str] = &["Router", "express.Router"];
const VERBOS: &[&str] = &["get", "post", "put", "patch", "delete", "options", "head", "all"];
const PARECE_APP: &[&str] = &["app", "router", "server", "fastify", "instance", "servidor", "panel", "api"];

pub fn extraer(id: &str, texto: &str) -> Hechos {
    let mut parser = Parser::new();
    let gramatica = if id.ends_with(".ts") || id.ends_with(".mts") || id.ends_with(".cts") {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT
    } else {
        tree_sitter_typescript::LANGUAGE_TSX
    };
    if parser.set_language(&gramatica.into()).is_err() {
        return Hechos::default();
    }
    let Some(arbol) = parser.parse(texto, None) else {
        return Hechos::default();
    };
    let raiz = arbol.root_node();
    let mut l = Lector { src: texto, h: Hechos::default(), constantes: HashMap::new(), usados: HashSet::new() };
    l.constantes_de(raiz);
    l.simbolos_de(raiz);
    l.visitar(raiz, &mut Entorno::new());

    let mut c = raiz.walk();
    let primeros: Vec<Node> = raiz.named_children(&mut c).take(3).collect();
    for n in primeros {
        match n.kind() {
            "comment" => {
                if l.h.nota_autor.is_none() {
                    l.h.nota_autor = recortar_nota(l.t(n));
                }
            }
            "expression_statement" => match l.t(n).trim_matches(['\'', '"', ';']) {
                "use server" => l.h.en_servidor = true,
                "use client" => l.h.usa_navegador = true,
                _ => {}
            },
            _ => break,
        }
    }
    l.h
}

fn hijos<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}

fn linea(n: Node) -> usize {
    n.start_position().row + 1
}

fn fin(n: Node) -> usize {
    n.end_position().row + 1
}

fn es_funcion(n: Node) -> bool {
    matches!(
        n.kind(),
        "arrow_function" | "function_expression" | "function_declaration" | "generator_function_declaration"
    )
}

/// `app as App`, `(app)`, `await x`, `x!` → lo de adentro.
fn pelar(n: Node) -> Node {
    let mut n = n;
    while matches!(
        n.kind(),
        "as_expression"
            | "satisfies_expression"
            | "parenthesized_expression"
            | "await_expression"
            | "non_null_expression"
    ) {
        match n.named_child(0) {
            Some(h) => n = h,
            None => break,
        }
    }
    n
}

impl<'a> Lector<'a> {
    fn t(&self, n: Node) -> &'a str {
        &self.src[n.byte_range()]
    }

    /// `const BASE = '/api'` para poder resolver `fetch(BASE + '/x')`.
    fn constantes_de(&mut self, raiz: Node) {
        for n in hijos(raiz) {
            let d = if n.kind() == "export_statement" { n.child_by_field_name("declaration").unwrap_or(n) } else { n };
            if d.kind() != "lexical_declaration" || !self.t(d).starts_with("const") {
                continue;
            }
            for v in hijos(d) {
                let (Some(nom), Some(val)) = (v.child_by_field_name("name"), v.child_by_field_name("value")) else {
                    continue;
                };
                if let Some(s) = self.texto_de(val, 0) {
                    self.constantes.insert(self.t(nom).to_owned(), s);
                }
            }
        }
    }

    /// Texto de una expresión, con `{}` donde hay algo variable.
    fn texto_de(&self, n: Node, hondo: usize) -> Option<String> {
        if hondo > 12 {
            return None;
        }
        let n = pelar(n);
        match n.kind() {
            "string" => Some(self.t(n).trim_matches(['\'', '"']).to_owned()),
            "template_string" => {
                let mut s = String::new();
                for h in hijos(n) {
                    if h.kind() == "template_substitution" {
                        let dentro = h.named_child(0).filter(|x| x.kind() == "identifier");
                        match dentro.and_then(|x| self.constantes.get(self.t(x))) {
                            Some(v) => s.push_str(v),
                            None => s.push_str(HUECO),
                        }
                    } else {
                        s.push_str(self.t(h));
                    }
                }
                Some(s)
            }
            "binary_expression" if n.child_by_field_name("operator").map(|o| self.t(o)) == Some("+") => {
                let a = self.texto_de(n.child_by_field_name("left")?, hondo + 1);
                let b = self.texto_de(n.child_by_field_name("right")?, hondo + 1);
                if a.is_none() && b.is_none() {
                    return None;
                }
                Some(a.unwrap_or_else(|| HUECO.into()) + &b.unwrap_or_else(|| HUECO.into()))
            }
            "identifier" => self.constantes.get(self.t(n)).cloned(),
            _ => None,
        }
    }

    fn simbolos_de(&mut self, raiz: Node) {
        for n in hijos(raiz) {
            let exportado = n.kind() == "export_statement";
            let por_defecto = exportado && self.t(n).starts_with("export default");
            if por_defecto {
                let valor = n.child_by_field_name("declaration").or_else(|| n.child_by_field_name("value"));
                self.h.exporta_por_defecto = valor.and_then(|v| {
                    let v = pelar(v);
                    if v.kind() == "identifier" {
                        Some(self.t(v).to_owned())
                    } else {
                        v.child_by_field_name("name").map(|x| self.t(x).to_owned())
                    }
                });
            }
            let d = if exportado { n.child_by_field_name("declaration").unwrap_or(n) } else { n };
            match d.kind() {
                "function_declaration" | "generator_function_declaration" => self.simbolo(d, d, "función"),
                "class_declaration" | "abstract_class_declaration" => self.simbolo(d, d, "clase"),
                "interface_declaration" | "type_alias_declaration" | "enum_declaration" => self.simbolo(d, d, "tipo"),
                "lexical_declaration" => {
                    for v in hijos(d) {
                        let valor = v.child_by_field_name("value").map(pelar);
                        if valor.is_some_and(es_funcion) {
                            self.simbolo(v, d, "función");
                        } else if exportado {
                            self.simbolo(v, d, "dato");
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn simbolo(&mut self, con_nombre: Node, cuerpo: Node, tipo: &str) {
        let Some(nom) = con_nombre.child_by_field_name("name") else {
            return;
        };
        if nom.kind() != "identifier" && nom.kind() != "type_identifier" {
            return;
        }
        let nombre = self.t(nom).to_owned();
        let componente = tipo == "función"
            && nombre.starts_with(|c: char| c.is_uppercase())
            && (self.t(cuerpo).contains("</") || self.t(cuerpo).contains("/>"));
        self.h.simbolos.push(Simbolo {
            nombre,
            tipo: if componente { "componente".into() } else { tipo.into() },
            linea: linea(cuerpo),
            fin: fin(cuerpo),
        });
    }

    fn visitar(&mut self, n: Node, env: &mut Entorno) {
        match n.kind() {
            "import_statement" => return self.importacion(n),
            "export_statement" => {
                self.reexportacion(n);
                let valor = n.child_by_field_name("value").map(pelar);
                if let Some(v) = valor.filter(|v| es_funcion(*v) && v.child_by_field_name("name").is_none()) {
                    self.h.exporta_por_defecto = Some("default".into());
                    return self.funcion(v, Some("default".into()), env);
                }
            }
            "assignment_expression" if n.child_by_field_name("left").map(|x| self.t(x)) == Some("module.exports") => {
                if let Some(v) = n.child_by_field_name("right").map(pelar) {
                    if es_funcion(v) {
                        self.h.exporta_por_defecto = Some("default".into());
                        return self.funcion(v, Some("default".into()), env);
                    }
                    if v.kind() == "identifier" {
                        self.h.exporta_por_defecto = Some(self.t(v).to_owned());
                    }
                }
            }
            "jsx_element" | "jsx_self_closing_element" | "jsx_fragment" => self.h.usa_react = true,
            "jsx_attribute" => self.atributo(n),
            "identifier" if matches!(self.t(n), "document" | "window" | "localStorage") => self.h.usa_navegador = true,
            "function_declaration" => {
                let nombre = n.child_by_field_name("name").map(|x| self.t(x).to_owned());
                return self.funcion(n, nombre, env);
            }
            "variable_declarator" => {
                let nombre = n.child_by_field_name("name").map(|x| self.t(x).to_owned());
                if let (Some(nombre), Some(valor)) = (nombre, n.child_by_field_name("value")) {
                    let valor = pelar(valor);
                    if es_funcion(valor) {
                        self.envoltorio(&nombre, valor);
                        return self.funcion(valor, Some(nombre), env);
                    }
                    if let Some(es_raiz) = self.crea_app(valor) {
                        let r = Receptor { ambito: Ambito { nombre: nombre.clone(), es_raiz }, prefijo: String::new() };
                        env.insert(nombre.clone(), r);
                    }
                    if valor.kind() == "object" {
                        for par in hijos(valor) {
                            let clave = par.child_by_field_name("key").or_else(|| par.child_by_field_name("name"));
                            if let Some(clave) = clave {
                                self.envoltorio(&format!("{nombre}.{}", self.t(clave)), par);
                            }
                        }
                    }
                }
            }
            "call_expression" => {
                if self.llamada(n, env) {
                    return;
                }
            }
            "string" | "template_string" => {
                let s = self.t(n).trim_matches(['\'', '"', '`']);
                if let Some(d) = dominio(s) {
                    self.h.externos.push((d, linea(n)));
                }
                self.texto_suelto(n);
            }
            "binary_expression" => self.texto_suelto(n),
            _ => {}
        }
        for h in hijos(n) {
            self.visitar(h, env);
        }
    }

    /// El primer parámetro de una función puede ser la app donde se cuelgan rutas.
    fn funcion(&mut self, f: Node, nombre: Option<String>, env: &mut Entorno) {
        let mut propio = env.clone();
        if let (Some(nombre), Some(p)) = (nombre, primer_parametro(f)) {
            let patron = p.child_by_field_name("pattern").unwrap_or(p);
            let tipo = p.child_by_field_name("type").map(|x| self.t(x)).unwrap_or("");
            let var = self.t(patron);
            let parece = PARECE_APP.contains(&var.to_ascii_lowercase().as_str())
                || ["App", "Fastify", "Router", "Express", "Hono"].iter().any(|x| tipo.contains(x));
            if patron.kind() == "identifier" {
                if parece {
                    let r = Receptor { ambito: Ambito { nombre, es_raiz: false }, prefijo: String::new() };
                    propio.insert(var.to_owned(), r);
                } else {
                    propio.remove(var);
                }
            }
        }
        for h in hijos(f) {
            self.visitar(h, &mut propio);
        }
    }

    /// `Some(true)` si crea la app principal, `Some(false)` si crea un router.
    fn crea_app(&self, n: Node) -> Option<bool> {
        let mut n = pelar(n);
        for _ in 0..8 {
            let f = match n.kind() {
                "call_expression" => n.child_by_field_name("function")?,
                "new_expression" => n.child_by_field_name("constructor")?,
                _ => return None,
            };
            let nombre = self.t(f);
            if CREAN_ROUTER.contains(&nombre) {
                return Some(false);
            }
            if CREAN_APP.contains(&nombre) {
                return Some(true);
            }
            // `Fastify({...}).withTypeProvider()`: seguir hacia adentro.
            if f.kind() != "member_expression" {
                return None;
            }
            n = pelar(f.child_by_field_name("object")?);
        }
        None
    }

    fn importacion(&mut self, n: Node) {
        let Some(de) = n.child_by_field_name("source") else {
            return;
        };
        let espec = self.t(de).trim_matches(['\'', '"']).to_owned();
        let mut nombres = Vec::new();
        let mut pila = hijos(n);
        while let Some(x) = pila.pop() {
            match x.kind() {
                "import_clause" => {
                    for h in hijos(x) {
                        if h.kind() == "identifier" {
                            nombres.push((self.t(h).to_owned(), "default".to_owned()));
                        } else {
                            pila.push(h);
                        }
                    }
                }
                "named_imports" => pila.extend(hijos(x)),
                "namespace_import" => {
                    if let Some(h) = x.named_child(0) {
                        nombres.push((self.t(h).to_owned(), "*".to_owned()));
                    }
                }
                "import_specifier" => {
                    if let Some(nom) = x.child_by_field_name("name") {
                        let local = x.child_by_field_name("alias").unwrap_or(nom);
                        nombres.push((self.t(local).to_owned(), self.t(nom).to_owned()));
                    }
                }
                _ => {}
            }
        }
        self.marcar_paquete(&espec);
        self.h.importa.push(Importa { espec, nombres, linea: linea(n) });
    }

    fn marcar_paquete(&mut self, espec: &str) {
        let raiz = espec.split('/').next().unwrap_or(espec);
        if matches!(raiz, "react" | "react-dom" | "vue" | "svelte" | "preact") {
            self.h.usa_react = true;
        }
        let servidor = espec.starts_with("node:")
            || matches!(espec, "@hono/node-server" | "next/headers" | "next/cache" | "next/server")
            || matches!(
                raiz,
                "fastify"
                    | "express"
                    | "koa"
                    | "hono"
                    | "pg"
                    | "mysql2"
                    | "mongoose"
                    | "fs"
                    | "http"
                    | "child_process"
                    | "server-only"
                    | "nodemailer"
                    | "better-sqlite3"
                    | "@fastify"
                    | "sharp"
            );
        if servidor {
            self.h.en_servidor = true;
        }
    }

    fn reexportacion(&mut self, n: Node) {
        let Some(de) = n.child_by_field_name("source") else {
            return;
        };
        let espec = self.t(de).trim_matches(['\'', '"']).to_owned();
        let mut alguno = false;
        for clausula in hijos(n).into_iter().filter(|x| x.kind() == "export_clause") {
            for e in hijos(clausula) {
                if let Some(nom) = e.child_by_field_name("name") {
                    let sale = e.child_by_field_name("alias").unwrap_or(nom);
                    self.h.reexporta.push((self.t(sale).into(), self.t(nom).into(), espec.clone()));
                    alguno = true;
                }
            }
        }
        if !alguno {
            self.h.reexporta.push(("*".into(), "*".into(), espec.clone()));
        }
        self.h.importa.push(Importa { espec, nombres: vec![], linea: linea(n) });
    }

    /// Una dirección que no está en una petición conocida, pero puede llegar a una.
    fn texto_suelto(&mut self, n: Node) {
        let padre = n.parent().map_or("", |p| p.kind());
        if self.usados.contains(&n.start_byte())
            || matches!(padre, "binary_expression" | "jsx_attribute" | "import_statement" | "literal_type")
        {
            return;
        }
        let Some(camino) = self.texto_de(n, 0).and_then(|s| limpiar_camino(&s)).filter(|c| c.len() > 1) else {
            return;
        };
        self.h.llamadas.push(Llamada { metodo: None, funcion: TEXTO.into(), camino, linea: linea(n), segura: false });
    }

    /// `<a href={`/api/…`}>`, `<img src=…>`, `<form action=…>`
    fn atributo(&mut self, n: Node) {
        let partes = hijos(n);
        let [nombre, valor] = partes.as_slice() else {
            return;
        };
        let dentro = if valor.kind() == "jsx_expression" { valor.named_child(0) } else { Some(*valor) };
        self.usados.extend(dentro.map(|v| pelar(v).start_byte()));
        if !matches!(self.t(*nombre), "href" | "src" | "action") {
            return;
        }
        let valor = if valor.kind() == "jsx_expression" { valor.named_child(0) } else { Some(*valor) };
        if let Some(camino) = valor.and_then(|v| self.texto_de(v, 0)).and_then(|s| limpiar_camino(&s)) {
            self.h.llamadas.push(Llamada {
                metodo: Some("GET".into()),
                funcion: String::new(),
                camino,
                linea: linea(n),
                segura: false,
            });
        }
    }

    /// `api.subir = … pedir('POST', …)` → el método está escrito dentro del envoltorio.
    fn envoltorio(&mut self, nombre: &str, cuerpo: Node) {
        let mut vistos: Vec<String> = Vec::new();
        let mut pila = vec![cuerpo];
        while let Some(x) = pila.pop() {
            if x.kind() == "string" {
                let s = self.t(x).trim_matches(['\'', '"']);
                if matches!(s, "GET" | "POST" | "PUT" | "PATCH" | "DELETE") && !vistos.iter().any(|v| v == s) {
                    vistos.push(s.to_owned());
                }
            }
            pila.extend(hijos(x));
        }
        if let [unico] = vistos.as_slice() {
            self.h.envoltorios.push((nombre.to_owned(), unico.clone()));
        }
    }

    /// Devuelve `true` si ya visitó lo de adentro.
    fn llamada(&mut self, n: Node, env: &mut Entorno) -> bool {
        let (Some(f), Some(args)) = (n.child_by_field_name("function"), n.child_by_field_name("arguments")) else {
            return false;
        };
        let f = pelar(f);
        let args = if args.kind() == "arguments" { hijos(args) } else { vec![] };
        let args: Vec<Node> = args.into_iter().filter(|a| a.kind() != "comment").collect();

        if f.kind() == "member_expression" {
            let objeto = f.child_by_field_name("object").map(pelar);
            let metodo = f.child_by_field_name("property").map(|p| self.t(p)).unwrap_or("");
            if let Some(r) = objeto.and_then(|o| env.get(self.t(o)).cloned()) {
                if VERBOS.contains(&metodo)
                    && args.len() >= 2
                    && let Some(camino) =
                        self.texto_de(args[0], 0).filter(|c| c.is_empty() || c.starts_with(['/', '*']))
                {
                    self.usados.insert(pelar(args[0]).start_byte());
                    self.ruta(&metodo.to_ascii_uppercase(), camino, &r, n);
                    return false;
                }
                if metodo == "route" {
                    return self.ruta_en_objeto(&args, &r, n);
                }
                if matches!(metodo, "register" | "use") && !args.is_empty() {
                    return self.montar(&args, &r, env);
                }
            }
        }

        // `rutasPedidosPanel(panel as App, ctx)`: la función recibe la app con su prefijo.
        if f.kind() == "identifier"
            && let Some(r) = args.first().and_then(|a| env.get(self.t(pelar(*a))).cloned())
        {
            self.h.montajes.push(Montaje {
                padre: r.ambito,
                prefijo: r.prefijo,
                hijo: Hijo::Nombre(self.t(f).to_owned()),
            });
        }
        if self.t(f) == "require"
            && let Some(espec) = args.first().and_then(|a| self.texto_de(*a, 0))
        {
            let local = n
                .parent()
                .filter(|p| p.kind() == "variable_declarator")
                .and_then(|p| p.child_by_field_name("name"))
                .map(|x| (self.t(x).to_owned(), "default".to_owned()));
            self.marcar_paquete(&espec);
            self.h.importa.push(Importa { espec, nombres: local.into_iter().collect(), linea: linea(n) });
        }
        // `import('./pagina')`
        if f.kind() == "import"
            && let Some(espec) = args.first().and_then(|a| self.texto_de(*a, 0))
        {
            self.h.importa.push(Importa { espec, nombres: vec![], linea: linea(n) });
        }
        self.peticion(n, f, &args);
        false
    }

    fn ruta(&mut self, metodo: &str, camino: String, r: &Receptor, n: Node) {
        self.h.rutas.push(RutaCruda {
            metodo: if metodo == "ALL" { "CUALQUIERA".into() } else { metodo.into() },
            camino,
            ambito: r.ambito.clone(),
            prefijo: r.prefijo.clone(),
            linea: linea(n),
            fin: fin(n),
        });
    }

    fn ruta_en_objeto(&mut self, args: &[Node], r: &Receptor, n: Node) -> bool {
        let Some(o) = args.first().filter(|a| a.kind() == "object") else {
            return false;
        };
        let Some(camino) =
            self.propiedad(*o, "url").or_else(|| self.propiedad(*o, "path")).and_then(|v| self.texto_de(v, 0))
        else {
            return false;
        };
        let metodos: Vec<String> = match self.propiedad(*o, "method") {
            Some(v) if v.kind() == "array" => hijos(v).into_iter().filter_map(|x| self.texto_de(x, 0)).collect(),
            Some(v) => self.texto_de(v, 0).into_iter().collect(),
            None => vec![],
        };
        for m in metodos {
            self.ruta(&m.to_ascii_uppercase(), camino.clone(), r, n);
        }
        false
    }

    fn propiedad<'t>(&self, objeto: Node<'t>, nombre: &str) -> Option<Node<'t>> {
        hijos(objeto).into_iter().find_map(|p| {
            let clave = p.child_by_field_name("key")?;
            (self.t(clave).trim_matches(['\'', '"']) == nombre).then(|| p.child_by_field_name("value"))?
        })
    }

    /// `app.register(plugin, { prefix })` y `app.use('/prefijo', router)`.
    fn montar(&mut self, args: &[Node], r: &Receptor, env: &mut Entorno) -> bool {
        let mut prefijo = r.prefijo.clone();
        let mut resto = args;
        if let Some(p) = self.texto_de(args[0], 0) {
            prefijo = unir(&prefijo, &p);
            resto = &args[1..];
        } else if let Some(p) = args
            .get(1)
            .filter(|a| a.kind() == "object")
            .and_then(|o| self.propiedad(*o, "prefix"))
            .and_then(|v| self.texto_de(v, 0))
        {
            prefijo = unir(&prefijo, &p);
        }
        for a in resto {
            let a = pelar(*a);
            if es_funcion(a) {
                let mut propio = env.clone();
                if let Some(p) = primer_parametro(a) {
                    let patron = p.child_by_field_name("pattern").unwrap_or(p);
                    let dentro = Receptor { ambito: r.ambito.clone(), prefijo: prefijo.clone() };
                    propio.insert(self.t(patron).to_owned(), dentro);
                }
                for h in hijos(a) {
                    self.visitar(h, &mut propio);
                }
                continue;
            }
            if a.kind() == "identifier" {
                self.h.montajes.push(Montaje {
                    padre: r.ambito.clone(),
                    prefijo: prefijo.clone(),
                    hijo: Hijo::Nombre(self.t(a).to_owned()),
                });
            }
            self.visitar(a, env);
        }
        true
    }

    fn peticion(&mut self, n: Node, f: Node, args: &[Node]) {
        let Some(primero) = args.first() else { return };
        let Some(crudo) = self.texto_de(*primero, 0) else {
            return;
        };
        let Some(camino) = limpiar_camino(&crudo) else {
            return;
        };
        self.usados.insert(pelar(*primero).start_byte());
        let funcion = self.t(f).to_owned();
        let ultimo = funcion.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let es_fetch = ultimo == "fetch";
        let verbo = match ultimo.as_str() {
            "get" | "post" | "put" | "patch" | "delete" => Some(ultimo.to_ascii_uppercase()),
            "del" => Some("DELETE".into()),
            _ => None,
        };
        let metodo = if es_fetch {
            let opciones = args.get(1).filter(|a| a.kind() == "object");
            match opciones.and_then(|o| self.propiedad(*o, "method")) {
                Some(v) => self.texto_de(v, 0).map(|m| m.to_ascii_uppercase()),
                None => Some("GET".into()),
            }
        } else {
            verbo.clone()
        };
        let segura = es_fetch || (verbo.is_some() && camino.len() > 1);
        self.h.llamadas.push(Llamada { metodo, funcion, camino, linea: linea(n), segura });
    }
}

fn primer_parametro(f: Node) -> Option<Node> {
    if let Some(p) = f.child_by_field_name("parameter") {
        return Some(p);
    }
    f.child_by_field_name("parameters")?.named_child(0)
}
