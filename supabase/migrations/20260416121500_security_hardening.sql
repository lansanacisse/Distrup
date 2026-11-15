begin;

drop function if exists public.submit_suggestion(
  text,
  text,
  text,
  text,
  text,
  text,
  text
);

drop function if exists public.submit_suggestion(
  text,
  text,
  text,
  text,
  text,
  text,
  text,
  text
);

create table if not exists public.suggestion_rate_limits (
  fingerprint text primary key,
  window_started_at timestamptz not null default to_timestamp(0),
  last_submitted_at timestamptz not null default to_timestamp(0)
);

-- Table interne : uniquement manipulée par submit_suggestion (security definer).
-- Sans RLS, PostgREST l'exposerait en lecture/écriture au rôle anon.
alter table public.suggestion_rate_limits enable row level security;
revoke all on table public.suggestion_rate_limits from anon, authenticated;

do $$
begin
  if to_regclass('public.suggestions') is not null then
    execute 'alter table public.suggestions enable row level security';
    execute 'alter table public.suggestions add column if not exists client_fingerprint text';
    execute 'comment on table public.suggestions is '
      || quote_literal('Suggestions are only writable through the submit_suggestion RPC; no public SELECT or INSERT policy is defined.');
  end if;
end
$$;

do $$
begin
  if to_regclass('public.associations') is not null then
    if not exists (
      select 1
      from pg_constraint
      where conname = 'associations_website_scheme_check'
    ) then
      execute format(
        'alter table public.associations add constraint associations_website_scheme_check check (website is null or website ~* %s) not valid',
        quote_literal('^https?://')
      );
    end if;

    if not exists (
      select 1
      from pg_constraint
      where conname = 'associations_image_scheme_check'
    ) then
      execute format(
        'alter table public.associations add constraint associations_image_scheme_check check (image is null or image ~* %s) not valid',
        quote_literal('^https://')
      );
    end if;
  end if;
end
$$;

create or replace function public.submit_suggestion(
  name_input text,
  city_input text,
  frequency_input text,
  address_input text default null,
  day_input text default null,
  time_input text default null,
  description_input text default null,
  -- Postgres exige un défaut après des paramètres optionnels ; la valeur
  -- vide est rejetée plus bas (missing_client_fingerprint).
  client_fingerprint text default null
)
returns void
language plpgsql
security definer
set search_path = public
as $$
declare
  rate_row public.suggestion_rate_limits%rowtype;
  window_interval constant interval := interval '2 minutes';
  normalized_name text;
  normalized_city text;
  normalized_frequency text;
  normalized_address text;
  normalized_day text;
  normalized_time text;
  normalized_description text;
  normalized_fingerprint text;
begin
  normalized_name := btrim(regexp_replace(coalesce(name_input, ''), '\s+', ' ', 'g'));
  normalized_city := btrim(regexp_replace(coalesce(city_input, ''), '\s+', ' ', 'g'));
  normalized_frequency := lower(btrim(coalesce(frequency_input, '')));
  normalized_address := nullif(btrim(regexp_replace(coalesce(address_input, ''), '\s+', ' ', 'g')), '');
  normalized_day := nullif(btrim(regexp_replace(coalesce(day_input, ''), '\s+', ' ', 'g')), '');
  normalized_time := nullif(btrim(regexp_replace(coalesce(time_input, ''), '\s+', ' ', 'g')), '');
  normalized_description := nullif(
    btrim(regexp_replace(coalesce(description_input, ''), '\s+', ' ', 'g')),
    ''
  );
  normalized_fingerprint := btrim(coalesce(client_fingerprint, ''));

  if normalized_name = '' then
    raise exception 'invalid_name' using errcode = '22023';
  end if;
  if char_length(normalized_name) > 200 then
    raise exception 'name_too_long' using errcode = '22001';
  end if;

  if normalized_city = '' then
    raise exception 'invalid_city' using errcode = '22023';
  end if;
  if char_length(normalized_city) > 120 then
    raise exception 'city_too_long' using errcode = '22001';
  end if;

  if normalized_frequency not in ('weekly', 'monthly') then
    raise exception 'invalid_frequency' using errcode = '22023';
  end if;

  if normalized_address is not null and char_length(normalized_address) > 200 then
    raise exception 'address_too_long' using errcode = '22001';
  end if;
  if normalized_day is not null and char_length(normalized_day) > 60 then
    raise exception 'day_too_long' using errcode = '22001';
  end if;
  if normalized_time is not null and char_length(normalized_time) > 60 then
    raise exception 'time_too_long' using errcode = '22001';
  end if;
  if normalized_description is not null and char_length(normalized_description) > 800 then
    raise exception 'description_too_long' using errcode = '22001';
  end if;

  if normalized_fingerprint = '' then
    raise exception 'missing_client_fingerprint' using errcode = '22004';
  end if;
  if char_length(normalized_fingerprint) > 128 then
    raise exception 'invalid_client_fingerprint' using errcode = '22023';
  end if;

  insert into public.suggestion_rate_limits (fingerprint)
  values (normalized_fingerprint)
  on conflict (fingerprint) do nothing;

  select *
  into rate_row
  from public.suggestion_rate_limits
  where fingerprint = normalized_fingerprint
  for update;

  if rate_row.last_submitted_at > now() - window_interval then
    raise exception 'rate_limited' using errcode = 'P0001';
  end if;

  update public.suggestion_rate_limits
  set last_submitted_at = now(),
      window_started_at = case
        when rate_row.last_submitted_at <= now() - window_interval then now()
        else rate_row.window_started_at
      end
  where fingerprint = normalized_fingerprint;

  insert into public.suggestions (
    name,
    city,
    frequency,
    address,
    day,
    time,
    description,
    client_fingerprint
  ) values (
    normalized_name,
    normalized_city,
    normalized_frequency,
    normalized_address,
    normalized_day,
    normalized_time,
    normalized_description,
    normalized_fingerprint
  );
end;
$$;

revoke all on function public.submit_suggestion(
  text,
  text,
  text,
  text,
  text,
  text,
  text,
  text
) from public;

grant execute on function public.submit_suggestion(
  text,
  text,
  text,
  text,
  text,
  text,
  text,
  text
) to anon, authenticated;

commit;
