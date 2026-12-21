import { css } from '@codemirror/lang-css'
import { html } from '@codemirror/lang-html'
import { javascript } from '@codemirror/lang-javascript'
import { json } from '@codemirror/lang-json'
import { markdown } from '@codemirror/lang-markdown'
import { python } from '@codemirror/lang-python'
import { sql } from '@codemirror/lang-sql'
import { yaml } from '@codemirror/lang-yaml'
import { bracketMatching, foldGutter, HighlightStyle, syntaxHighlighting } from '@codemirror/language'
import { highlightSelectionMatches, search, searchKeymap } from '@codemirror/search'
import { EditorState, type Extension, RangeSetBuilder, StateEffect, StateField } from '@codemirror/state'
import { Decoration, EditorView, gutter, GutterMarker, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumbers } from '@codemirror/view'
import { tags as t } from '@lezer/highlight'
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { armarArbol, type Rama } from './arbol'
import { archivosParaEmpezar, type Burbuja, burbujasDeClaude, burbujasLocales, type Destino } from './burbujas'
import { type Fuente, PanelLectura } from './Lectura'
import { type Analisis, APARTE, esImagen, type Indice, nombreArchivo, nombreSimple, type Parte, PARTES, type Proyecto, type Seleccion } from './modelo'
import type { Lugar } from './PantallaProyecto'
import { leerArchivo, leerImagen, mensajeDe } from './puente'
import type { Explicaciones } from './useExplicaciones'

const COLORES = syntaxHighlighting(HighlightStyle.define([
  { tag: [t.keyword, t.operatorKeyword, t.modifier], color: 'var(--c-clave)' },
  { tag: [t.string, t.special(t.string), t.regexp], color: 'var(--c-texto)' },
  { tag: [t.comment, t.meta], color: 'var(--c-nota)', fontStyle: 'italic' },
  { tag: [t.number, t.bool, t.null], color: 'var(--c-numero)' },
  { tag: [t.function(t.variableName), t.function(t.propertyName), t.definition(t.variableName)], color: 'var(--c-funcion)' },
  { tag: [t.typeName, t.className, t.tagName], color: 'var(--c-tipo)' },
  { tag: [t.propertyName, t.attributeName], color: 'var(--c-propiedad)' },
  { tag: t.heading, fontWeight: '700' },
  { tag: t.link, textDecoration: 'underline' },
]))

function lenguaje(id: string): Extension {
  switch (id.slice(id.lastIndexOf('.') + 1).toLowerCase()) {
    case 'ts': case 'mts': case 'cts': return javascript({ typescript: true })
    case 'tsx': return javascript({ typescript: true, jsx: true })
    case 'js': case 'mjs': case 'cjs': case 'jsx': return javascript({ jsx: true })
    case 'py': return python()
    case 'html': case 'htm': case 'jinja': case 'j2': case 'vue': case 'svelte': case 'svg': case 'xml': return html()
    case 'css': case 'scss': return css()
    case 'json': case 'webmanifest': return json()
    case 'md': return markdown()
    case 'sql': return sql()
    case 'yml': case 'yaml': return yaml()
    default: return []
  }
}

const ES: Extension = EditorState.phrases.of({
  Find: 'Buscar', next: 'siguiente', previous: 'anterior', all: 'todas', 'match case': 'mayúsculas', regexp: 'expresión', 'by word': 'palabra', close: 'cerrar',
})

/** Qué burbujas tiene el archivo y cuál está abierta: lo lee el resaltado y la columna de números. */
const ponerPasos = StateEffect.define<{ burbujas: Burbuja[]; paso: number | null }>()
const pasos = StateField.define<{ burbujas: Burbuja[]; paso: number | null }>({
  create: () => ({ burbujas: [], paso: null }),
  update: (v, tr) => tr.effects.find((e) => e.is(ponerPasos))?.value ?? v,
})

