begin;

create table if not exists public.suggestion_rate_limits (
  fingerprint text primary key,
  window_started_at timestamptz not null default to_timestamp(0),
  last_submitted_at timestamptz not null default to_timestamp(0)
);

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
  client_fingerprint text
)
returns void
language plpgsql
security definer
set search_path = public
as $$
declare
  rate_row public.suggestion_rate_limits%rowtype;
  window_interval constant interval := interval '2 minutes';
begin
  if client_fingerprint is null or btrim(client_fingerprint) = '' then
    raise exception 'missing_client_fingerprint' using errcode = '22004';
  end if;

  insert into public.suggestion_rate_limits (fingerprint)
  values (client_fingerprint)
  on conflict (fingerprint) do nothing;

  select *
  into rate_row
  from public.suggestion_rate_limits
  where fingerprint = client_fingerprint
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
  where fingerprint = client_fingerprint;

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
    name_input,
    city_input,
    frequency_input,
    address_input,
    day_input,
    time_input,
    description_input,
    client_fingerprint
  );
end;
$$;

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
