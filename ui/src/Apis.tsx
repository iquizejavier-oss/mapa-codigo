import { type ReactNode, useMemo, useState } from 'react'
import { agruparRutas } from './grupos'
import { type Analisis, grupoSimple, type Indice, nombreSimple, plural, type Ruta, rutaSimple, type Seleccion } from './modelo'

interface Props {
  analisis: Analisis
  ix: Indice
  seleccion: Seleccion
  tecnica: boolean
  alElegir: (s: Seleccion) => void
  alVerCodigo: (id: string, linea?: number | null) => void
}

export function Apis(p: Props) {
  const { analisis, ix, seleccion, tecnica, alElegir } = p
  const [busca, setBusca] = useState('')
  const grupos = useMemo(() => {
    const t = busca.trim().toLowerCase()
    return agruparRutas(t ? analisis.rutas.filter((r) => `${r.id} ${rutaSimple(r)}`.toLowerCase().includes(t)) : analisis.rutas)
  }, [analisis, busca])
  const elegida = seleccion.tipo === 'ruta' ? ix.ruta.get(seleccion.id) : undefined

  if (analisis.rutas.length === 0) {
    return (
      <div className="vacio">
        <h2>Este proyecto no tiene APIs</h2>
        <p>Sus pantallas no piden información a un servidor propio, o usan una herramienta que este programa todavía no reconoce. Reconoce Fastify, Express, Next.js, FastAPI y Flask.</p>
      </div>
    )
  }
  return (
    <div className="apis">
      <div className="apis-lista">
        <input type="search" value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Buscar dirección" aria-label="Buscar dirección" />
        {grupos.map(([grupo, rutas]) => (
          <section key={grupo}>
            <h3>{tecnica ? grupo : grupoSimple(grupo)}</h3>
            <ul>
              {rutas.map((r) => (
                <li key={r.id}>
                  <button aria-pressed={elegida?.id === r.id} onClick={() => alElegir({ tipo: 'ruta', id: r.id })}>
                    {tecnica ? <><code>{r.metodo}</code> <code>{r.camino}</code></> : rutaSimple(r)}
                  </button>
                </li>
              ))}
            </ul>
          </section>
        ))}
        {grupos.length === 0 ? <p className="tenue">Ninguna dirección coincide con «{busca.trim()}».</p> : null}
      </div>
      <div className="apis-recorrido">
        {elegida ? <Recorrido ruta={elegida} {...p} /> : (
          <div className="vacio">
            <h2>Elige una dirección para ver su recorrido</h2>
            <p>Verás qué pantalla hace el pedido, quién lo atiende y qué información toca.</p>
          </div>
        )}
      </div>
    </div>
  )
}

function Parada({ linea, titulo, children }: { linea: string; titulo: string; children: ReactNode }) {
  return (
    <li data-linea={linea}>
      <i className="parada" aria-hidden="true" />
      <h3>{titulo}</h3>
      {children}
    </li>
  )
}

function Recorrido({ ruta, ix, tecnica, alElegir, alVerCodigo }: Props & { ruta: Ruta }) {
  const llaman = (ix.llegan.get(ruta.id) ?? []).filter((c) => c.tipo === 'llama')
  const archivo = (id: string, linea: number | null, extra?: string) => (
    <button className="enlace" onClick={() => (tecnica ? alVerCodigo(id, linea) : alElegir({ tipo: 'archivo', id }))} title={id}>
      {tecnica ? `${id}${linea ? `:${linea}` : ''}` : nombreSimple(id)}
      {extra ? <small>{extra}</small> : null}
    </button>
  )
  // En la vista simple basta con saber por qué archivos pasa, sin repetirlos.
  const pasos = tecnica ? ruta.pasos : ruta.pasos.filter((s, i, v) => s.archivo !== ruta.archivo && v.findIndex((x) => x.archivo === s.archivo) === i)

  return (
    <article className="recorrido">
      <h2>{rutaSimple(ruta)}</h2>
      <p><code>{ruta.id}</code></p>
      {ruta.confirmada ? null : <p className="nota">La dirección puede tener algo más adelante: no se encontró dónde se publica.</p>}
      <ol>
        <Parada linea="front" titulo="Lo pide">
          {llaman.length === 0 ? <p className="tenue">Ningún archivo del proyecto la usa a la vista. Puede abrirse a mano o usarse desde otro programa.</p> : (
            <ul>
              {llaman.map((c) => <li key={c.desde}>{archivo(c.desde, c.linea, c.confirmada ? undefined : 'probable')}</li>)}
            </ul>
          )}
        </Parada>
        <Parada linea="apis" titulo="Llega a la ventanilla">
          <p>{ruta.metodo === 'GET' ? 'Solo consulta: no cambia nada.' : 'Trae información para guardar o cambiar algo.'}</p>
        </Parada>
        <Parada linea="back" titulo="Lo atiende">
          <ul>
            <li>{archivo(ruta.archivo, ruta.linea)}</li>
            {pasos.map((s) => <li key={`${s.archivo}:${s.linea}`}>{archivo(s.archivo, s.linea, tecnica ? s.simbolo : undefined)}</li>)}
          </ul>
        </Parada>
        {ruta.tablas.length ? (
          <Parada linea="datos" titulo="Usa la información de">
            <ul>
              {ruta.tablas.map((t) => <li key={t}><button className="enlace" onClick={() => alElegir({ tipo: 'tabla', id: t })}>{t}</button></li>)}
            </ul>
          </Parada>
        ) : null}
        <Parada linea="front" titulo="Responde con">
          {ruta.plantillas.length ? <ul>{ruta.plantillas.map((x) => <li key={x}>{archivo(x, null)}</li>)}</ul> : <p>{ruta.es_pagina ? 'Una página lista para ver.' : 'Datos que la pantalla acomoda y muestra.'}</p>}
        </Parada>
      </ol>
      {ruta.tablas.length ? null : <p className="tenue">No se vio que toque ninguna tabla.</p>}
      <p className="tenue">{plural(ruta.fin + 1 - ruta.linea, 'línea de código', 'líneas de código')} en su archivo principal.</p>
    </article>
  )
}
