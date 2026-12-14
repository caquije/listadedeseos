-- Esquema de la lista de deseos (Amigo secreto · Navidad 2026).
--
-- Cómo usarlo: abre tu proyecto en Supabase, entra a "SQL Editor",
-- pega TODO este archivo y pulsa "Run". Es seguro ejecutarlo más de una vez.
--
-- Nota: solo se guardan deseos. No existe ningún dato de quién le regala a quién.

create table if not exists public.deseos (
  id              uuid primary key default gen_random_uuid(),
  participante_id text not null check (char_length(participante_id) <= 40),
  titulo          text not null check (char_length(titulo) between 1 and 120),
  descripcion     text check (char_length(descripcion) <= 1000),
  enlace          text check (char_length(enlace) <= 600 and enlace ~ '^https?://'),
  imagen_url      text check (char_length(imagen_url) <= 600),
  creado_en       timestamptz not null default now(),
  actualizado_en  timestamptz not null default now()
);

create index if not exists deseos_participante_creado_idx
  on public.deseos (participante_id, creado_en desc);

create or replace function public.deseos_tocar_actualizado_en()
returns trigger
language plpgsql
as $$
begin
  new.actualizado_en = now();
  return new;
end;
$$;

drop trigger if exists deseos_actualizado_en on public.deseos;
create trigger deseos_actualizado_en
  before update on public.deseos
  for each row execute function public.deseos_tocar_actualizado_en();

-- Seguridad a nivel de fila: sin cuentas, cualquiera con la clave pública
-- puede leer y editar (decisión de confianza del diseño).
alter table public.deseos enable row level security;

drop policy if exists "deseos_select_anon" on public.deseos;
create policy "deseos_select_anon" on public.deseos
  for select to anon using (true);

drop policy if exists "deseos_insert_anon" on public.deseos;
create policy "deseos_insert_anon" on public.deseos
  for insert to anon with check (true);

drop policy if exists "deseos_update_anon" on public.deseos;
create policy "deseos_update_anon" on public.deseos
  for update to anon using (true) with check (true);

drop policy if exists "deseos_delete_anon" on public.deseos;
create policy "deseos_delete_anon" on public.deseos
  for delete to anon using (true);

grant usage on schema public to anon;
grant select, insert, update, delete on public.deseos to anon;

-- Fotos: bucket público "imagenes" (máx. 5 MB; jpeg, png y webp).
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values ('imagenes', 'imagenes', true, 5242880, array['image/jpeg', 'image/png', 'image/webp'])
on conflict (id) do update
  set public = excluded.public,
      file_size_limit = excluded.file_size_limit,
      allowed_mime_types = excluded.allowed_mime_types;

drop policy if exists "imagenes_insert_anon" on storage.objects;
create policy "imagenes_insert_anon" on storage.objects
  for insert to anon with check (bucket_id = 'imagenes');

drop policy if exists "imagenes_select_anon" on storage.objects;
create policy "imagenes_select_anon" on storage.objects
  for select to anon using (bucket_id = 'imagenes');

drop policy if exists "imagenes_delete_anon" on storage.objects;
create policy "imagenes_delete_anon" on storage.objects
  for delete to anon using (bucket_id = 'imagenes');
