async function pedir<T>(metodo: string, url: string, cuerpo?: unknown): Promise<T> {
  const r = await fetch(url, { method: metodo, body: JSON.stringify(cuerpo) });
  return r.json();
}
export const api = {
  get: <T>(url: string) => pedir<T>('GET', url),
  post: <T>(url: string, cuerpo?: unknown) => pedir<T>('POST', url, cuerpo),
  subir: <T>(url: string, archivos: File[]) => pedir<T>('POST', url, archivos),
};
export const qs = (p: object) => `?${new URLSearchParams(p as any)}`;
