-- Tablas principales de la tienda en línea.
create table pedidos (id serial primary key, datos jsonb);
CREATE TABLE IF NOT EXISTS public.clientes (id serial primary key);
create table usuarios (id serial primary key, nombre text);
