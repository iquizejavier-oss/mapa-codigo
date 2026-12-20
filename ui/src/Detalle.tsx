import { useEffect } from 'react'
import {
  APARTE, type Archivo, type Conexion, type Indice, nombreSimple, type Objetivo, type Parte, PARTES, plural, type Proyecto, rutaSimple, type Seleccion,
} from './modelo'
import { PedirAClaude } from './Claude'
import type { Explicaciones } from './useExplicaciones'

interface Props {
  proyecto: Proyecto
  ix: Indice
  seleccion: Seleccion
  tecnica: boolean
  explicaciones: Explicaciones
  alElegir: (s: Seleccion) => void
  alVerCodigo: (id: string, linea?: number | null) => void
  alCambiarParte: (id: string, parte: Parte | null) => void
}

export function Detalle(p: Props) {
  const s = p.seleccion
  return (
    <aside className="detalle" aria-label="Explicación">
      {s.tipo === 'repo' ? <DeRepo {...p} /> : null}
      {s.tipo === 'parte' ? <DeParte {...p} id={s.id} /> : null}
      {s.tipo === 'apis' ? <><h2>APIs</h2><p>{PARTES.apis.explica}</p><p className="tenue">Elige una dirección en la pestaña APIs para ver su recorrido y pedir su explicación.</p></> : null}
      {s.tipo === 'archivo' ? <DeArchivo {...p} archivo={p.ix.archivo.get(s.id)!} /> : null}
      {s.tipo === 'ruta' ? <DeRuta {...p} id={s.id} /> : null}
      {s.tipo === 'tabla' ? <DeTabla {...p} id={s.id} /> : null}
      {s.tipo !== 'apis' && s.tipo !== 'tabla' ? <Explicacion key={JSON.stringify(s)} {...p} objetivo={s} /> : null}
    </aside>
  )
}

function DeRepo({ proyecto: { analisis: a }, ix, tecnica }: Props) {
  const pantallas = (ix.porParte.get('front') ?? []).filter((f) => f.es_pantalla).length
  const frases = [
    pantallas ? plural(pantallas, 'pantalla', 'pantallas') : '',
    a.rutas.length ? plural(a.rutas.length, 'dirección para pedir o enviar información', 'direcciones para pedir o enviar información') : '',
    a.tablas.length ? plural(a.tablas.length, 'tabla de datos', 'tablas de datos') : '',
  ].filter(Boolean)
  return (
    <>
      <h2>{a.nombre}</h2>
      <p>Tiene {plural(a.archivos.length, 'archivo', 'archivos')}{frases.length ? `: ${new Intl.ListFormat('es').format(frases)}` : ''}.</p>
      {a.tecnologias.length ? <p>Está hecho con {new Intl.ListFormat('es').format(a.tecnologias)}.</p> : null}
      {tecnica && a.apartados.length ? (
        <details>
          <summary>Lo que no se analizó</summary>
          <ul>{a.apartados.slice(0, 30).map((x) => <li key={x.camino}><code>{x.camino}</code> {x.motivo}</li>)}</ul>
        </details>
      ) : null}
      {tecnica && a.llamadas_sueltas.length ? (
        <details>
          <summary>{plural(a.llamadas_sueltas.length, 'pedido sin destino', 'pedidos sin destino')}</summary>
          <p>Direcciones que el código llama y que ningún archivo del proyecto atiende.</p>
          <ul>{a.llamadas_sueltas.slice(0, 50).map((l) => <li key={`${l.archivo}:${l.linea}:${l.camino}`}><code>{l.metodo} {l.camino}</code> en {l.archivo}:{l.linea}</li>)}</ul>
        </details>
      ) : null}
    </>
  )
}

const A_LA_VISTA = 80

function DeParte({ ix, id, tecnica, alElegir }: Props & { id: Parte }) {
  const archivos = ix.porParte.get(id) ?? []
  // Primero el código; las imágenes y letras al final.
  const orden = archivos.toSorted((a, b) => Number(b.lineas > 0) - Number(a.lineas > 0) || a.id.localeCompare(b.id, 'es'))
  return (
    <>
      <h2>{PARTES[id].nombre}</h2>
      <p>{PARTES[id].explica}</p>
      <details>
        <summary>{plural(archivos.length, 'archivo', 'archivos')}</summary>
        <ul>
          {orden.slice(0, A_LA_VISTA).map((f) => (
            <li key={f.id}><button className="enlace" title={f.id} onClick={() => alElegir({ tipo: 'archivo', id: f.id })}>{tecnica ? f.id : nombreSimple(f.id)}</button></li>
          ))}
        </ul>
        {orden.length > A_LA_VISTA ? <p className="tenue">Y {orden.length - A_LA_VISTA} más. Están todos en la pestaña Código.</p> : null}
      </details>
    </>
  )
}