const resaltado = EditorView.decorations.compute([pasos], (st) => {
  const { burbujas, paso } = st.field(pasos)
  const b = paso === null ? undefined : burbujas[paso]
  const r = new RangeSetBuilder<Decoration>()
  if (!b) return r.finish()
  const deco = Decoration.line({ class: 'cm-paso', attributes: { style: `--c: var(--${b.color})` } })
  for (let n = Math.max(1, b.desde); n <= Math.min(b.hasta, st.doc.lines); n++) {
    const l = st.doc.line(n)
    r.add(l.from, l.from, deco)
  }
  return r.finish()
})

class Marca extends GutterMarker {
  constructor(readonly n: number, readonly activa: boolean, readonly color: string) {
    super()
  }
  eq(o: Marca) {
    return o.n === this.n && o.activa === this.activa && o.color === this.color
  }
  toDOM() {
    const m = document.createElement('span')
    m.className = this.activa ? 'cm-marca activa' : 'cm-marca'
    m.textContent = String(this.n)
    m.style.setProperty('--c', `var(--${this.color})`)
    return m
  }
}

function columnaDePasos(alTocar: { current: (i: number) => void }) {
  return gutter({
    class: 'cm-burbujas',
    // Los números cambian también cuando cambian los pasos, no solo cuando se mueve el código.
    lineMarkerChange: (u) => u.startState.field(pasos) !== u.state.field(pasos),
    markers: (v) => {
      const { burbujas, paso } = v.state.field(pasos)
      const r = new RangeSetBuilder<GutterMarker>()
      let antes = -1
      burbujas.forEach((b, i) => {
        if (b.desde > v.state.doc.lines) return
        const { from } = v.state.doc.line(b.desde)
        if (from <= antes) return
        antes = from
        r.add(from, from, new Marca(i + 1, i === paso, b.color))
      })
      return r.finish()
    },
    initialSpacer: () => new Marca(99, false, 'otros'),
    domEventHandlers: {
      mousedown: (v, linea) => {
        const n = v.state.doc.lineAt(linea.from).number
        const i = v.state.field(pasos).burbujas.findIndex((b) => b.desde === n)
        if (i < 0) return false
        alTocar.current(i)
        return true
      },
    },
  })
}

interface Lugar2 { top: number; alto: number }

