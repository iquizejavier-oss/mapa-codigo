/** Arma el servidor y publica las dos zonas: tienda y panel. */
import Fastify, { type FastifyInstance } from 'fastify';
import rutasAuth from './modulos/auth.js';
import { rutasPedidosPanel, rutasPedidosTienda } from './modulos/pedidos.js';

export type App = FastifyInstance;

export async function crearApp(ctx: { db: unknown }) {
  const app = Fastify({ logger: true }).withTypeProvider();
  app.get('/fotos/:archivo', { schema: {} }, async (req, reply) => reply.send('x'));
  await app.register(async (tienda) => {
    await rutasPedidosTienda(tienda as App, ctx);
  }, { prefix: '/api/tienda' });
  await app.register(async (panel) => {
    await rutasAuth(panel as App, ctx);
    await rutasPedidosPanel(panel as App, ctx);
  }, { prefix: '/api/panel' });
  return app;
}
