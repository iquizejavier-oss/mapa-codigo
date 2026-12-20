//! Lo que el análisis entrega a la interfaz. Todo lo demás del núcleo existe para llenar esto.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Parte {
    Front,
    Back,
    Datos,
    Pruebas,
    Config,
    Documentos,
    Otros,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Simbolo {
    pub nombre: String,
    /// «función», «clase», «componente», «tabla»…
    pub tipo: String,
    pub linea: usize,
    pub fin: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Archivo {
    /// Ruta relativa con `/`. Es también el identificador.
    pub id: String,
    pub parte: Parte,
    /// Por qué se clasificó así, en palabras simples.
    pub motivo: String,
    /// La clasificación la puso el usuario a mano.
    pub corregido: bool,
    pub lenguaje: String,
    pub lineas: usize,
    pub bytes: u64,
    pub modulo: String,
    pub declara_apis: bool,
    /// Es una página o pantalla que abre una persona.
    pub es_pantalla: bool,
    pub simbolos: Vec<Simbolo>,
    /// Primer comentario del archivo: lo que escribió quien lo programó.
    pub nota_autor: Option<String>,
    /// Puede tener claves: nunca se muestra entero a la IA.
    pub sensible: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Ruta {
    /// `GET /api/pedidos/:id`
    pub id: String,
    pub metodo: String,
    pub camino: String,
    pub archivo: String,
    pub linea: usize,
    pub fin: usize,
    /// Devuelve una página armada en el servidor, no datos.
    pub es_pagina: bool,
    /// `false` si no se pudo comprobar la dirección completa.
    pub confirmada: bool,
    pub tablas: Vec<String>,
    /// Páginas HTML que arma al responder.
    pub plantillas: Vec<String>,
    /// Funciones por las que pasa el pedido, en orden.
    pub pasos: Vec<Paso>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Paso {
    pub archivo: String,
    pub simbolo: String,
    pub linea: usize,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum TipoConexion {
    /// Un archivo usa código de otro.
    Importa,
    /// Un archivo llama a una ruta (`hacia` es el id de la ruta).
    Llama,
    /// Una ruta o archivo arma una plantilla.
    Plantilla,
    /// Un archivo lee o escribe una tabla (`hacia` es el nombre de la tabla).
    Tabla,
    /// Un archivo habla con un servicio de internet (`hacia` es el dominio).
    Externo,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Conexion {
    pub desde: String,
    pub hacia: String,
    pub tipo: TipoConexion,
    pub linea: usize,
    pub confirmada: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Tabla {
    pub nombre: String,
    pub archivo: String,
    pub linea: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LlamadaSuelta {
    pub archivo: String,
    pub linea: usize,
    pub metodo: Option<String>,
    pub camino: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Apartado {
    pub camino: String,
    pub motivo: String,
    pub archivos: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Analisis {
    pub nombre: String,
    pub raiz: String,
    pub archivos: Vec<Archivo>,
    pub rutas: Vec<Ruta>,
    pub conexiones: Vec<Conexion>,
    pub tablas: Vec<Tabla>,
    /// Llamadas a direcciones que ningún archivo del repo atiende.
    pub llamadas_sueltas: Vec<LlamadaSuelta>,
    /// Lo que se dejó fuera y por qué (código compilado, dependencias…).
    pub apartados: Vec<Apartado>,
    pub tecnologias: Vec<String>,
}
