import type { Burbuja } from './burbujas'
import { resumenDeArchivo } from './burbujas'
import { PedirAClaude } from './Claude'
import { Conexiones } from './Detalle'
import { APARTE, type Archivo, esImagen, type Indice, nombreArchivo, nombreSimple, type Parte, PARTES, plural, type Proyecto, type Seleccion } from './modelo'
import type { EstadoLectura, Explicaciones } from './useExplicaciones'

export type Fuente = 'conexiones' | 'claude'

const lineas = (b: Burbuja) => (b.desde === b.hasta ? `Línea ${b.desde}` : `Líneas ${b.desde} a ${b.hasta}`)

/** La columna derecha de la pestaña Código: todo lo que explica el archivo abierto, paso por paso. */
export function PanelLectura(p: {
  proyecto: Proyecto
  ix: Indice
  archivo: Archivo | undefined
  tecnica: boolean
  explicaciones: Explicaciones
  lectura: EstadoLectura
  burbujas: Burbuja[]
  paso: number | null
  fuente: Fuente
  hayDeClaude: boolean
  verBurbujas: boolean
  alFuente: (f: Fuente) => void
  alPaso: (i: number) => void
  alVerBurbujas: (v: boolean) => void
  alLeer: (darPermiso: boolean) => void
  alElegir: (s: Seleccion) => void
  alAbrir: (id: string) => void
  alCambiarParte: (id: string, parte: Parte | null) => void
}) {
  const { archivo: f, ix, tecnica, proyecto } = p
  if (!f) return <SinArchivo {...p} />

  const sePuedeLeer = !f.sensible && f.lineas > 0
  const lista = p.lectura.estado === 'lista' ? p.lectura.e : null
  const salen = ix.salen.get(f.id)?.length ?? 0
  const llegan = ix.llegan.get(f.id)?.length ?? 0
  return (
    <aside className="detalle lectura" aria-label="Explicación del archivo">
      <header>
        <p className="parte" data-linea={f.parte}><i className="punto" aria-hidden="true" />{PARTES[f.parte].nombre}</p>
        <h2>{tecnica ? nombreArchivo(f.id) : nombreSimple(f.id)}</h2>
        <p className="tenue camino">{f.id}</p>
      </header>
      {f.nota_autor ? <blockquote><p>{f.nota_autor}</p><footer>Nota de quien lo programó</footer></blockquote> : null}

      {!sePuedeLeer ? (
        <p className="nota">
          {f.sensible ? 'Puede tener claves: no se muestra ni se envía a Claude.'
            : esImagen(f.id) ? 'Es una imagen: se ve en el centro tal como aparece en la pantalla. Se abre solo en esta computadora y no se envía a Claude.'
            : 'No es texto: es una letra, un documento u otro formato que aquí no se puede mostrar.'}
        </p>
      ) : (
        <>
          <section className="que-hace">
            <h3>Qué hace</h3>
            {lista ? (
              <>
                <p>{lista.resumen}</p>
                <p className="tenue">Lo escribió Claude leyendo el código. Puede equivocarse.</p>
              </>
            ) : (
              <>
                <p>{resumenDeArchivo(proyecto.analisis, ix, f.id)}</p>
                <PedirAClaude
                  hayClaude={proyecto.hay_claude}
                  permiso={p.explicaciones.permiso}
                  estado={p.lectura}
                  etiqueta="Explicar este archivo con Claude"
                  envia={`Claude lee el código de este archivo (${plural(f.lineas, 'línea', 'líneas')}) y los nombres de los archivos con los que se conecta. No recibe nada más. Te devuelve qué hace y una explicación tramo por tramo.`}
                  pensando="Claude está leyendo el archivo. En unos segundos aparecen los pasos."
                  alPedir={p.alLeer}
                />
              </>
            )}
          </section>

          <section className="paso-a-paso">
            <div className="titulo-pasos">
              <h3>Paso a paso</h3>
              <label className="vista">
                <input type="checkbox" role="switch" checked={p.verBurbujas} onChange={(e) => p.alVerBurbujas(e.target.checked)} />
                Burbujas en el código
              </label>
            </div>
            {p.hayDeClaude ? (
              <div className="fuente" role="radiogroup" aria-label="Qué pasos ver">
                <button role="radio" aria-checked={p.fuente === 'claude'} onClick={() => p.alFuente('claude')}>Explicación de Claude</button>
                <button role="radio" aria-checked={p.fuente === 'conexiones'} onClick={() => p.alFuente('conexiones')}>Conexiones</button>
              </div>
            ) : (
              <p className="tenue">Sin Claude se ve con qué se conecta cada parte. Con Claude se explica todo el archivo.</p>
            )}
            {p.burbujas.length ? (
              <ol className="pasos">
                {p.burbujas.map((b, i) => (
                  <li key={`${b.desde}-${i}`} style={{ ['--c' as string]: `var(--${b.color})` }}>
                    <button aria-current={i === p.paso ? 'step' : undefined} onClick={() => p.alPaso(i)}>
                      <b>{i + 1}</b>
                      <span><strong>{b.titulo}</strong><small>{lineas(b)}</small></span>
                    </button>
                  </li>
                ))}
              </ol>
            ) : (
              <p className="tenue">Este archivo no se conecta con otros ni tiene piezas que se puedan señalar. Claude puede explicarlo igual.</p>
            )}
          </section>

          {lista?.palabras.length ? (
            <section>
              <h3>Palabras nuevas</h3>
              <dl className="palabras">{lista.palabras.map((x) => <div key={x.termino}><dt>{x.termino}</dt><dd>{x.significado}</dd></div>)}</dl>
            </section>
          ) : null}
        </>
      )}

      {salen || llegan ? (
        <details>
          <summary>Con qué se conecta</summary>
          <Conexiones titulo="Se apoya en" lista={ix.salen.get(f.id)} lado="hacia" ix={ix} tecnica={tecnica} alElegir={p.alElegir} />
          <Conexiones titulo="Lo usan" lista={ix.llegan.get(f.id)} lado="desde" ix={ix} tecnica={tecnica} alElegir={p.alElegir} />
        </details>
      ) : null}
      <details>
        <summary>¿Está en la parte equivocada?</summary>
        <p className="tenue">{f.motivo}.</p>
        <label className="campo">
          Parte
          <select value={f.parte} onChange={(e) => p.alCambiarParte(f.id, e.target.value as Parte)}>
            {(['front', 'back', 'datos', ...APARTE] as Parte[]).map((x) => <option key={x} value={x}>{PARTES[x].nombre}</option>)}
          </select>
        </label>
        {f.corregido ? <button className="enlace" onClick={() => p.alCambiarParte(f.id, null)}>Volver a la automática</button> : null}
      </details>
    </aside>
  )
}

function SinArchivo({ proyecto: { analisis: a }, ix, tecnica, alAbrir }: Parameters<typeof PanelLectura>[0]) {
  const pantallas = (ix.porParte.get('front') ?? []).filter((f) => f.es_pantalla).slice(0, 6)
  return (
    <aside className="detalle lectura" aria-label="Explicación del archivo">
      <h2>{a.nombre}</h2>
      <p>Elige un archivo a la izquierda. Aquí aparece qué hace, paso a paso, y sobre el código se marca cada tramo.</p>
      {pantallas.length ? (
        <>
          <h3>Pantallas para empezar</h3>
          <ul className="sugeridos">
            {pantallas.map((f) => (
              <li key={f.id} data-linea={f.parte}>
                <button className="enlace" onClick={() => alAbrir(f.id)} title={f.id}><i className="punto" aria-hidden="true" />{tecnica ? f.id : nombreSimple(f.id)}</button>
              </li>
            ))}
          </ul>
        </>
      ) : null}
    </aside>
  )
}
