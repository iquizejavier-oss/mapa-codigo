/** Los mismos tipos que entrega Rust (nucleo/src/modelo.rs), más lo que la pantalla calcula con ellos. */

export type Parte = 'front' | 'back' | 'datos' | 'pruebas' | 'config' | 'documentos' | 'otros'
export type TipoConexion = 'importa' | 'llama' | 'plantilla' | 'tabla' | 'externo'

export interface Simbolo { nombre: string; tipo: string; linea: number; fin: number }
export interface Archivo {
  id: string
  parte: Parte
  motivo: string
  corregido: boolean
  lenguaje: string
  lineas: number
  bytes: number
  modulo: string
  declara_apis: boolean
  es_pantalla: boolean
  simbolos: Simbolo[]
  nota_autor: string | null
  sensible: boolean
}
export interface Paso { archivo: string; simbolo: string; linea: number }
export interface Ruta {
  id: string
  metodo: string
  camino: string
  archivo: string
  linea: number
  fin: number
  es_pagina: boolean
  confirmada: boolean
  tablas: string[]
  plantillas: string[]
  pasos: Paso[]
}
export interface Conexion { desde: string; hacia: string; tipo: TipoConexion; linea: number; confirmada: boolean }
export interface Tabla { nombre: string; archivo: string; linea: number }
export interface Analisis {
  nombre: string
  raiz: string
  archivos: Archivo[]
  rutas: Ruta[]
  conexiones: Conexion[]
  tablas: Tabla[]
  llamadas_sueltas: { archivo: string; linea: number; metodo: string | null; camino: string }[]
  apartados: { camino: string; motivo: string; archivos: number }[]
  tecnologias: string[]
}
export interface Explicacion {
  que_hace: string
  pasos: string[]
  ejemplo: string
  palabras: { termino: string; significado: string }[]
}
export interface PasoLectura { desde: number; hasta: number; titulo: string; explica: string; como_se_escribe: string }
/** Un archivo explicado por Claude tramo por tramo, para leerlo junto al código. */
export interface Lectura { resumen: string; pasos: PasoLectura[]; palabras: { termino: string; significado: string }[] }
/** La cuenta de Claude de la PC donde se abre el programa. */
export interface CuentaClaude { correo: string | null; plan: string | null; entro: boolean }
export interface Repo {
  nombre: string
  descripcion: string
  lenguaje: string
  privado: boolean
  actualizado: string
  descargado: boolean
}
export interface Proyecto {
  analisis: Analisis
  repo: string | null
  hay_claude: boolean
  permiso_claude: boolean
}
export type Objetivo =
  | { tipo: 'repo' }
  | { tipo: 'parte'; id: Parte }
  | { tipo: 'archivo'; id: string }
  | { tipo: 'ruta'; id: string }

/** Lo que la persona tiene elegido. «apis» y «tabla» no se explican con IA, pero sí se pueden elegir. */
export type Seleccion = Objetivo | { tipo: 'apis' } | { tipo: 'tabla'; id: string }

/** Una parada del mapa: las partes más las APIs, que están entre el front y el back. */
export type Linea = Parte | 'apis'

export const PARTES: Record<Linea, { nombre: string; simple: string; explica: string }> = {
  front: { nombre: 'Front', simple: 'Lo que se ve', explica: 'Las pantallas: botones, textos, fotos y formularios que la persona ve y toca.' },
  apis: { nombre: 'APIs', simple: 'Los pedidos', explica: 'Las ventanillas por donde las pantallas piden o envían información. Cada una tiene su dirección.' },
  back: { nombre: 'Back', simple: 'Lo que trabaja detrás', explica: 'Recibe los pedidos, revisa las reglas y decide qué responder. La persona nunca lo ve.' },
  datos: { nombre: 'Datos', simple: 'Lo que se guarda', explica: 'Donde queda la información: cada tabla es como una planilla con filas y columnas.' },
  pruebas: { nombre: 'Pruebas', simple: 'Control de calidad', explica: 'Revisiones automáticas que avisan si un cambio rompió algo.' },
  config: { nombre: 'Configuración', simple: 'Ajustes', explica: 'Cómo se arma, se revisa y se publica el proyecto.' },
  documentos: { nombre: 'Documentos', simple: 'Textos para leer', explica: 'Guías, notas y licencias. No hacen funcionar el programa.' },
  otros: { nombre: 'Otros', simple: 'Sin clasificar', explica: 'Archivos sin pistas claras. Puedes decir tú a qué parte pertenecen.' },
}
export const RECORRIDO: Linea[] = ['front', 'apis', 'back', 'datos']
export const APARTE: Parte[] = ['pruebas', 'config', 'documentos', 'otros']

const VERBOS: Record<string, string> = {
  GET: 'Ver', POST: 'Enviar', PUT: 'Cambiar', PATCH: 'Cambiar', DELETE: 'Borrar', WS: 'Conectarse a',
}

export const nombreArchivo = (id: string) => id.slice(id.lastIndexOf('/') + 1)

