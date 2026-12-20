import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { App } from './App'
import tienda from './ejemplo/tienda.json'
import type { Analisis, Proyecto } from './modelo'
import * as puente from './puente'

vi.mock('./puente', async (real) => ({
  ...(await real<typeof puente>()),
  listarRepos: vi.fn(), abrirRepo: vi.fn(), abrirCarpeta: vi.fn(), leerArchivo: vi.fn(), corregir: vi.fn(),
  permitirClaude: vi.fn(), explicacionGuardada: vi.fn(), explicarConClaude: vi.fn(),
  lecturaGuardada: vi.fn(), leerConClaude: vi.fn(), cuentaClaude: vi.fn(),
}))
// jsdom no mide pantallas: el mapa y el editor se revisan en el navegador.
vi.mock('./Mapa', () => ({ default: () => <p>mapa</p> }))
vi.mock('./Codigo', () => ({ default: ({ lugar }: { lugar: { id: string; linea: number } | null }) => <p>{`código ${lugar?.id}:${lugar?.linea}`}</p> }))

const proyecto: Proyecto = { analisis: tienda as unknown as Analisis, repo: 'yo/tienda', hay_claude: true, permiso_claude: false }
const repo = { nombre: 'yo/tienda', descripcion: 'La tienda', lenguaje: 'TypeScript', privado: true, actualizado: '', descargado: true }
const explicacion = { que_hace: 'Guarda <b>pedidos</b>', pasos: ['Uno'], ejemplo: 'Como un mesero', palabras: [] }

beforeEach(() => {
  vi.mocked(puente.listarRepos).mockResolvedValue({ repos: [repo, { ...repo, nombre: 'yo/otro', descripcion: '' }], aviso: null })
  vi.mocked(puente.abrirRepo).mockResolvedValue(proyecto)
  vi.mocked(puente.explicacionGuardada).mockResolvedValue(null)
  vi.mocked(puente.explicarConClaude).mockResolvedValue(explicacion)
  vi.mocked(puente.permitirClaude).mockResolvedValue()
  vi.mocked(puente.lecturaGuardada).mockResolvedValue(null)
  vi.mocked(puente.cuentaClaude).mockResolvedValue({ correo: 'ana@correo.com', plan: 'pro', entro: true })
  vi.mocked(puente.leerConClaude).mockResolvedValue({ resumen: 'Dibuja la lista de pedidos', pasos: [], palabras: [{ termino: 'Componente', significado: 'Un pedazo de pantalla' }] })
})
afterEach(() => {
  cleanup()
  vi.clearAllMocks()
})

/** Abre el proyecto. Empieza en Código; casi todas las pruebas miran el panel del Mapa. */
async function abrir(p: Proyecto = proyecto, { enCodigo = false } = {}) {
  vi.mocked(puente.abrirRepo).mockResolvedValue(p)
  const u = userEvent.setup()
  render(<App />)
  await u.click(await screen.findByRole('button', { name: /^tienda/ }))
  await screen.findByRole('tab', { name: 'Código' })
  if (!enCodigo) {
    await u.click(screen.getByRole('tab', { name: 'Mapa' }))
    await screen.findByRole('heading', { name: 'tienda' })
  }
  return u
}

it('busca, y abre un enlace pegado que no está en la lista', async () => {
  const u = userEvent.setup()
  render(<App />)
  await screen.findByText('La tienda')
  await u.type(screen.getByRole('searchbox'), 'otro')
  expect(screen.queryByText('La tienda')).toBeNull()
  await u.clear(screen.getByRole('searchbox'))
  await u.type(screen.getByRole('searchbox'), 'https://github.com/alguien/cosa{Enter}')
  expect(puente.abrirRepo).toHaveBeenCalledWith('https://github.com/alguien/cosa')
})

it('si un proyecto no abre, dice por qué y deja seguir', async () => {
  vi.mocked(puente.abrirRepo).mockRejectedValueOnce('No hay internet.')
  const u = userEvent.setup()
  render(<App />)
  await u.click(await screen.findByRole('button', { name: /^tienda/ }))
  expect((await screen.findByRole('alert')).textContent).toBe('No hay internet.')
  expect(screen.getByRole<HTMLButtonElement>('button', { name: /^tienda/ }).disabled).toBe(false)
})

it('no envía nada a Claude hasta que la persona acepta', async () => {
  const u = await abrir()
  await u.click(screen.getByRole('button', { name: /^Explicar .* con Claude$/ }))
  expect(screen.getByText('¿Enviar partes de este proyecto a Claude?')).toBeTruthy()
  await u.click(screen.getByRole('button', { name: 'Cancelar' }))
  expect(puente.permitirClaude).not.toHaveBeenCalled()
  expect(puente.explicarConClaude).not.toHaveBeenCalled()

  await u.click(screen.getByRole('button', { name: /^Explicar .* con Claude$/ }))
  await u.click(screen.getByRole('button', { name: 'Enviar y explicar' }))
  // Se muestra como texto, nunca como HTML.
  expect(await screen.findByText('Guarda <b>pedidos</b>')).toBeTruthy()
  expect(puente.explicarConClaude).toHaveBeenCalledWith({ tipo: 'repo' })

  // Ya aceptó: en lo siguiente no pregunta otra vez.
  await u.click(screen.getByRole('button', { name: /^Back/ }))
  await u.click(screen.getByRole('button', { name: /^Explicar .* con Claude$/ }))
  expect(puente.explicarConClaude).toHaveBeenLastCalledWith({ tipo: 'parte', id: 'back' })
  expect(puente.permitirClaude).toHaveBeenCalledTimes(1)
})

