import { useState } from 'react';
import { api, qs } from '@/lib/api';
import { Boton } from '../componentes/Boton';

export function Pedidos({ id, accion }: { id: number; accion: string }) {
  const [estado] = useState('nuevo');
  api.get<unknown[]>(`/api/panel/pedidos${qs({ estado })}`);
  api.get(`/api/panel/pedidos/${id}`);
  api.get('/api/panel/pedidos/contador');
  api.post(`/api/panel/pedidos/${id}/${accion}`);
  api.subir('/api/panel/pedidos/' + id + '/foto', []);
  api.get('/api/panel/no-existe');
  return <div><Boton /><a href="https://wa.me/591">WhatsApp</a><img src={`/fotos/${id}`} /></div>;
}
