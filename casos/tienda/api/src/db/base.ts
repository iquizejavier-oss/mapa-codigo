import pg from 'pg';
export async function consultar(db: pg.Pool, sql: string, valores: unknown[]) {
  return db.query(sql, valores);
}
