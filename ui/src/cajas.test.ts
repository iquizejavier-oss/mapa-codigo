import { describe, expect, it } from 'vitest'
import { armarArbol } from './arbol'
import { abrirHasta, armarMapa, familia } from './cajas'
import tienda from './ejemplo/tienda.json'
import { type Analisis, indexar, nombreSimple, rutaSimple } from './modelo'

const a = tienda as unknown as Analisis
const ix = indexar(a)
const mapa = (...abiertas: string[]) => armarMapa(a, ix, new Set(abiertas), false)

describe('mapa', () => {
  it('empieza con pocas cajas unidas de la pantalla a los datos', () => {
    const { cajas, trazos } = mapa()
    expect(cajas.map((c) => c.id).sort()).toEqual(['P:apis', 'P:back', 'P:datos', 'P:externo', 'P:front'])
    const ids = trazos.map((t) => t.id)
    expect(ids).toEqual(expect.arrayContaining(['P:front>P:apis', 'P:apis>P:back', 'P:back>P:datos']))
  })
  it('ninguna línea apunta a una caja que no se ve, se abra lo que se abra', () => {
    const todas = new Set<string>()
    for (let i = 0; i < 3; i++) for (const c of armarMapa(a, ix, todas, true).cajas) todas.add(c.id)
    for (const abiertas of [new Set<string>(), new Set(['P:front']), new Set(['P:apis', 'P:back']), todas]) {
      const { cajas, trazos } = armarMapa(a, ix, abiertas, true)
      const ids = new Set(cajas.map((c) => c.id))
      expect(ids.size).toBe(cajas.length)
      for (const t of trazos) expect([ids.has(t.desde), ids.has(t.hacia)], t.id).toEqual([true, true])
    }
  })
  it('las cajas no se enciman', () => {
    const { cajas } = mapa('P:front', 'P:apis', 'P:back', 'P:datos', 'P:externo', 'G:panel/pedidos')
    for (const x of cajas) for (const y of cajas) if (x.id < y.id && Math.abs(x.x - y.x) < 100) expect(Math.abs(x.y - y.y), `${x.id} ${y.id}`).toBeGreaterThanOrEqual(40)
  })
  it('abrir hasta un archivo, una ruta o una tabla la deja a la vista', () => {
    const archivo = a.archivos.find((f) => f.parte === 'back' && f.lineas > 0)!
    expect(mapa(...abrirHasta({ tipo: 'archivo', id: archivo.id }, ix)).cajas.some((c) => c.id === `A:${archivo.id}`)).toBe(true)
    for (const r of a.rutas) expect(mapa(...abrirHasta({ tipo: 'ruta', id: r.id }, ix)).cajas.some((c) => c.id === `R:${r.id}`)).toBe(true)
    for (const t of a.tablas) expect(mapa(...abrirHasta({ tipo: 'tabla', id: t.nombre }, ix)).cajas.some((c) => c.id === `T:${t.nombre}`)).toBe(true)
  })
  it('la familia incluye lo de adentro y nada más', () => {
    const { cajas } = mapa('P:apis', 'G:panel/pedidos')
    const f = familia(cajas, 'G:panel/pedidos')
    expect(f.size).toBe(1 + a.rutas.filter((r) => r.camino.startsWith('/api/panel/pedidos')).length)
    expect(familia(cajas, 'no existe').size).toBe(0)
  })
})

describe('nombres', () => {
  it('se entienden sin saber programar', () => {
    expect(nombreSimple('web/src/paginas/MarcasCategorias.tsx')).toBe('Marcas Categorías')
    expect(nombreSimple('app/(sitio)/blog/page.tsx')).toBe('Blog')
    expect(nombreSimple('.env.example')).toBe('.env')
    expect(rutaSimple({ metodo: 'GET', camino: '/api/panel/pedidos/:id' })).toBe('Ver panel › pedidos (uno)')
    expect(rutaSimple({ metodo: 'GET', camino: '/' })).toBe('Ver la página de inicio')
  })
})

describe('árbol', () => {
  it('junta carpetas con una sola adentro y pone carpetas primero', () => {
    const r = armarArbol(['web/src/b.ts', 'web/src/a/x.ts', 'z.md'])
    expect(r.map((x) => x.nombre)).toEqual(['web/src', 'z.md'])
    expect(r[0].hijos!.map((x) => x.camino)).toEqual(['web/src/a', 'web/src/b.ts'])
  })
})
