import { nuevoReto } from '@/lib/reto';
export async function GET(request: Request) { return Response.json(nuevoReto()); }
