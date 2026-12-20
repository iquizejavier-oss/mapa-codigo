import { memo } from 'react'
import { type Analisis, APARTE, type Indice, type Linea, PARTES, RECORRIDO, type Seleccion } from './modelo'

/** La columna izquierda: el camino de un pedido, de la pantalla a los datos, y aparte lo que no participa. */
export const Partes = memo(function Partes({ analisis, ix, seleccion, alElegir }: {
  analisis: Analisis
  ix: Indice
  seleccion: Seleccion
  alElegir: (s: Seleccion) => void
}) {
  const cuenta = (l: Linea) =>
    l === 'apis' ? analisis.rutas.length : (l === 'datos' && analisis.tablas.length) || (ix.porParte.get(l)?.length ?? 0)
  const fila = (l: Linea) => {
    const n = cuenta(l)
    const activa = l === 'apis' ? seleccion.tipo === 'apis' : seleccion.tipo === 'parte' && seleccion.id === l
    return (
      <li key={l} data-linea={l}>
        <button disabled={n === 0} aria-pressed={activa} onClick={() => alElegir(l === 'apis' ? { tipo: 'apis' } : { tipo: 'parte', id: l })}>
          <i className="parada" aria-hidden="true" />
          <span>
            <strong>{PARTES[l].nombre}</strong>
            <small>{PARTES[l].simple}</small>
          </span>
          <b>{n.toLocaleString('es-BO')}</b>
        </button>
      </li>
    )
  }
  return (
    <nav className="partes" aria-label="Partes del proyecto">
      <ol className="recorrido-partes">{RECORRIDO.map(fila)}</ol>
      <ul className="aparte">{APARTE.filter((l) => cuenta(l) > 0).map(fila)}</ul>
    </nav>
  )
})