function DeArchivo(p: Props & { archivo: Archivo }) {
  const { archivo: f, ix, tecnica } = p
  return (
    <>
      <h2>{tecnica ? f.id.split('/').at(-1) : nombreSimple(f.id)}</h2>
      <p><button className="enlace" onClick={() => p.alVerCodigo(f.id)}>{f.id}</button></p>
      {f.nota_autor ? <blockquote><p>{f.nota_autor}</p><footer>Nota de quien lo programó</footer></blockquote> : null}
      <label className="campo">
        Parte
        <select value={f.parte} onChange={(e) => p.alCambiarParte(f.id, e.target.value as Parte)}>
          {(['front', 'back', 'datos', ...APARTE] as Parte[]).map((x) => <option key={x} value={x}>{PARTES[x].nombre}</option>)}
        </select>
      </label>
      <p className="tenue">
        {f.motivo}.{' '}
        {f.corregido ? <button className="enlace" onClick={() => p.alCambiarParte(f.id, null)}>Volver a la automática</button> : null}
      </p>
      {f.sensible ? <p className="nota">Puede tener claves: no se muestra ni se envía a Claude.</p> : null}
      <Conexiones titulo="Se apoya en" lista={ix.salen.get(f.id)} lado="hacia" {...p} />
      <Conexiones titulo="Lo usan" lista={ix.llegan.get(f.id)} lado="desde" {...p} />
      {tecnica && f.simbolos.length ? (
        <details>
          <summary>{plural(f.simbolos.length, 'pieza adentro', 'piezas adentro')}</summary>
          <ul>{f.simbolos.map((s) => <li key={`${s.linea}${s.nombre}`}><button className="enlace" onClick={() => p.alVerCodigo(f.id, s.linea)}>{s.nombre}<small>{s.tipo}, línea {s.linea}</small></button></li>)}</ul>
        </details>
      ) : null}
    </>
  )
}

function DeRuta({ ix, id, tecnica }: Props & { id: string }) {
  const r = ix.ruta.get(id)!
  return (
    <>
      <h2>{tecnica ? <code>{r.id}</code> : rutaSimple(r)}</h2>
      <p>{r.es_pagina ? 'Al abrir esta dirección, el servidor arma una página y la devuelve lista.' : r.metodo === 'GET' ? 'Una pantalla pide información por aquí y recibe los datos.' : 'Una pantalla envía información por aquí para que el servidor haga algo con ella.'}</p>
      {r.tablas.length ? <p>Toca {plural(r.tablas.length, 'tabla', 'tablas')}: {new Intl.ListFormat('es').format(r.tablas)}.</p> : null}
    </>
  )
}

function DeTabla(p: Props & { id: string }) {
  const t = p.ix.tabla.get(p.id)!
  const rutas = p.proyecto.analisis.rutas.filter((r) => r.tablas.includes(p.id))
  return (
    <>
      <h2>{t.nombre}</h2>
      <p>Una tabla: guarda información en filas y columnas, como una planilla.</p>
      <p>Se crea en <button className="enlace" onClick={() => p.alVerCodigo(t.archivo, t.linea)}>{t.archivo}</button></p>
      <Conexiones titulo="La usan" lista={(p.ix.llegan.get(t.nombre) ?? []).filter((c) => c.tipo === 'tabla')} lado="desde" {...p} />
      {rutas.length ? (
        <details open={rutas.length <= 8}>
          <summary>{plural(rutas.length, 'dirección la toca', 'direcciones la tocan')}</summary>
          <ul>{rutas.map((r) => <li key={r.id}><button className="enlace" onClick={() => p.alElegir({ tipo: 'ruta', id: r.id })}>{p.tecnica ? r.id : rutaSimple(r)}</button></li>)}</ul>
        </details>
      ) : null}
    </>
  )
}

export function Conexiones({ titulo, lista, lado, ix, tecnica, alElegir }: {
  titulo: string; lista: Conexion[] | undefined; lado: 'desde' | 'hacia'; ix: Indice; tecnica: boolean; alElegir: (s: Seleccion) => void
}) {
  if (!lista?.length) return null
  const unicas = [...new Map(lista.map((c) => [c[lado], c])).values()]
  const boton = (c: Conexion) => {
    const id = c[lado]
    const ruta = ix.ruta.get(id)
    const destino: Seleccion | null = ruta ? { tipo: 'ruta', id } : ix.archivo.has(id) ? { tipo: 'archivo', id } : c.tipo === 'tabla' ? { tipo: 'tabla', id } : null
    const nombre = tecnica ? id : ruta ? rutaSimple(ruta) : ix.archivo.has(id) ? nombreSimple(id) : id
    const linea = ruta ? 'apis' : c.tipo === 'externo' ? 'externo' : c.tipo === 'tabla' && lado === 'hacia' ? 'datos' : ix.archivo.get(id)?.parte
    return (
      <li key={id} data-linea={linea}>
        <i className="punto" aria-hidden="true" />
        {destino ? <button className="enlace" title={id} onClick={() => alElegir(destino)}>{nombre}</button> : <span>{nombre}</span>}
        {c.confirmada ? null : <small>probable</small>}
      </li>
    )
  }
  return (
    <details open={unicas.length <= 12}>
      <summary>{titulo} ({unicas.length})</summary>
      <ul className="conexiones">{unicas.map(boton)}</ul>
    </details>
  )
}

