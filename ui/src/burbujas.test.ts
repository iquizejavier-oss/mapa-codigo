import { describe, expect, it } from 'vitest'
import { archivosParaEmpezar, burbujasDeClaude, burbujasLocales, idiomaDe } from './burbujas'
import { armarMapa, frase } from './cajas'
import tienda from './ejemplo/tienda.json'
import ventas from './ejemplo/ventas.json'
import { type Analisis, indexar } from './modelo'

const a = tienda as unknown as Analisis
const ix = indexar(a)

describe('burbujas sobre el código', () => {
  it('una pantalla explica qué trae y a qué direcciones pide, en orden de arriba abajo', () => {
    const b = burbujasLocales(a, ix, 'web/src/paginas/Pedidos.tsx', false)
    expect(b.map((x) => x.desde)).toEqual([...b.map((x) => x.desde)].sort((x, y) => x - y))
    expect(new Set(b.map((x) => x.desde)).size).toBe(b.length)
    const trae = b.find((x) => x.desde === 2)!
    expect(trae.titulo).toMatch(/^Trae piezas de/)
    expect(trae.aprende).toContain('`import`')
    const pide = b.find((x) => x.desde === 7)!
    expect(pide.color).toBe('apis')
    // Desde la burbuja se va a la dirección y al archivo que la atiende.
    expect(pide.enlaces.map((e) => e.destino)).toEqual(expect.arrayContaining([
      { tipo: 'ruta', id: 'GET /api/panel/pedidos' },
      { tipo: 'archivo', id: 'api/src/modulos/pedidos.ts', linea: 17 },
    ]))
    // En la línea 10 hay tres pedidos, dos sin confirmar: se avisa sin inventar.
    const diez = b.find((x) => x.desde === 10)!
    expect(diez.titulo).toMatch(/y 2 más$/)
    expect(diez.texto.join(' ')).toContain('probables')
  })

  it('el archivo del servidor dice qué direcciones atiende y quién las usa', () => {
    const b = burbujasLocales(a, ix, 'api/src/modulos/pedidos.ts', false)
    // En la línea 1 manda lo que hace esa línea; quién usa el archivo queda como texto extra.
    expect(b[0].titulo).toMatch(/^Trae piezas de/)
    expect(b[0].texto.join(' ')).toMatch(/usan? este/)
    const atiende = b.find((x) => x.desde === 17)!
    expect(atiende.titulo).toMatch(/^Atiende:/)
    expect(atiende.enlaces.some((e) => e.destino.tipo === 'archivo' && e.destino.id === 'web/src/paginas/Pedidos.tsx')).toBe(true)
    expect(b.some((x) => x.titulo === 'Función guardarPedido' && x.hasta === 9)).toBe(true)
  })

  it('explica las tablas con palabras de SQL', () => {
    const b = burbujasLocales(a, ix, 'api/migraciones/001_inicial.sql', false)
    expect(b.map((x) => x.titulo)).toEqual(expect.arrayContaining(['Tabla pedidos', 'Tabla clientes', 'Tabla usuarios']))
    expect(b.find((x) => x.titulo === 'Tabla pedidos')!.aprende).toContain('`create table')
  })

  it('en las plantillas HTML habla de formularios y de plantillas', () => {
    const v = ventas as unknown as Analisis
    const iv = indexar(v)
    const html = v.archivos.find((f) => f.id.endsWith('.html') && (iv.salen.get(f.id)?.length ?? 0) > 0)!
    expect(idiomaDe(html.id)).toBe('html')
    const b = burbujasLocales(v, iv, html.id, false)
    expect(b.length).toBeGreaterThan(0)
    expect(b.every((x) => x.desde >= 1 && x.hasta >= x.desde)).toBe(true)
  })

  it('los pasos de Claude llevan los enlaces de lo que cae dentro de cada tramo', () => {
    const locales = burbujasLocales(a, ix, 'web/src/paginas/Pedidos.tsx', false)
    const pasos = burbujasDeClaude({
      resumen: '',
      palabras: [],
      pasos: [
        { desde: 1, hasta: 4, titulo: 'Trae', explica: 'x', como_se_escribe: 'y' },
        { desde: 5, hasta: 14, titulo: 'Dibuja', explica: 'x', como_se_escribe: 'y' },
      ],
    }, locales)
    expect(pasos.every((p) => p.deClaude && p.color === 'claude')).toBe(true)
    expect(pasos[0].enlaces.map((e) => e.texto)).toEqual(expect.arrayContaining(['Api']))
    expect(pasos[1].enlaces.some((e) => e.destino.tipo === 'ruta')).toBe(true)
    expect(new Set(pasos[1].enlaces.map((e) => e.texto)).size).toBe(pasos[1].enlaces.length)
  })

  it('sugiere empezar por la pantalla y nunca por un archivo de claves', () => {
    const s = archivosParaEmpezar(a, ix)
    expect(s[0]).toBe('web/src/paginas/Pedidos.tsx')
    expect(s.every((id) => !ix.archivo.get(id)!.sensible)).toBe(true)
  })
})

describe('mapa conceptual', () => {
  it('las líneas entre partes se leen como frases', () => {
    const { trazos } = armarMapa(a, ix, new Set(), false)
    const de = (id: string) => frase(trazos.find((t) => t.id === id)!)
    expect(de('P:front>P:apis')).toBe('pide datos a')
    expect(de('P:apis>P:back')).toBe('las atiende')
    expect(de('P:back>P:datos')).toBe('guarda y lee en')
    expect(de('P:front>P:externo')).toBe('se conecta a')
  })
})
