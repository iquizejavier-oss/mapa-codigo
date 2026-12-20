import { useState } from 'react'
import type { Estado } from './useExplicaciones'
import { useCuentaClaude } from './useExplicaciones'

/** Dice con qué cuenta se va a usar Claude: siempre la de la persona que tiene abierto el programa. */
export function CuentaDeClaude() {
  const c = useCuentaClaude(true)
  if (c === undefined) return <p className="tenue">Revisando la cuenta de Claude de esta computadora…</p>
  if (!c || !c.entro) {
    return <p className="aviso">Claude Code está instalado, pero nadie entró a su cuenta. Abre una terminal, escribe «claude» y entra con tu cuenta.</p>
  }
  return (
    <p className="tenue">
      Se usa la cuenta de Claude de esta computadora{c.correo ? `: ${c.correo}` : ''}{c.plan ? `, plan ${c.plan}` : ''}. Cada persona usa la suya; el programa no trae ninguna.
    </p>
  )
}

/** El botón para pedir algo a Claude, con el permiso de la primera vez y los estados de espera y error. */
export function PedirAClaude({ hayClaude, permiso, estado, etiqueta, envia, pensando, alPedir }: {
  hayClaude: boolean
  permiso: boolean
  estado: Estado<unknown>
  etiqueta: string
  /** Qué recibe Claude, dicho antes de pulsar. */
  envia: string
  pensando: string
  alPedir: (darPermiso: boolean) => void
}) {
  const [pregunta, setPregunta] = useState(false)
  if (!hayClaude) {
    return <p className="nota">Para pedir explicaciones hace falta Claude Code en esta computadora, con la cuenta de quien lo usa. Lo demás funciona sin él.</p>
  }
  if (estado.estado === 'pensando') return <p className="pensando" role="status">{pensando}</p>
  if (pregunta) {
    return (
      <section className="permiso">
        <h3>¿Enviar partes de este proyecto a Claude?</h3>
        <p>{envia}</p>
        <p>Los archivos de claves nunca se envían, y las claves que aparezcan dentro del código se tapan.</p>
        <CuentaDeClaude />
        <p>Vale para todo este proyecto: no se volverá a preguntar.</p>
        <div className="botones">
          <button className="principal" onClick={() => { setPregunta(false); alPedir(true) }}>Enviar y explicar</button>
          <button onClick={() => setPregunta(false)}>Cancelar</button>
        </div>
      </section>
    )
  }
  return (
    <div className="pedir">
      {estado.estado === 'error' ? <p className="aviso" role="alert">{estado.mensaje}</p> : <p className="envia">{envia}</p>}
      <button className="principal" onClick={() => (permiso ? alPedir(false) : setPregunta(true))}>
        {estado.estado === 'error' ? 'Intentar otra vez' : etiqueta}
      </button>
    </div>
  )
}
