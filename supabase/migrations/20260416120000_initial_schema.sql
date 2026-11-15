-- Schéma de base foodCampus (tables, contraintes, RLS).
-- Restauré depuis l'ancien supabase/schema.sql (supprimé au commit « Delete supabase directory »).
-- La RPC submit_suggestion est définie dans 20260416121500_security_hardening.sql.

-- ============================================================
-- Schema foodCampus
-- A executer dans l'editeur SQL de Supabase
-- ============================================================

create extension if not exists pgcrypto;

-- ============================================================
-- Tables
-- ============================================================

create table if not exists public.cities (
  id         uuid primary key default gen_random_uuid(),
  name       text not null,
  slug       text not null unique,
  created_at timestamptz not null default now()
);

create table if not exists public.associations (
  id           uuid primary key default gen_random_uuid(),
  city_id      uuid references public.cities(id) on delete set null,
  name         text not null,
  description  text,
  address      text,
  zip_code     text,
  latitude     double precision,
  longitude    double precision,
  frequency    text,
  day_of_week  text,
  time         text,
  schedule     text,
  image        text,
  website      text,
  products     text[] not null default '{}',
  is_verified  boolean not null default false,
  created_at   timestamptz not null default now()
);

create table if not exists public.suggestions (
  id            uuid primary key default gen_random_uuid(),
  name          text not null,
  address       text,
  city          text not null,
  frequency     text not null,
  day           text,
  time          text,
  description   text,
  status        text not null default 'pending',
  submitted_at  timestamptz not null default now(),
  reviewed_at   timestamptz,
  reviewer_note text
);

create index if not exists associations_city_verified_idx
  on public.associations (city_id, is_verified, name);

create index if not exists suggestions_status_submitted_idx
  on public.suggestions (status, submitted_at desc);

-- ============================================================
-- Contraintes
-- ============================================================


do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'cities_name_not_blank'
  ) then
    alter table public.cities
      add constraint cities_name_not_blank
      check (length(btrim(name)) > 0);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'cities_slug_not_blank'
  ) then
    alter table public.cities
      add constraint cities_slug_not_blank
      check (length(btrim(slug)) > 0);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'associations_frequency_check'
  ) then
    alter table public.associations
      add constraint associations_frequency_check
      check (
        frequency is null or frequency in ('weekly', 'monthly')
      );
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_name_not_blank'
  ) then
    alter table public.suggestions
      add constraint suggestions_name_not_blank
      check (length(btrim(name)) between 1 and 200);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_city_not_blank'
  ) then
    alter table public.suggestions
      add constraint suggestions_city_not_blank
      check (length(btrim(city)) between 1 and 120);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_frequency_check'
  ) then
    alter table public.suggestions
      add constraint suggestions_frequency_check
      check (frequency in ('weekly', 'monthly'));
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_status_check'
  ) then
    alter table public.suggestions
      add constraint suggestions_status_check
      check (status in ('pending', 'approved', 'rejected'));
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_address_length_check'
  ) then
    alter table public.suggestions
      add constraint suggestions_address_length_check
      check (address is null or length(btrim(address)) <= 200);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_day_length_check'
  ) then
    alter table public.suggestions
      add constraint suggestions_day_length_check
      check (day is null or length(btrim(day)) <= 60);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_time_length_check'
  ) then
    alter table public.suggestions
      add constraint suggestions_time_length_check
      check (time is null or length(btrim(time)) <= 60);
  end if;
end $$;

do $$
begin
  if not exists (
    select 1
    from pg_constraint
    where conname = 'suggestions_description_length_check'
  ) then
    alter table public.suggestions
      add constraint suggestions_description_length_check
      check (description is null or length(btrim(description)) <= 800);
  end if;
end $$;

-- ============================================================
-- Row Level Security
-- ============================================================

alter table public.cities enable row level security;
alter table public.associations enable row level security;
alter table public.suggestions enable row level security;

drop policy if exists "Cities are readable by everyone" on public.cities;
create policy "Cities are readable by everyone"
  on public.cities
  for select
  using (true);

drop policy if exists "Verified associations are readable by everyone" on public.associations;
create policy "Verified associations are readable by everyone"
  on public.associations
  for select
  using (is_verified = true);

-- Aucune policy publique sur suggestions :
-- les inserts passent uniquement par la RPC submit_suggestion (migration suivante).
