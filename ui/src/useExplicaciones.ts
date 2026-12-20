import { useCallback, useEffect, useState } from 'react'
import type { Analisis, CuentaClaude, Explicacion, Lectura, Objetivo } from './modelo'
import { cuentaClaude, explicacionGuardada, explicarConClaude, lecturaGuardada, leerConClaude, mensajeDe, permitirClaude } from './puente'

export type Estado<T> = { estado: 'nada' } | { estado: 'pensando' } | { estado: 'lista'; e: T } | { estado: 'error'; mensaje: string }
export type EstadoExplicacion = Estado<Explicacion>
export type EstadoLectura = Estado<Lectura>

const NADA = { estado: 'nada' } as const

/** Se pregunta una vez por sesión: la cuenta no cambia mientras el programa está abierto. */
let cuenta: Promise<CuentaClaude | null> | null = null
export function useCuentaClaude(activa: boolean) {
  const [valor, setValor] = useState<CuentaClaude | null | undefined>(undefined)
  useEffect(() => {
    if (!activa) return
    let vigente = true
    cuenta ??= cuentaClaude().catch(() => null)
    void cuenta.then((c) => vigente && setValor(c))
    return () => {
      vigente = false
    }
  }, [activa])
  return valor
}

/**
 * Guarda el estado de cada explicación, para poder mirar otra cosa mientras Claude responde.
 * Cada versión descargada vive en su propia carpeta: por eso la clave lleva `raiz`,
 * y una respuesta que llega tarde nunca aparece en la versión nueva.
 */
export function useExplicaciones({ raiz }: Analisis, permisoInicial: boolean) {
  const [todas, setTodas] = useState<Record<string, Estado<unknown>>>({})
  const [permiso, setPermiso] = useState(permisoInicial)

  const cambiar = useCallback((clave: string, nuevo: (antes: Estado<unknown>) => Estado<unknown>) => {
    const k = `${raiz} ${clave}`
    setTodas((t) => ({ ...t, [k]: nuevo(t[k] ?? NADA) }))
  }, [raiz])

  const buscar = useCallback(async (clave: string, guardada: () => Promise<unknown>) => {
    const e = await guardada().catch(() => null)
    // Si ya no está guardada es porque el código cambió: la que se veía quedó vieja.
    cambiar(clave, (antes) => (antes.estado === 'pensando' ? antes : e ? { estado: 'lista', e } : antes.estado === 'lista' ? NADA : antes))
  }, [cambiar])

  const pedir = useCallback(async (clave: string, darPermiso: boolean, pedido: () => Promise<unknown>) => {
    cambiar(clave, () => ({ estado: 'pensando' }))
    try {
      if (darPermiso) {
        await permitirClaude()
        setPermiso(true)
      }
      const e = await pedido()
      cambiar(clave, () => ({ estado: 'lista', e }))
    } catch (e) {
      cambiar(clave, () => ({ estado: 'error', mensaje: mensajeDe(e) }))
    }
  }, [cambiar])

  const deObjetivo = (o: Objetivo) => `explicacion ${JSON.stringify(o)}`
  const deLectura = (id: string) => `lectura ${id}`
  return {
    permiso,
    de: (o: Objetivo) => (todas[`${raiz} ${deObjetivo(o)}`] ?? NADA) as EstadoExplicacion,
    buscarGuardada: useCallback((o: Objetivo) => buscar(deObjetivo(o), () => explicacionGuardada(o)), [buscar]),
    explicar: useCallback((o: Objetivo, darPermiso: boolean) => pedir(deObjetivo(o), darPermiso, () => explicarConClaude(o)), [pedir]),
    lecturaDe: (id: string) => (todas[`${raiz} ${deLectura(id)}`] ?? NADA) as EstadoLectura,
    buscarLectura: useCallback((id: string) => buscar(deLectura(id), () => lecturaGuardada(id)), [buscar]),
    leer: useCallback((id: string, darPermiso: boolean) => pedir(deLectura(id), darPermiso, () => leerConClaude(id)), [pedir]),
  }
}

export type Explicaciones = ReturnType<typeof useExplicaciones>