it('si Claude falla, muestra el motivo y permite intentar otra vez', async () => {
  vi.mocked(puente.explicarConClaude).mockRejectedValueOnce('Claude tardó demasiado.')
  const u = await abrir({ ...proyecto, permiso_claude: true })
  await u.click(screen.getByRole('button', { name: /^Explicar .* con Claude$/ }))
  expect(await screen.findByText('Claude tardó demasiado.')).toBeTruthy()
  await u.click(screen.getByRole('button', { name: 'Intentar otra vez' }))
  expect(await screen.findByText('Como un mesero')).toBeTruthy()
})

it('usa la explicación guardada sin volver a pedirla', async () => {
  vi.mocked(puente.explicacionGuardada).mockResolvedValue(explicacion)
  await abrir()
  expect(await screen.findByText('Como un mesero')).toBeTruthy()
  expect(puente.explicarConClaude).not.toHaveBeenCalled()
})

it('sin Claude Code en la PC, lo demás funciona', async () => {
  await abrir({ ...proyecto, hay_claude: false })
  expect(screen.queryByRole('button', { name: /Explicar/ })).toBeNull()
  expect(screen.getByText(/hace falta Claude Code/)).toBeTruthy()
})

it('de una dirección se llega a su línea de código', async () => {
  const u = await abrir()
  await u.click(screen.getByRole('tab', { name: 'APIs' }))
  await u.click(screen.getByRole('button', { name: 'Enviar panel › pedidos › aprobar' }))
  expect(screen.getByRole('heading', { name: 'Lo atiende' })).toBeTruthy()
  await u.click(screen.getByRole('switch'))
  const ruta = proyecto.analisis.rutas.find((r) => r.camino.endsWith('/aprobar'))!
  await u.click(within(screen.getByRole('tabpanel')).getByRole('button', { name: `${ruta.archivo}:${ruta.linea}` }))
  expect(await screen.findByText(`código ${ruta.archivo}:${ruta.linea}`)).toBeTruthy()
})

it('al corregir la parte de un archivo, cambia la cuenta', async () => {
  const u = await abrir()
  const f = proyecto.analisis.archivos.find((x) => x.parte === 'config')!
  vi.mocked(puente.corregir).mockResolvedValue({
    ...proyecto.analisis,
    archivos: proyecto.analisis.archivos.map((x) => (x.id === f.id ? { ...x, parte: 'documentos', corregido: true, motivo: 'Lo corregiste tú' } : x)),
  })
  await u.click(screen.getByRole('switch'))
  await u.click(screen.getByRole('button', { name: /^Configuración/ }))
  await u.click(screen.getByRole('button', { name: f.id, hidden: true }))
  await u.selectOptions(screen.getByRole('combobox'), 'documentos')
  expect(puente.corregir).toHaveBeenCalledWith(f.id, 'documentos')
  expect(await screen.findByRole('button', { name: /^Documentos.*1$/ })).toBeTruthy()
})

it('empieza en el código, con la pantalla principal abierta para leerla', async () => {
  await abrir(proyecto, { enCodigo: true })
  expect(screen.getByText('código web/src/paginas/Pedidos.tsx:null')).toBeTruthy()
  expect(screen.getByRole('tab', { name: 'Código', selected: true })).toBeTruthy()
})

it('un archivo se lee paso a paso con la cuenta de Claude de quien usa la PC', async () => {
  const u = await abrir()
  await u.click(screen.getByRole('button', { name: /^Front/ }))
  await u.click(within(screen.getByRole('complementary')).getByRole('button', { name: /Pedidos/ }))
  await u.click(await screen.findByRole('button', { name: 'Explicar este archivo con Claude' }))
  // Antes de enviar dice con qué cuenta se usa: la de esta PC, no una del programa.
  expect(await screen.findByText(/ana@correo\.com, plan pro/)).toBeTruthy()
  expect(puente.leerConClaude).not.toHaveBeenCalled()
  await u.click(screen.getByRole('button', { name: 'Enviar y explicar' }))
  // Se pasa al código, donde se leen los pasos.
  expect(await screen.findByText('código web/src/paginas/Pedidos.tsx:null')).toBeTruthy()
  expect(puente.leerConClaude).toHaveBeenCalledWith('web/src/paginas/Pedidos.tsx')
})
