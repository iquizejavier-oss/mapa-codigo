import type { App } from '../app.js';
export default async function rutasAuth(app: App, { db }: any) {
  app.post('/auth/entrar', async (req) => db.uno('select id from usuarios where nombre = $1', [req.body]));
}
