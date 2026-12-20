/** Qué cajas y líneas se dibujan en el mapa, según lo que la persona abrió. Sin React: se prueba solo. */

import { agruparRutas, columnaDe } from './grupos'
import { type Analisis, grupoSimple, type TipoConexion, type Indice, type Linea, nombreArchivo, nombreSimple, plural, rutaSimple, type Seleccion } from './modelo'

export interface Caja {
  id: string
  linea: Linea | 'externo'
  nivel: 0 | 1 | 2
  titulo: string
  detalle: string
  /** Tiene algo adentro para abrir. */
  abre: boolean
  abierta: boolean
  selecciona: Seleccion | null
  x: number
  y: number
}
export type Relacion = TipoConexion | 'atiende'
export interface Trazo {
  id: string; desde: string; hacia: string; cuantas: number; confirmada: boolean; linea: Caja['linea']
  /** La relación que más se repite entre las dos cajas: de ahí sale la frase de la línea. */
  tipo: Relacion
  porTipo: Partial<Record<Relacion, number>>
}

/** Como en un mapa conceptual: «Front pide datos a APIs», «APIs las atiende Back». */
export function frase(t: Trazo): string {
  switch (t.tipo) {
    case 'llama': return 'pide datos a'
    case 'atiende': return t.cuantas > 1 ? 'las atiende' : 'la atiende'
    case 'tabla': return 'guarda y lee en'
    case 'externo': return 'se conecta a'
    case 'plantilla': return 'muestra con'
    case 'importa': return 'usa'
  }
}

export const ANCHO = 216
export const ALTO = [112, 46, 40] as const
const SEPARACION_X = 348
const MAX_HIJOS = 60

