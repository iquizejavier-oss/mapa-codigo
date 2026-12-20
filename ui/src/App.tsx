import { useState } from 'react'
import { Inicio } from './Inicio'
import type { Proyecto } from './modelo'
import { PantallaProyecto } from './PantallaProyecto'
import { abrirRepo, mensajeDe } from './puente'

export function App() {
  const [proyecto, setProyecto] = useState<Proyecto | null>(null)
  const [actualizando, setActualizando] = useState(false)
  const [error, setError] = useState<string | null>(null)

  if (!proyecto) return <Inicio alAbrir={setProyecto} />

  const actualizar = async () => {
    if (!proyecto.repo) return
    setActualizando(true)
    setError(null)
    try {
      setProyecto(await abrirRepo(proyecto.repo, true))
    } catch (e) {
      setError(mensajeDe(e))
    } finally {
      setActualizando(false)
    }
  }

  return (
    <PantallaProyecto
      proyecto={proyecto}
      actualizando={actualizando}
      error={error}
      alActualizar={actualizar}
      alCambiar={(analisis) => setProyecto((p) => p && { ...p, analisis })}
      alSalir={() => {
        setError(null)
        setProyecto(null)
      }}
    />
  )
}
