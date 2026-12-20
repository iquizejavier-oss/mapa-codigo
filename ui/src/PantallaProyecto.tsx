import { lazy, Suspense, useMemo, useState } from 'react'
import { Apis } from './Apis'
import { archivosParaEmpezar, type Destino } from './burbujas'
import { Detalle } from './Detalle'
import { type Analisis, indexar, type Parte, type Proyecto, type Seleccion } from './modelo'
import { Partes } from './Partes'
import { corregir, mensajeDe } from './puente'
import { useExplicaciones } from './useExplicaciones'

// El editor y el mapa pesan: se cargan al abrir su pestaña.
const Codigo = lazy(() => import('./Codigo'))
const Mapa = lazy(() => import('./Mapa'))

type Pestana = 'mapa' | 'codigo' | 'apis'
const PESTANAS: [Pestana, string][] = [['codigo', 'Código'], ['mapa', 'Mapa'], ['apis', 'APIs']]

export interface Lugar { id: string; linea: number | null }

export function PantallaProyecto(p: {
  proyecto: Proyecto
  actualizando: boolean
  error: string | null
  alActualizar: () => void
  alCambiar: (a: Analisis) => void
  alSalir: () => void
}) {
  const { analisis } = p.proyecto
  const ix = useMemo(() => indexar(analisis), [analisis])
  // Se empieza por el código, ya abierto en un buen archivo para aprender: el mapa queda a un toque.
  const [primero] = useState(() => archivosParaEmpezar(analisis, ix, 1)[0] as string | undefined)
  const [pestana, setPestana] = useState<Pestana>(primero ? 'codigo' : 'mapa')
  const [elegido, setElegido] = useState<Seleccion>({ tipo: 'repo' })
  const [tecnica, setTecnica] = useState(false)
  const [abiertos, setAbiertos] = useState<string[]>(primero ? [primero] : [])
  const [lugar, setLugar] = useState<Lugar | null>(primero ? { id: primero, linea: null } : null)
  const [error, setError] = useState<string | null>(null)
  const explicaciones = useExplicaciones(analisis, p.proyecto.permiso_claude)

  // Tras actualizar, lo elegido puede haber desaparecido.
  const existe =
    elegido.tipo === 'archivo' ? ix.archivo.has(elegido.id)
    : elegido.tipo === 'ruta' ? ix.ruta.has(elegido.id)
    : elegido.tipo === 'tabla' ? ix.tabla.has(elegido.id)
    : true
  const seleccion: Seleccion = existe ? elegido : { tipo: 'repo' }

  const verCodigo = (id: string, linea: number | null = null) => {
    if (!ix.archivo.has(id)) return
    setAbiertos((v) => (v.includes(id) ? v : [...v, id]))
    setLugar({ id, linea })
    setPestana('codigo')
  }
  const elegir = (s: Seleccion) => {
    setElegido(s)
    if (pestana === 'codigo' && s.tipo === 'archivo') verCodigo(s.id)
    if (s.tipo === 'ruta' && pestana === 'codigo') setPestana('apis')
  }
  const ir = (d: Destino) => {
    if (d.tipo === 'archivo') {
      setElegido({ tipo: 'archivo', id: d.id })
      verCodigo(d.id, d.linea ?? null)
    } else if (d.tipo === 'ruta') {
      setElegido({ tipo: 'ruta', id: d.id })
      setPestana('apis')
    } else {
      // Una tabla se muestra donde se crea, en su línea.
      setElegido({ tipo: 'tabla', id: d.id })
      const t = ix.tabla.get(d.id)
      if (t) verCodigo(t.archivo, t.linea)
    }
  }
  const cambiarParte = async (id: string, parte: Parte | null) => {
    setError(null)
    try {
      p.alCambiar(await corregir(id, parte))
    } catch (e) {
      setError(mensajeDe(e))
    }
  }
  const aviso = error ?? p.error

  return (
    // En Código manda el código: sin la columna de partes, y con la explicación del archivo a la derecha.
    <div className={pestana === 'codigo' ? 'proyecto con-codigo' : 'proyecto'}>
      <header className="barra">
        <button className="volver" onClick={p.alSalir}>Proyectos</button>
        <button className="nombre" onClick={() => setElegido({ tipo: 'repo' })} aria-pressed={seleccion.tipo === 'repo'} title={p.proyecto.repo ?? analisis.raiz}>
          {analisis.nombre}
        </button>
        {p.proyecto.repo ? (
          <button onClick={p.alActualizar} disabled={p.actualizando}>{p.actualizando ? 'Buscando cambios…' : 'Actualizar'}</button>
        ) : null}
        <div className="pestanas" role="tablist" aria-label="Formas de ver el proyecto">
          {PESTANAS.map(([id, nombre]) => (
            <button key={id} role="tab" aria-selected={pestana === id} onClick={() => setPestana(id)}>{nombre}</button>
          ))}
        </div>
        <label className="vista">
          <input type="checkbox" role="switch" checked={tecnica} onChange={(e) => setTecnica(e.target.checked)} />
          Vista técnica
        </label>
      </header>
      {aviso ? <p className="aviso" role="alert">{aviso}</p> : null}
      {pestana === 'codigo' ? null : <Partes analisis={analisis} ix={ix} seleccion={seleccion} alElegir={elegir} />}
      <section className="centro" role="tabpanel" aria-label={PESTANAS.find((x) => x[0] === pestana)![1]}>
        <Suspense fallback={<p className="tenue cargando" role="status">Dibujando…</p>}>
          {pestana === 'mapa' ? <Mapa analisis={analisis} ix={ix} seleccion={seleccion} tecnica={tecnica} alElegir={elegir} /> : null}
          {pestana === 'codigo' ? (
            <Codigo
              proyecto={p.proyecto}
              ix={ix}
              abiertos={abiertos.filter((id) => ix.archivo.has(id))}
              lugar={lugar}
              tecnica={tecnica}
              explicaciones={explicaciones}
              alIr={ir}
              alElegir={(s) => (s.tipo === 'tabla' ? ir(s) : elegir(s))}
              alCambiarParte={cambiarParte}
              alAbrir={(id, linea) => {
                setElegido({ tipo: 'archivo', id })
                verCodigo(id, linea ?? null)
              }}
              alCerrar={(id) => {
                const quedan = abiertos.filter((x) => x !== id)
                setAbiertos(quedan)
                if (lugar?.id === id) setLugar(quedan.length ? { id: quedan.at(-1)!, linea: null } : null)
              }}
            />
          ) : null}
          {pestana === 'apis' ? <Apis analisis={analisis} ix={ix} seleccion={seleccion} tecnica={tecnica} alElegir={elegir} alVerCodigo={verCodigo} /> : null}
        </Suspense>
      </section>
      {pestana === 'codigo' ? null : <Detalle
        proyecto={p.proyecto}
        ix={ix}
        seleccion={seleccion}
        tecnica={tecnica}
        explicaciones={explicaciones}
        alElegir={elegir}
        alVerCodigo={verCodigo}
        alCambiarParte={cambiarParte}
      />}
    </div>
  )
}
