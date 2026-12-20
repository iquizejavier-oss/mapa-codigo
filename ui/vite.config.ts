import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [react()],
  // El puerto tiene que ser siempre el mismo: es el que espera la ventana al desarrollar.
  server: { port: 5183, strictPort: true, fs: { allow: ['..'] } },
  build: { target: 'es2024', chunkSizeWarningLimit: 900 },
  test: { environment: 'jsdom', include: ['src/**/*.test.{ts,tsx}'] },
})
