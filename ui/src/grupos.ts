import { grupoDeRuta, type Linea, type Ruta } from './modelo'

const COLUMNAS: (Linea | 'externo')[] = ['front', 'apis', 'back', 'datos']

export const columnaDe = (l: Linea | 'externo') => (l === 'externo' ? 3 : Math.max(0, COLUMNAS.indexOf(l)))

/** Las direcciones juntas por tema: «panel/pedidos», «tienda/marcas»… */
export function agruparRutas(rutas: Ruta[]): [string, Ruta[]][] {
  return [...Map.groupBy(rutas, (r) => grupoDeRuta(r.camino))].sort((a, b) => a[0].localeCompare(b[0], 'es'))
}
