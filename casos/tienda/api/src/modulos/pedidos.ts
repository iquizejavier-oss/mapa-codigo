import type { App } from '../app.js';
import { consultar } from '../db/base.js';

const cache = new Map<string, number>();

async function guardarPedido(db: any, datos: unknown) {
  cache.get('/no/es/ruta');
  return consultar(db, 'insert into pedidos (datos) values ($1)', [datos]);
}

export async function rutasPedidosTienda(app: App, { db }: any) {
  app.post('/pedidos', { schema: {} }, async (req) => guardarPedido(db, req.body));
  app.get('/pedidos/:token', async () => consultar(db, 'select * from pedidos', []));
}

export async function rutasPedidosPanel(app: App, { db }: any) {
  app.get('/pedidos', async () => consultar(db, `select * from pedidos p join clientes c on c.id = p.cliente`, []));
  app.get('/pedidos/contador', async () => 1);
  app.get('/pedidos/:id', async () => 1);
  app.post('/pedidos/:id/aprobar', async () => 1);
  app.post('/pedidos/:id/rechazar', async () => 1);
  app.post('/pedidos/:id/foto', async () => 1);
}
