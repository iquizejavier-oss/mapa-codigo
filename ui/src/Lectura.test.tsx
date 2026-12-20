import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, it, vi } from 'vitest'
import { burbujasLocales, resumenDeArchivo } from './burbujas'
import tienda from './ejemplo/tienda.json'
import { PanelLectura } from './Lectura'
import { type Analisis, indexar, type Proyecto } from './modelo'
import type { EstadoLectura, Explicaciones } from './useExplicaciones'

const a = tienda as unknown as Analisis
const ix = indexar(a)
const proyecto: Proyecto = { analisis: a, repo: 'yo/tienda', hay_claude: true, permiso_claude: true }
const id = 'web/src/paginas/Pedidos.tsx'

function mostrar(lectura: EstadoLectura, paso: number | null = 0) {
  const alPaso = vi.fn()
  const alLeer = vi.fn()
  render(
    <PanelLectura
      proyecto={proyecto} ix={ix} archivo={ix.archivo.get(id)} tecnica={false}
      explicaciones={{ permiso: true } as Explicaciones}
      lectura={lectura} burbujas={burbujasLocales(a, ix, id, false)} paso={paso}
      fuente="conexiones" hayDeClaude={lectura.estado === 'lista'} verBurbujas
      alFuente={vi.fn()} alPaso={alPaso} alVerBurbujas={vi.fn()} alLeer={alLeer}
      alElegir={vi.fn()} alAbrir={vi.fn()} alCambiarParte={vi.fn()}
    />,
  )
  return { alPaso, alLeer }
}
afterEach(cleanup)

it('sin Claude dice qué hace el archivo con lo que se sabe, y qué recibiría Claude', async () => {
  const { alPaso, alLeer } = mostrar({ estado: 'nada' })
  expect(screen.getByText(resumenDeArchivo(a, ix, id))).toBeTruthy()
  expect(resumenDeArchivo(a, ix, id)).toMatch(/^Es una pantalla: algo que la persona ve y usa. .*pide 7 direcciones al servidor/)
  expect(screen.getByText(/Claude lee el código de este archivo \(14 líneas\).*No recibe nada más/)).toBeTruthy()

  // Los pasos están en orden y se puede ir a cualquiera.
  const pasos = screen.getAllByRole('listitem').map((li) => li.textContent)
  expect(pasos[0]).toMatch(/^1Trae piezas de/)
  const u = userEvent.setup()
  await u.click(screen.getByRole('button', { name: /^3/ }))
  expect(alPaso).toHaveBeenCalledWith(2)
  await u.click(screen.getByRole('button', { name: 'Explicar este archivo con Claude' }))
  expect(alLeer).toHaveBeenCalledWith(false)
})

it('con la explicación de Claude muestra su resumen y las palabras nuevas', () => {
  mostrar({ estado: 'lista', e: { resumen: 'Muestra los pedidos del día', pasos: [], palabras: [{ termino: 'Componente', significado: 'Un pedazo de pantalla' }] } })
  expect(screen.getByText('Muestra los pedidos del día')).toBeTruthy()
  expect(screen.getByText('Un pedazo de pantalla')).toBeTruthy()
  expect(screen.queryByRole('button', { name: /con Claude$/ })).toBeNull()
  expect(screen.getByRole('radio', { name: 'Explicación de Claude' })).toBeTruthy()
})