function Editor({ id, texto, linea, burbujas, paso, tecnica, alPaso, alIr }: {
  id: string
  texto: string
  linea: number | null
  burbujas: Burbuja[]
  paso: number | null
  tecnica: boolean
  alPaso: (i: number | null) => void
  alIr: (d: Destino) => void
}) {
  const marco = useRef<HTMLDivElement>(null)
  const caja = useRef<HTMLDivElement>(null)
  const vista = useRef<EditorView | null>(null)
  const alTocar = useRef(alPaso)
  useLayoutEffect(() => {
    alTocar.current = alPaso
  })
  const [lugar, setLugar] = useState<Lugar2 | null>(null)
  const actual = paso === null ? undefined : burbujas[paso]

  /** La burbuja va a la altura de la primera línea del paso y se mueve con el código. */
  const medir = useCallback(() => {
    const v = vista.current
    const m = marco.current
    if (!v || !m || !actual) return setLugar(null)
    const { doc } = v.state
    const base = v.documentTop - m.getBoundingClientRect().top
    const arriba = base + v.lineBlockAt(doc.line(Math.min(actual.desde, doc.lines)).from).top
    // Con poco ancho la burbuja tapa el código: se pone debajo del tramo, para que se vea lo que explica.
    const abajo = base + v.lineBlockAt(doc.line(Math.min(actual.hasta, doc.lines)).from).bottom + 6
    const top = m.clientWidth <= 620 ? Math.min(abajo, arriba + 120) : arriba
    setLugar((antes) => (antes && Math.abs(antes.top - top) < 0.5 && antes.alto === m.clientHeight ? antes : { top, alto: m.clientHeight }))
  }, [actual])
  const medirLuego = useRef(medir)
  useLayoutEffect(() => {
    medirLuego.current = medir
  })

  useEffect(() => {
    const v = new EditorView({
      parent: caja.current!,
      state: EditorState.create({
        doc: texto,
        extensions: [
          pasos, resaltado, columnaDePasos(alTocar),
          lineNumbers(), foldGutter(), highlightActiveLine(), highlightActiveLineGutter(), bracketMatching(), highlightSelectionMatches(),
          search({ top: true }), keymap.of(searchKeymap), ES, COLORES, lenguaje(id),
          EditorState.readOnly.of(true),
          EditorView.contentAttributes.of({ 'aria-label': `Código de ${id}`, tabindex: '0' }),
          EditorView.updateListener.of((u) => {
            if (u.geometryChanged || u.heightChanged || u.viewportChanged) requestAnimationFrame(() => medirLuego.current())
          }),
        ],
      }),
    })
    const alMover = () => medirLuego.current()
    v.scrollDOM.addEventListener('scroll', alMover, { passive: true })
    vista.current = v
    return () => {
      v.scrollDOM.removeEventListener('scroll', alMover)
      v.destroy()
      vista.current = null
    }
  }, [id, texto])

  useEffect(() => {
    vista.current?.dispatch({ effects: ponerPasos.of({ burbujas, paso }) })
  }, [burbujas, paso, id, texto])

  // Al cambiar de paso, el código se mueve para que el tramo quede arriba, con la burbuja al lado.
  useEffect(() => {
    const v = vista.current
    const objetivo = actual?.desde ?? linea
    if (!v || !objetivo) return
    const { from } = v.state.doc.line(Math.min(objetivo, v.state.doc.lines))
    v.dispatch({ effects: EditorView.scrollIntoView(from, { y: 'start', yMargin: 56 }) })
    requestAnimationFrame(() => requestAnimationFrame(() => medirLuego.current()))
  }, [actual, linea, id, texto])

  useEffect(() => {
    medir()
  }, [medir])

  const visible = actual && lugar && lugar.top > -40 && lugar.top < lugar.alto - 60
  return (
    <div className="editor-marco" ref={marco}>
      <div className="editor" ref={caja} />
      {actual && visible ? (
        <aside
          className="burbuja"
          data-color={actual.color}
          style={{ top: Math.max(8, lugar.top), maxHeight: lugar.alto - Math.max(8, lugar.top) - 12, ['--c' as string]: `var(--${actual.color})` }}
          aria-label={`Paso ${paso! + 1}: ${actual.titulo}`}
          aria-live="polite"
        >
          <header>
            <b>{paso! + 1}</b>
            <h3>{actual.titulo}</h3>
            <button className="cerrar" onClick={() => alPaso(null)} aria-label="Cerrar la burbuja">×</button>
          </header>
          {actual.texto.map((t) => <p key={t}>{t}</p>)}
          {actual.aprende ? <p className="aprende"><strong>Para aprender: </strong><Codigos texto={actual.aprende} /></p> : null}
          {actual.enlaces.length ? (
            <ul className="enlaces">
              {actual.enlaces.map((e) => (
                <li key={e.texto + JSON.stringify(e.destino)} data-linea={e.linea}>
                  {e.linea === 'externo' ? <span><i className="punto" aria-hidden="true" />{e.texto}</span> : (
                    <button onClick={() => alIr(e.destino)} title={!tecnica && e.destino.tipo === 'archivo' ? e.destino.id : undefined}>
                      <i className="punto" aria-hidden="true" />{e.texto}
                    </button>
                  )}
                </li>
              ))}
            </ul>
          ) : null}
          <footer>
            <span className="tenue">{actual.desde === actual.hasta ? `Línea ${actual.desde}` : `Líneas ${actual.desde} a ${actual.hasta}`}</span>
            <button onClick={() => alPaso(paso! > 0 ? paso! - 1 : paso)} disabled={paso === 0}>Anterior</button>
            <button className="principal" onClick={() => alPaso(paso! + 1 < burbujas.length ? paso! + 1 : paso)} disabled={paso! + 1 >= burbujas.length}>Siguiente</button>
          </footer>
        </aside>
      ) : null}
      {actual && lugar && !visible ? (
        <button className="volver-al-paso" onClick={() => alPaso(paso)}>Volver a la burbuja {paso! + 1}</button>
      ) : null}
    </div>
  )
}

