/** Única puerta hacia Rust. En el navegador (solo al desarrollar) responde con un proyecto de ejemplo. */

import { invoke, isTauri } from '@tauri-apps/api/core'
import type { Analisis, CuentaClaude, Explicacion, Lectura, Objetivo, Parte, Proyecto, Repo } from './modelo'

async function pedir<T>(comando: string, datos?: Record<string, unknown>): Promise<T> {
  if (import.meta.env.DEV && !isTauri()) {
    const { responder } = await import('./ejemplo/responder')
    return responder(comando, datos ?? {}) as Promise<T>
  }
  return invoke<T>(comando, datos)
}

export const listarRepos = () => pedir<{ repos: Repo[]; aviso: string | null }>('listar_repos')
export const abrirRepo = (nombre: string, actualizar = false) => pedir<Proyecto>('abrir_repo', { nombre, actualizar })
export const abrirCarpeta = () => pedir<Proyecto | null>('abrir_carpeta')
export const leerArchivo = (id: string) => pedir<string>('leer_archivo', { id })
export const leerImagen = (id: string) => pedir<string>('leer_imagen', { id })
export const corregir = (id: string, parte: Parte | null) => pedir<Analisis>('corregir', { id, parte })
export const permitirClaude = () => pedir<void>('permitir_claude')
export const explicacionGuardada = (objetivo: Objetivo) => pedir<Explicacion | null>('explicacion_guardada', { objetivo })
export const lecturaGuardada = (id: string) => pedir<Lectura | null>('lectura_guardada', { id })
export const leerConClaude = (id: string) => pedir<Lectura>('leer_con_claude', { id })
export const cuentaClaude = () => pedir<CuentaClaude | null>('cuenta_claude')
export const explicarConClaude = (objetivo: Objetivo) => pedir<Explicacion>('explicar_con_claude', { objetivo })

/** Rust manda los errores como texto ya redactado para la persona. */
export const mensajeDe = (e: unknown) => (typeof e === 'string' ? e : e instanceof Error ? e.message : 'Algo falló. Prueba otra vez.')