/** `P:front` (parte), `M:front:web/src` (módulo), `A:ruta` (archivo), `G:panel/pedidos`, `R:GET /x`, `T:tabla`, `E:dominio` */
export function armarMapa(a: Analisis, ix: Indice, abiertas: ReadonlySet<string>, tecnica: boolean): { cajas: Caja[]; trazos: Trazo[] } {
  const cajas: Caja[] = []
  /** Cada cosa del proyecto → la caja visible que la representa. */
  const visible = new Map<string, string>()

  const hasta: number[] = []
  const columna = (linea: Caja['linea'], lista: Omit<Caja, 'x' | 'y'>[]) => {
    // Internet va debajo de los datos: los dos son lugares a los que acude el back.
    let y = hasta[columnaDe(linea)] ?? 0
    if (y) y += 40
    for (const c of lista) {
      cajas.push({ ...c, x: columnaDe(linea) * SEPARACION_X + c.nivel * 14, y })
      y += ALTO[c.nivel] + (c.nivel === 0 ? 18 : 8)
    }
    hasta[columnaDe(linea)] = y
  }

  for (const parte of ['front', 'back', 'datos'] as const) {
    const archivos = ix.porParte.get(parte) ?? []
    if (archivos.length === 0 && !(parte === 'datos' && a.tablas.length)) continue
    const raiz = `P:${parte}`
    const abierta = abiertas.has(raiz)
    const lista: Omit<Caja, 'x' | 'y'>[] = []
    const pantallas = archivos.filter((f) => f.es_pantalla).length
    const detalle =
      parte === 'front' && pantallas ? plural(pantallas, 'pantalla', 'pantallas')
      : parte === 'datos' && a.tablas.length ? plural(a.tablas.length, 'tabla', 'tablas')
      : plural(archivos.length, 'archivo', 'archivos')
    lista.push({ id: raiz, linea: parte, nivel: 0, titulo: parte, detalle, abre: true, abierta, selecciona: { tipo: 'parte', id: parte } })

    if (parte === 'datos') {
      for (const t of a.tablas) {
        visible.set(`tabla:${t.nombre}`, abierta ? `T:${t.nombre}` : raiz)
        if (abierta) lista.push({ id: `T:${t.nombre}`, linea: 'datos', nivel: 1, titulo: t.nombre, detalle: '', abre: false, abierta: false, selecciona: { tipo: 'tabla', id: t.nombre } })
      }
    }
    const modulos = Map.groupBy(archivos, (f) => f.modulo)
    // «web» y «web/src» se leerían igual: en ese caso se muestra la carpeta completa.
    const repetidos = Map.groupBy(modulos.keys(), nombreSimple)
    for (const [modulo, dentro] of [...modulos].sort((x, y) => y[1].length - x[1].length)) {
      const id = `M:${parte}:${modulo}`
      const moduloAbierto = abierta && abiertas.has(id)
      // Las imágenes y letras no tienen conexiones: se cuentan, pero no se dibujan una por una.
      const codigo = dentro.filter((f) => f.lineas > 0)
      if (abierta) {
        lista.push({ id, linea: parte, nivel: 1, titulo: tecnica || repetidos.get(nombreSimple(modulo))!.length > 1 ? modulo : nombreSimple(modulo), detalle: String(dentro.length), abre: codigo.length > 0, abierta: moduloAbierto, selecciona: null })
      }
      dentro.forEach((f) => visible.set(f.id, abierta ? id : raiz))
      if (moduloAbierto) {
        for (const f of codigo.slice(0, MAX_HIJOS)) {
          visible.set(f.id, `A:${f.id}`)
          lista.push({ id: `A:${f.id}`, linea: parte, nivel: 2, titulo: tecnica ? nombreArchivo(f.id) : nombreSimple(f.id), detalle: f.es_pantalla ? 'pantalla' : '', abre: false, abierta: false, selecciona: { tipo: 'archivo', id: f.id } })
        }
      }
    }
    columna(parte, lista)
  }

  if (a.rutas.length) {
    const abierta = abiertas.has('P:apis')
    const lista: Omit<Caja, 'x' | 'y'>[] = [
      { id: 'P:apis', linea: 'apis', nivel: 0, titulo: 'apis', detalle: plural(a.rutas.length, 'dirección', 'direcciones'), abre: true, abierta, selecciona: { tipo: 'apis' } },
    ]
    for (const [grupo, rutas] of agruparRutas(a.rutas)) {
      const id = `G:${grupo}`
      const grupoAbierto = abierta && abiertas.has(id)
      if (abierta) lista.push({ id, linea: 'apis', nivel: 1, titulo: tecnica ? grupo : grupoSimple(grupo), detalle: String(rutas.length), abre: true, abierta: grupoAbierto, selecciona: null })
      for (const r of rutas) {
        visible.set(r.id, grupoAbierto ? `R:${r.id}` : abierta ? id : 'P:apis')
        if (grupoAbierto) lista.push({ id: `R:${r.id}`, linea: 'apis', nivel: 2, titulo: tecnica ? r.id : rutaSimple(r), detalle: '', abre: false, abierta: false, selecciona: { tipo: 'ruta', id: r.id } })
      }
    }
    columna('apis', lista)
  }

  const dominios = [...new Set(a.conexiones.filter((c) => c.tipo === 'externo' && visible.has(c.desde)).map((c) => c.hacia))].sort()
  if (dominios.length) {
    const abierta = abiertas.has('P:externo')
    const lista: Omit<Caja, 'x' | 'y'>[] = [
      { id: 'P:externo', linea: 'externo', nivel: 0, titulo: 'externo', detalle: plural(dominios.length, 'sitio', 'sitios'), abre: true, abierta, selecciona: null },
    ]
    for (const d of dominios) {
      visible.set(`externo:${d}`, abierta ? `E:${d}` : 'P:externo')
      if (abierta) lista.push({ id: `E:${d}`, linea: 'externo', nivel: 1, titulo: d, detalle: '', abre: false, abierta: false, selecciona: null })
    }
    columna('externo', lista)
  }

  const deCaja = new Map(cajas.map((c) => [c.id, c]))
  const trazos = new Map<string, Trazo>()
  const trazar = (desde: string | undefined, hacia: string | undefined, confirmada: boolean, tipo: Relacion) => {
    if (!desde || !hacia || desde === hacia) return
    const id = `${desde}>${hacia}`
    let t = trazos.get(id)
    if (t) {
      t.cuantas++
      t.confirmada ||= confirmada
    } else trazos.set(id, (t = { id, desde, hacia, cuantas: 1, confirmada, linea: deCaja.get(hacia)!.linea, tipo, porTipo: {} }))
    t.porTipo[tipo] = (t.porTipo[tipo] ?? 0) + 1
    if (t.porTipo[tipo]! > (t.porTipo[t.tipo] ?? 0)) t.tipo = tipo
  }
  for (const c of a.conexiones) {
    const hacia = c.tipo === 'tabla' ? `tabla:${c.hacia}` : c.tipo === 'externo' ? `externo:${c.hacia}` : c.hacia
    trazar(visible.get(c.desde), visible.get(hacia), c.confirmada, c.tipo)
  }
  for (const r of a.rutas) trazar(visible.get(r.id), visible.get(r.archivo), r.confirmada, 'atiende')
  return { cajas, trazos: [...trazos.values()] }
}

/** La caja y todo lo que se ve adentro de ella. Las de adentro vienen justo después en la lista. */
export function familia(cajas: Caja[], id: string): Set<string> {
  const desde = cajas.findIndex((c) => c.id === id)
  const todas = new Set<string>()
  if (desde < 0) return todas
  todas.add(id)
  for (let i = desde + 1; i < cajas.length && cajas[i].nivel > cajas[desde].nivel; i++) todas.add(cajas[i].id)
  return todas
}

/** Qué hay que abrir para que se vea lo elegido. */
export function abrirHasta(s: Seleccion, ix: Indice): string[] {
  if (s.tipo === 'archivo') {
    const f = ix.archivo.get(s.id)
    return f ? [`P:${f.parte}`, `M:${f.parte}:${f.modulo}`] : []
  }
  if (s.tipo === 'ruta') {
    const r = ix.ruta.get(s.id)
    return r ? ['P:apis', `G:${agruparRutas([r])[0][0]}`] : []
  }
  return s.tipo === 'tabla' ? ['P:datos'] : []
}

export function cajaDe(s: Seleccion): string | null {
  switch (s.tipo) {
    case 'parte': return `P:${s.id}`
    case 'apis': return 'P:apis'
    case 'archivo': return `A:${s.id}`
    case 'ruta': return `R:${s.id}`
    case 'tabla': return `T:${s.id}`
    case 'repo': return null
  }
}
