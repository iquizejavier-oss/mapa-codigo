import { type FormEvent, useEffect, useState } from 'react'
import { plural, type Proyecto, type Repo } from './modelo'
import { abrirCarpeta, abrirRepo, listarRepos, mensajeDe } from './puente'

const fecha = new Intl.DateTimeFormat('es-BO', { day: 'numeric', month: 'short', year: 'numeric' })

export function Inicio({ alAbrir }: { alAbrir: (p: Proyecto) => void }) {
  const [repos, setRepos] = useState<Repo[] | null>(null)
  const [busca, setBusca] = useState('')
  const [abriendo, setAbriendo] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let vigente = true
    listarRepos()
      .then((l) => {
        if (!vigente) return
        setRepos(l.repos)
        setError(l.aviso)
      })
      .catch((e) => {
        if (!vigente) return
        setRepos([])
        setError(mensajeDe(e))
      })
    return () => {
      vigente = false
    }
  }, [])

  const abrir = async (nombre: string, accion: () => Promise<Proyecto | null>) => {
    if (abriendo) return
    setAbriendo(nombre)
    setError(null)
    try {
      const p = await accion()
      if (p) return alAbrir(p)
    } catch (e) {
      setError(mensajeDe(e))
    }
    setAbriendo(null)
  }

  // Los proyectos con muchas fotos tardan: pasado un rato, se dice para que no parezca trabado.
  const [tarda, setTarda] = useState(false)
  useEffect(() => {
    if (!abriendo) return
    const id = setTimeout(() => setTarda(true), 10_000)
    return () => {
      clearTimeout(id)
      setTarda(false)
    }
  }, [abriendo])
  const bajando = tarda ? 'Sigue descargando. Con muchas fotos puede tardar unos minutos…' : 'Descargando y analizando…'

  const texto = busca.trim().toLowerCase()
  const visibles = (repos ?? []).filter((r) => `${r.nombre} ${r.descripcion}`.toLowerCase().includes(texto))
  // Si pegaron un enlace o un repo que no está en la lista, se puede abrir igual.
  const esEnlace = /^(https?:\/\/github\.com\/|git@github\.com:)?[\w-]+\/[\w.-]+/.test(busca.trim()) && visibles.length === 0

  const enviar = (e: FormEvent) => {
    e.preventDefault()
    if (esEnlace) void abrir(busca.trim(), () => abrirRepo(busca.trim()))
    else if (visibles.length === 1) void abrir(visibles[0].nombre, () => abrirRepo(visibles[0].nombre))
  }

  return (
    <main className="inicio">
      <header className="inicio-titulo">
        <svg viewBox="0 0 300 44" aria-hidden="true">
          <path d="M22 22H92" stroke="var(--front)" />
          <path d="M92 22H162" stroke="var(--apis)" />
          <path d="M162 22H232" stroke="var(--back)" />
          <path d="M232 22H278" stroke="var(--datos)" />
          {[22, 92, 162, 232, 278].map((x) => <circle key={x} cx={x} cy="22" r="11" />)}
        </svg>
        <h1>¿Qué proyecto quieres entender?</h1>
        <p>Elige uno de GitHub o una carpeta de tu PC. Verás sus partes, cómo se conectan y qué hace cada una.</p>
      </header>

      <form className="inicio-busca" onSubmit={enviar}>
        <input
          type="search"
          value={busca}
          onChange={(e) => setBusca(e.target.value)}
          placeholder="Busca por nombre o pega un enlace de GitHub"
          aria-label="Buscar proyecto"
          autoFocus
        />
        <button type="button" onClick={() => abrir('carpeta', abrirCarpeta)} disabled={abriendo !== null}>Abrir carpeta</button>
      </form>

      {error ? <p className="aviso" role="alert">{error}</p> : null}

      {repos === null ? (
        <p className="tenue" role="status">Buscando tus proyectos en GitHub…</p>
      ) : (
        <>
          {esEnlace ? (
            <button className="repo" onClick={() => abrir(busca.trim(), () => abrirRepo(busca.trim()))} disabled={abriendo !== null}>
              <strong>Abrir {busca.trim()}</strong>
              <span>{abriendo ? bajando : 'No está en tu lista, pero se puede intentar'}</span>
            </button>
          ) : null}
          <ul className="repos" aria-label={plural(visibles.length, 'proyecto', 'proyectos')}>
            {visibles.map((r) => {
              const [dueno, nombre] = r.nombre.split('/')
              const este = abriendo === r.nombre
              return (
                <li key={r.nombre}>
                  <button className="repo" onClick={() => abrir(r.nombre, () => abrirRepo(r.nombre))} disabled={abriendo !== null} aria-busy={este}>
                    <strong>{nombre}</strong>
                    <span>{este ? (r.descargado ? 'Analizando…' : bajando) : r.descripcion || dueno}</span>
                    <small>
                      {[r.lenguaje, r.actualizado ? `cambió el ${fecha.format(new Date(r.actualizado))}` : '', r.descargado ? 'ya está en tu PC' : ''].filter(Boolean).join(', ')}
                    </small>
                  </button>
                </li>
              )
            })}
          </ul>
          {visibles.length === 0 && !esEnlace ? (
            <p className="tenue">{texto ? `Ningún proyecto coincide con «${busca.trim()}». Prueba con otra palabra o pega su enlace.` : 'No hay proyectos en tu cuenta. Puedes abrir una carpeta de tu PC.'}</p>
          ) : null}
        </>
      )}
    </main>
  )
}