/** Muestra como código lo que viene entre comillas invertidas: `import`. */
function Codigos({ texto }: { texto: string }) {
  return <>{texto.split(/(`[^`]+`)/).map((t, i) => (t.startsWith('`') && t.endsWith('`') && t.length > 2 ? <code key={i}>{t.slice(1, -1)}</code> : t))}</>
}

type Cargado = { clave: string } & ({ texto: string } | { imagen: string } | { error: string })

const peso = (b: number) => (b < 1024 ? `${b} bytes` : b < 1024 * 1024 ? `${Math.round(b / 1024)} KB` : `${(b / 1024 / 1024).toFixed(1)} MB`)

/** Una imagen del proyecto tal como se ve en pantalla. Las muy chicas, como los íconos, se agrandan para verlas. */
function VistaImagen({ id, src, bytes, alVerCodigo }: { id: string; src: string; bytes: number; alVerCodigo?: () => void }) {
  const [medida, setMedida] = useState<[number, number] | null>(null)
  const chica = medida && medida[0] < 96 && medida[1] < 96
  return (
    <figure className="vista-imagen">
      <div className="lienzo">
        <img
          src={src}
          alt={`Imagen ${nombreArchivo(id)}`}
          style={chica ? { width: medida[0] * 4, imageRendering: 'pixelated' } : undefined}
          onLoad={(e) => setMedida([e.currentTarget.naturalWidth, e.currentTarget.naturalHeight])}
        />
      </div>
      <figcaption>
        <span>
          {medida ? `${medida[0]} × ${medida[1]} píxeles, ` : ''}{peso(bytes)}{chica ? '. Se ve 4 veces más grande.' : ''}
        </span>
        {alVerCodigo ? <button onClick={alVerCodigo}>Ver su código</button> : null}
      </figcaption>
    </figure>
  )
}

export default function Codigo({ proyecto, ix, abiertos, lugar, tecnica, explicaciones: ex, alAbrir, alCerrar, alIr, alElegir, alCambiarParte }: {
  proyecto: Proyecto
  ix: Indice
  abiertos: string[]
  lugar: Lugar | null
  tecnica: boolean
  explicaciones: Explicaciones
  alAbrir: (id: string, linea?: number | null) => void
  alCerrar: (id: string) => void
  alIr: (d: Destino) => void
  alElegir: (s: Seleccion) => void
  alCambiarParte: (id: string, parte: Parte | null) => void
}) {
  const analisis: Analisis = proyecto.analisis
  const [busca, setBusca] = useState('')
  const [cargado, setCargado] = useState<Cargado | null>(null)
  const [verBurbujas, setVerBurbujas] = useState(true)
  const [fuentes, setFuentes] = useState<Record<string, Fuente>>({})
  const [pasoDe, setPasoDe] = useState<Record<string, number | null>>({})
  // Un SVG es imagen y también código: se ve como imagen, salvo que se pida su código.
  const [codigoDe, setCodigoDe] = useState<string | null>(null)
  const actual = lugar && ix.archivo.has(lugar.id) ? lugar.id : null
  const verImagen = !!actual && esImagen(actual) && codigoDe !== actual
  const clave = actual ? `${actual} ${verImagen ? 'imagen' : 'texto'}` : null

  useEffect(() => {
    if (!actual || !clave) return
    let vigente = true
    const pedido = verImagen ? leerImagen(actual).then((imagen) => ({ clave, imagen })) : leerArchivo(actual).then((texto) => ({ clave, texto }))
    pedido.then(
      (c) => vigente && setCargado(c),
      (e) => vigente && setCargado({ clave, error: mensajeDe(e) }),
    )
    return () => {
      vigente = false
    }
  }, [actual, clave, verImagen, analisis])

  const { buscarLectura } = ex
  useEffect(() => {
    if (actual) void buscarLectura(actual)
  }, [actual, buscarLectura, analisis])

  const lectura = actual ? ex.lecturaDe(actual) : { estado: 'nada' as const }
  const locales = useMemo(() => (actual ? burbujasLocales(analisis, ix, actual, tecnica) : []), [analisis, ix, actual, tecnica])
  const deClaude = useMemo(() => (lectura.estado === 'lista' ? burbujasDeClaude(lectura.e, locales) : null), [lectura, locales])
  const fuente: Fuente = actual && fuentes[actual] ? fuentes[actual] : deClaude ? 'claude' : 'conexiones'
  const burbujas = fuente === 'claude' && deClaude ? deClaude : locales

  // Si se llegó a una línea concreta, se abre la burbuja que la contiene; si no, la primera.
  const pedida = lugar?.linea ?? null
  const elegido = actual ? pasoDe[`${actual} ${fuente}`] : undefined
  const paso = !verBurbujas || !burbujas.length ? null
    : elegido !== undefined ? (elegido !== null && elegido >= burbujas.length ? burbujas.length - 1 : elegido)
    : pedida ? Math.max(0, burbujas.findLastIndex((b) => b.desde <= pedida))
    : 0
  const ponerPaso = (i: number | null) => actual && setPasoDe((p) => ({ ...p, [`${actual} ${fuente}`]: i }))
  // Si se pide ir a otra línea del mismo archivo, manda la línea pedida.
  useEffect(() => {
    if (actual && pedida) setPasoDe((p) => {
      const sin = { ...p }
      delete sin[`${actual} conexiones`]
      delete sin[`${actual} claude`]
      return sin
    })
  }, [actual, pedida, lugar])

  const arboles = useMemo(
    () => (['front', 'back', 'datos', ...APARTE] as Parte[]).map((p) => [p, armarArbol((ix.porParte.get(p) ?? []).map((f) => f.id))] as const).filter(([, a]) => a.length),
    [ix],
  )
  const texto = busca.trim().toLowerCase()
  const hallados = useMemo(() => (texto ? analisis.archivos.filter((f) => f.id.toLowerCase().includes(texto)).slice(0, 200) : []), [texto, analisis])
  const sugeridos = useMemo(() => archivosParaEmpezar(analisis, ix), [analisis, ix])
  const archivo = actual ? ix.archivo.get(actual) : undefined

  return (
    <div className="codigo">
      <div className="arbol">
        <input type="search" value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Buscar archivo" aria-label="Buscar archivo" />
        {texto ? (
          <ul>
            {hallados.map((f) => <li key={f.id} data-linea={f.parte}><button aria-pressed={actual === f.id} onClick={() => alAbrir(f.id)} title={f.id}>{nombreArchivo(f.id)}<small>{f.modulo}</small></button></li>)}
            {hallados.length === 0 ? <li className="tenue">Ningún archivo coincide.</li> : null}
          </ul>
        ) : (
          arboles.map(([parte, ramas]) => (
            <details key={parte} data-linea={parte} open={parte === 'front' || parte === 'back'}>
              <summary><i className="punto" aria-hidden="true" />{PARTES[parte].nombre}</summary>
              <Ramas ramas={ramas} actual={actual} alAbrir={alAbrir} conApi={ix} />
            </details>
          ))
        )}
      </div>
      <div className="hojas">
        {abiertos.length ? (
          <ul className="hojas-titulos" aria-label="Archivos abiertos">
            {abiertos.map((id) => (
              <li key={id} data-linea={ix.archivo.get(id)?.parte} aria-current={actual === id}>
                <button onClick={() => alAbrir(id)} title={id}>{nombreArchivo(id)}</button>
                <button onClick={() => alCerrar(id)} aria-label={`Cerrar ${nombreArchivo(id)}`}>×</button>
              </li>
            ))}
          </ul>
        ) : null}
        {!actual ? (
          <div className="vacio">
            <h2>Elige un archivo para leer</h2>
            <p>Sobre el código aparecen burbujas que explican, paso a paso, qué hace cada parte y con qué se conecta. Aquí solo se lee: nada de lo que hagas cambia el código.</p>
            {sugeridos.length ? (
              <>
                <h3>Para empezar</h3>
                <ul className="sugeridos">
                  {sugeridos.map((id) => (
                    <li key={id} data-linea={ix.archivo.get(id)?.parte}>
                      <button className="enlace" onClick={() => alAbrir(id)} title={id}><i className="punto" aria-hidden="true" />{tecnica ? id : nombreSimple(id)}</button>
                    </li>
                  ))}
                </ul>
              </>
            ) : null}
          </div>
        ) : cargado?.clave !== clave ? <p className="tenue cargando" role="status">Abriendo…</p>
          : 'error' in cargado ? <div className="vacio"><p>{cargado.error}</p></div>
          : 'imagen' in cargado ? (
            <VistaImagen
              key={clave}
              id={actual}
              src={cargado.imagen}
              bytes={archivo?.bytes ?? 0}
              alVerCodigo={archivo && archivo.lineas > 0 ? () => setCodigoDe(actual) : undefined}
            />
          ) : (
            <>
            {esImagen(actual) ? (
              <div className="hoja-barra"><button onClick={() => setCodigoDe(null)}>Ver como imagen</button></div>
            ) : null}
            <Editor
              id={actual}
              texto={cargado.texto}
              linea={lugar!.linea}
              burbujas={verBurbujas ? burbujas : []}
              paso={paso}
              tecnica={tecnica}
              alPaso={ponerPaso}
              alIr={alIr}
            />
            </>
          )}
      </div>
      <PanelLectura
        proyecto={proyecto}
        ix={ix}
        archivo={archivo}
        tecnica={tecnica}
        explicaciones={ex}
        lectura={lectura}
        burbujas={burbujas}
        paso={paso}
        fuente={fuente}
        hayDeClaude={deClaude !== null}
        verBurbujas={verBurbujas}
        alFuente={(f) => actual && setFuentes((x) => ({ ...x, [actual]: f }))}
        alPaso={(i) => {
          setVerBurbujas(true)
          ponerPaso(i)
        }}
        alVerBurbujas={setVerBurbujas}
        alLeer={(dar) => {
          if (!actual) return
          setFuentes((x) => ({ ...x, [actual]: 'claude' }))
          void ex.leer(actual, dar)
        }}
        alElegir={alElegir}
        alAbrir={(id) => alAbrir(id)}
        alCambiarParte={alCambiarParte}
      />
    </div>
  )
}

function Ramas({ ramas, actual, alAbrir, conApi }: { ramas: Rama[]; actual: string | null; alAbrir: (id: string) => void; conApi: Indice }) {
  return (
    <ul>
      {ramas.map((r) =>
        r.hijos ? <Carpeta key={r.camino} rama={r} actual={actual} alAbrir={alAbrir} conApi={conApi} /> : (
          <li key={r.camino}>
            <button aria-pressed={actual === r.camino} onClick={() => alAbrir(r.camino)}>
              {r.nombre}
              {conApi.archivo.get(r.camino)?.declara_apis ? <small className="marca-api">API</small> : null}
            </button>
          </li>
        ),
      )}
    </ul>
  )
}

/** Dibuja lo de adentro solo cuando se abre: hay proyectos con miles de archivos. */
function Carpeta({ rama, actual, alAbrir, conApi }: { rama: Rama; actual: string | null; alAbrir: (id: string) => void; conApi: Indice }) {
  const contiene = actual?.startsWith(`${rama.camino}/`) ?? false
  const [abierta, setAbierta] = useState<boolean | null>(null)
  const ver = abierta ?? contiene
  return (
    <li>
      <button className="carpeta" aria-expanded={ver} onClick={() => setAbierta(!ver)}>{rama.nombre}</button>
      {ver ? <Ramas ramas={rama.hijos!} actual={actual} alAbrir={alAbrir} conApi={conApi} /> : null}
    </li>
  )
}
