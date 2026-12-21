import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import Codigo from './Codigo'
import tienda from './ejemplo/tienda.json'
import { type Analisis, indexar, type Proyecto } from './modelo'
import * as puente from './puente'
import type { Explicaciones } from './useExplicaciones'

vi.mock('./puente', async (real) => ({
  ...(await real<typeof import('./puente')>()),
  leerArchivo: vi.fn(),
  leerImagen: vi.fn(),
}))

const a = tienda as unknown as Analisis
const ix = indexar(a)
const proyecto: Proyecto = { analisis: a, repo: 'yo/tienda', hay_claude: true, permiso_claude: true }
const explicaciones = { permiso: true, lecturaDe: () => ({ estado: 'nada' }), buscarLectura: vi.fn() } as unknown as Explicaciones

function abrir(id: string) {
  render(
    <Codigo
      proyecto={proyecto} ix={ix} abiertos={[id]} lugar={{ id, linea: null }} tecnica={false} explicaciones={explicaciones}
      alAbrir={vi.fn()} alCerrar={vi.fn()} alIr={vi.fn()} alElegir={vi.fn()} alCambiarParte={vi.fn()}
    />,
  )
}
beforeEach(() => {
  vi.mocked(puente.leerImagen).mockResolvedValue('data:image/png;base64,iVBORw0KGgo=')
  vi.mocked(puente.leerArchivo).mockResolvedValue('<svg xmlns="http://www.w3.org/2000/svg"></svg>')
})
afterEach(() => {
  cleanup()
  vi.clearAllMocks()
})

it('una captura se ve como imagen, sin leerla como texto ni enviarla a Claude', async () => {
  abrir('web/public/portada.png')
  const img = await screen.findByRole('img', { name: 'Imagen portada.png' })
  expect(img.getAttribute('src')).toMatch(/^data:image\/png;base64,/)
  expect(screen.getByText(/2 KB/)).toBeTruthy()
  expect(screen.getByText(/no se envía a Claude/)).toBeTruthy()
  expect(screen.queryByRole('button', { name: /Claude/ })).toBeNull()
  expect(screen.queryByRole('button', { name: 'Ver su código' })).toBeNull()
  expect(puente.leerArchivo).not.toHaveBeenCalled()
})

it('un SVG se ve como imagen y también se puede leer su código', async () => {
  abrir('web/public/logo.svg')
  await screen.findByRole('img', { name: 'Imagen logo.svg' })
  const u = userEvent.setup()
  await u.click(screen.getByRole('button', { name: 'Ver su código' }))
  expect(puente.leerArchivo).toHaveBeenCalledWith('web/public/logo.svg')
  await u.click(await screen.findByRole('button', { name: 'Ver como imagen' }))
  expect(await screen.findByRole('img', { name: 'Imagen logo.svg' })).toBeTruthy()
})
