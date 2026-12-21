/** Respuestas de mentira para ver el panel en el navegador. No entra en el programa final. */

import type { Analisis, Archivo, Lectura, Objetivo, Parte, Proyecto } from '../modelo'
import tienda from './tienda.json'
import ventas from './ventas.json'

const textos = import.meta.glob('../../../casos/{tienda,ventas}/**/*', { query: '?raw', import: 'default' }) as Record<string, () => Promise<string>>
const EJEMPLOS: Record<string, [string, Analisis]> = {
  'ejemplo/tienda': ['tienda', tienda as unknown as Analisis],
  'equipo/ventas': ['ventas', ventas as unknown as Analisis],
}
let repo = 'ejemplo/tienda'
let analisis = EJEMPLOS[repo][1]
const guardadas = new Map<string, unknown>()
const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms))

const proyecto = (): Proyecto => ({ analisis, repo, hay_claude: true, permiso_claude: false })
const leer = (id: string) => textos[`../../../casos/${EJEMPLOS[repo][0]}/${id}`]
const imagenes = import.meta.glob('../../../casos/{tienda,ventas}/**/*.{png,jpg,jpeg,gif,webp,svg,ico}', { query: '?url', import: 'default' }) as Record<string, () => Promise<string>>

/** Una lectura de mentira: corta el archivo en tramos separados por líneas vacías. */
async function lecturaDeEjemplo(id: string): Promise<Lectura> {
  const lineas = (await leer(id)()).split('\n')
  const pasos: Lectura['pasos'] = []
  let desde = 0
  lineas.forEach((l, i) => {
    const fin = i === lineas.length - 1 || (l.trim() === '' && i > desde)
    if (!fin) return
    if (lineas.slice(desde, i + 1).some((x) => x.trim())) {
      pasos.push({
        desde: desde + 1, hasta: i + 1, titulo: `Tramo ${pasos.length + 1} del ejemplo`,
        explica: 'Texto de ejemplo: aquí Claude contaría qué hace este tramo y con qué otras partes trabaja.',
        como_se_escribe: 'Aquí explicaría una pieza del lenguaje, por ejemplo `function` o `import`.',
      })
    }
    desde = i + 1
  })
  return { resumen: 'Resumen de ejemplo del archivo.', pasos: pasos.slice(0, 12), palabras: [{ termino: 'Función', significado: 'Una receta con nombre.' }] }
}
const lecturas = new Map<string, Lectura>()

export async function responder(comando: string, datos: Record<string, unknown>): Promise<unknown> {
  await esperar(120)
  switch (comando) {
    case 'listar_repos':
      return {
        aviso: null,
        repos: [
          { nombre: 'ejemplo/tienda', descripcion: 'Tienda en línea con panel de pedidos', lenguaje: 'TypeScript', privado: true, actualizado: '2026-12-18T04:08:19Z', descargado: true },
          { nombre: 'equipo/ventas', descripcion: '', lenguaje: 'Python', privado: false, actualizado: '2026-11-02T10:00:00Z', descargado: false },
        ],
      }
    case 'abrir_repo':
      repo = EJEMPLOS[datos.nombre as string] ? (datos.nombre as string) : 'ejemplo/tienda'
      analisis = EJEMPLOS[repo][1]
      return proyecto()
    case 'abrir_carpeta':
      return proyecto()
    case 'cuenta_claude':
      return { correo: 'persona@ejemplo.com', plan: 'pro', entro: true }
    case 'lectura_guardada':
      return lecturas.get(`${repo} ${datos.id}`) ?? null
    case 'leer_con_claude': {
      await esperar(1500)
      const l = await lecturaDeEjemplo(datos.id as string)
      lecturas.set(`${repo} ${datos.id}`, l)
      return l
    }
    case 'leer_archivo': {
      const lee = leer(datos.id as string)
      if (!lee) throw 'Este archivo no es texto: es una imagen, una letra u otro formato.'
      return lee()
    }
    case 'leer_imagen': {
      const imagen = imagenes[`../../../casos/${EJEMPLOS[repo][0]}/${datos.id}`]
      if (!imagen) throw 'Este archivo no es una imagen que se pueda mostrar.'
      return imagen()
    }
    case 'corregir': {
      const cambia = (f: Archivo): Archivo =>
        f.id === datos.id
          ? { ...f, parte: (datos.parte as Parte | null) ?? 'otros', corregido: datos.parte !== null, motivo: datos.parte ? 'Lo corregiste tú' : 'Automático' }
          : f
      analisis = { ...analisis, archivos: analisis.archivos.map(cambia) }
      return analisis
    }
    case 'explicacion_guardada':
      return guardadas.get(JSON.stringify(datos.objetivo)) ?? null
    case 'explicar_con_claude': {
      await esperar(1200)
      const o = datos.objetivo as Objetivo
      const e = {
        que_hace: 'Recibe el pedido que hizo un cliente, revisa que todo esté en orden y lo anota para que la tienda lo prepare.',
        pasos: ['El cliente toca «Hacer pedido».', 'La tienda revisa que haya stock.', 'El pedido queda anotado con un código secreto.'],
        ejemplo: 'Es como el mesero que anota tu orden y la lleva a la cocina.',
        palabras: [{ termino: 'Stock', significado: 'Cuántas unidades quedan para vender.' }],
      }
      guardadas.set(JSON.stringify(o), e)
      return e
    }
    default:
      return null
  }
}
