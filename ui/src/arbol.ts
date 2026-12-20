export interface Rama {
  nombre: string
  camino: string
  /** Solo las carpetas tienen hijos. */
  hijos?: Rama[]
}

interface Carpeta { carpetas: Map<string, Carpeta>; archivos: string[] }

/** Arma las carpetas. Una carpeta con una sola carpeta adentro se junta: «web/src». */
export function armarArbol(ids: string[]): Rama[] {
  const nueva = (): Carpeta => ({ carpetas: new Map(), archivos: [] })
  const raiz = nueva()
  for (const id of ids) {
    const tramos = id.split('/')
    const archivo = tramos.pop()!
    let c = raiz
    for (const t of tramos) {
      let sig = c.carpetas.get(t)
      if (!sig) c.carpetas.set(t, (sig = nueva()))
      c = sig
    }
    c.archivos.push(archivo)
  }
  const orden = (a: string, b: string) => a.localeCompare(b, 'es', { numeric: true })
  const ramas = (c: Carpeta, prefijo: string): Rama[] => [
    ...[...c.carpetas].sort((a, b) => orden(a[0], b[0])).map(([nombre, hija]): Rama => {
      let dentro = hija
      let titulo = nombre
      while (dentro.archivos.length === 0 && dentro.carpetas.size === 1) {
        const [[n, h]] = dentro.carpetas
        titulo += `/${n}`
        dentro = h
      }
      const camino = prefijo + titulo
      return { nombre: titulo, camino, hijos: ramas(dentro, `${camino}/`) }
    }),
    ...c.archivos.sort(orden).map((nombre): Rama => ({ nombre, camino: prefijo + nombre })),
  ]
  return ramas(raiz, '')
}