/** Imágenes que se pueden ver en la pestaña Código. Las mismas que acepta `nucleo/src/imagen.rs`. */
const IMAGENES = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'bmp', 'ico', 'svg']
export const esImagen = (id: string) => {
  const nombre = nombreArchivo(id)
  const punto = nombre.lastIndexOf('.')
  return punto > 0 && IMAGENES.includes(nombre.slice(punto + 1).toLowerCase())
}
export const carpetaDe = (id: string) => (id.includes('/') ? id.slice(0, id.lastIndexOf('/')) : '')

const separar = (s: string) => s.replace(/([a-záéíóúñ])([A-Z])/g, '$1 $2').replace(/[_-]+/g, ' ').trim()
const conTildes = (s: string) =>
  s.replace(/[a-z]+/gi, (p) => {
    const t = TILDES[p.toLowerCase()]
    return !t ? p : /^[A-Z]/.test(p) ? t.charAt(0).toUpperCase() + t.slice(1) : t
  })
const mayuscula = (s: string) => {
  const t = conTildes(s)
  return t.charAt(0).toUpperCase() + t.slice(1)
}
const ES_GENERICO = /^(index|page|route|layout|main|app|__init__|mod|src)$/i
// Nombres de carpetas y archivos que en código se escriben sin tilde.
const TILDES: Record<string, string> = {
  comun: 'común', auditoria: 'auditoría', util: 'ayudas', ui: 'piezas visuales', codigo: 'código', promocion: 'promoción', publico: 'público', public: 'archivos públicos',
  templates: 'plantillas', static: 'archivos fijos', components: 'componentes', hooks: 'comportamientos', styles: 'estilos', tests: 'pruebas', routes: 'rutas', services: 'servicios', models: 'modelos',
  paginas: 'páginas', modulos: 'módulos', configuracion: 'configuración', categorias: 'categorías', imagenes: 'imágenes', sesion: 'sesión', boton: 'botón', catalogo: 'catálogo', busqueda: 'búsqueda', informacion: 'información', db: 'base de datos', lib: 'ayudas', libs: 'ayudas', utils: 'ayudas',
}

/** «web/src/paginas/MarcasCategorias.tsx» → «Marcas Categorias». Los nombres genéricos toman el de su carpeta. */
export function nombreSimple(id: string): string {
  const base = nombreArchivo(id).replace(/(?<=.)\.[^.]+$/, '')
  if (!ES_GENERICO.test(base)) return mayuscula(separar(base))
  const carpetas = carpetaDe(id).split('/').filter((c) => c && !/^(src|app|\(.*\)|\[.*\])$/.test(c))
  const ultima = carpetas.at(-1)
  return ultima ? mayuscula(separar(ultima)) : mayuscula(base)
}

/** «panel/pedidos» → «panel › pedidos» */
export const grupoSimple = (g: string) => g.split('/').map((t) => conTildes(separar(t).toLowerCase())).join(' › ')

/** «GET /api/panel/pedidos/:id» → «Ver panel › pedidos (uno)». */
export function rutaSimple(r: Pick<Ruta, 'metodo' | 'camino'>): string {
  const tramos = r.camino.split('/').filter(Boolean)
  const fijos = tramos.filter((t) => t !== 'api' && !/^[:{*]/.test(t)).map((t) => conTildes(separar(t).toLowerCase()))
  const ultimo = tramos.at(-1) ?? ''
  const uno = /^[:{]/.test(ultimo) ? ' (uno)' : ''
  return `${VERBOS[r.metodo] ?? 'Usar'} ${fijos.join(' › ') || 'la página de inicio'}${uno}`
}

export const plural = (n: number, uno: string, varios: string) => `${n.toLocaleString('es-BO')} ${n === 1 ? uno : varios}`

/** Búsquedas ya armadas: las pantallas no recorren miles de conexiones en cada dibujo. */
export interface Indice {
  archivo: Map<string, Archivo>
  ruta: Map<string, Ruta>
  tabla: Map<string, Tabla>
  salen: Map<string, Conexion[]>
  llegan: Map<string, Conexion[]>
  porParte: Map<Parte, Archivo[]>
}

function agrupar<T, K>(lista: T[], clave: (x: T) => K): Map<K, T[]> {
  const m = new Map<K, T[]>()
  for (const x of lista) {
    const k = clave(x)
    const grupo = m.get(k)
    if (grupo) grupo.push(x)
    else m.set(k, [x])
  }
  return m
}

export function indexar(a: Analisis): Indice {
  return {
    archivo: new Map(a.archivos.map((f) => [f.id, f])),
    ruta: new Map(a.rutas.map((r) => [r.id, r])),
    tabla: new Map(a.tablas.map((t) => [t.nombre, t])),
    salen: agrupar(a.conexiones, (c) => c.desde),
    llegan: agrupar(a.conexiones, (c) => c.hacia),
    porParte: agrupar(a.archivos, (f) => f.parte),
  }
}

/** Primer tramo con significado de la dirección, para agrupar las APIs. */
export function grupoDeRuta(camino: string): string {
  const t = camino.split('/').filter(Boolean)
  const desde = t[0] === 'api' ? 1 : 0
  const utiles = t.slice(desde).filter((x) => !/^[:{*]/.test(x))
  return utiles.length > 1 && desde === 1 ? utiles.slice(0, 2).join('/') : (utiles[0] ?? 'inicio')
}