const ETIQUETA: Record<Objetivo['tipo'], string> = {
  repo: 'Explicar el proyecto con Claude',
  parte: 'Explicar esta parte con Claude',
  archivo: 'Explicar este archivo con Claude',
  ruta: 'Explicar esta dirección con Claude',
}
/** Lo que recibe Claude en cada caso. Se dice antes de pulsar, para que nadie se sorprenda. */
const ENVIA: Record<Objetivo['tipo'], string> = {
  repo: 'Claude recibe la lista de pantallas, de direcciones y de tablas, y el LEEME del proyecto. No recibe el código. Te devuelve para qué sirve y cómo trabajan juntas sus partes.',
  parte: 'Claude recibe la lista de archivos de esta parte y los nombres de sus funciones. No recibe el código. Te devuelve qué hace esta parte.',
  archivo: 'Claude lee el código de este archivo y los nombres de los archivos con los que se conecta.',
  ruta: 'Claude lee el código de esta dirección y de las funciones por las que pasa el pedido. Te devuelve qué pasa, de principio a fin, cuando llega.',
}

function Explicacion({ objetivo, proyecto, ix, explicaciones: ex, alVerCodigo }: Props & { objetivo: Objetivo }) {
  const clave = JSON.stringify(objetivo)
  const { buscarGuardada, buscarLectura } = ex
  const archivo = objetivo.tipo === 'archivo' ? ix.archivo.get(objetivo.id) : undefined
  useEffect(() => {
    const o = JSON.parse(clave) as Objetivo
    // Un archivo se explica con su lectura paso a paso: una sola consulta da el resumen y las burbujas.
    void (o.tipo === 'archivo' ? buscarLectura(o.id) : buscarGuardada(o))
  }, [clave, buscarGuardada, buscarLectura, proyecto.analisis])

  if (archivo && (archivo.sensible || archivo.lineas === 0)) return null

  if (archivo) {
    const estado = ex.lecturaDe(archivo.id)
    if (estado.estado === 'lista') {
      const { e } = estado
      return (
        <section className="explicacion">
          <h3>Qué hace</h3>
          <p>{e.resumen}</p>
          <p><button className="enlace" onClick={() => alVerCodigo(archivo.id)}>Leerlo paso a paso, con burbujas sobre el código</button></p>
          {e.palabras.length ? <><h3>Palabras nuevas</h3><dl>{e.palabras.map((x) => <div key={x.termino}><dt>{x.termino}</dt><dd>{x.significado}</dd></div>)}</dl></> : null}
          <p className="tenue">Lo escribió Claude leyendo el código. Puede equivocarse.</p>
        </section>
      )
    }
    return (
      <PedirAClaude
        hayClaude={proyecto.hay_claude}
        permiso={ex.permiso}
        estado={estado}
        etiqueta="Explicar este archivo con Claude"
        envia={`Claude lee el código de este archivo (${plural(archivo.lineas, 'línea', 'líneas')}) y los nombres de los archivos con los que se conecta. No recibe nada más.`}
        pensando="Claude está leyendo el archivo. Las burbujas aparecen sobre el código cuando termina."
        alPedir={(dar) => {
          alVerCodigo(archivo.id)
          void ex.leer(archivo.id, dar)
        }}
      />
    )
  }

  const estado = ex.de(objetivo)
  if (estado.estado === 'lista') {
    const { e } = estado
    return (
      <section className="explicacion">
        <h3>Qué hace</h3>
        <p>{e.que_hace}</p>
        {e.pasos.length ? <><h3>Cómo funciona</h3><ol>{e.pasos.map((x) => <li key={x}>{x}</li>)}</ol></> : null}
        {e.ejemplo ? <><h3>Para imaginarlo</h3><p>{e.ejemplo}</p></> : null}
        {e.palabras.length ? <><h3>Palabras nuevas</h3><dl>{e.palabras.map((x) => <div key={x.termino}><dt>{x.termino}</dt><dd>{x.significado}</dd></div>)}</dl></> : null}
        <p className="tenue">Lo escribió Claude leyendo el código. Puede equivocarse.</p>
      </section>
    )
  }
  return (
    <PedirAClaude
      hayClaude={proyecto.hay_claude}
      permiso={ex.permiso}
      estado={estado}
      etiqueta={ETIQUETA[objetivo.tipo]}
      envia={ENVIA[objetivo.tipo]}
      pensando="Claude está leyendo el código. Puedes seguir mirando otras cosas."
      alPedir={(dar) => void ex.explicar(objetivo, dar)}
    />
  )
}
