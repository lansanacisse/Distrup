-- Base Supabase de Distrup : annuaire public en lecture, modifiable par les
-- seuls administrateurs. À exécuter une fois, en entier, sur un projet vide.
-- Documentation : docs/SUPABASE.md
BEGIN;

-- Tables ----------------------------------------------------------------------

CREATE TABLE public.cities (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name         text NOT NULL CHECK (btrim(name) <> '' AND char_length(name) <= 120),
    slug         text NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    postal_codes text[] NOT NULL DEFAULT '{}',
    region       text
);

CREATE TABLE public.association_categories (
    id   uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL UNIQUE,
    slug text NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$')
);

CREATE TABLE public.associations (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    city_id     uuid NOT NULL REFERENCES public.cities (id) ON DELETE RESTRICT,
    name        text NOT NULL CHECK (btrim(name) <> '' AND char_length(name) <= 200),
    slug        text NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    description text CHECK (char_length(description) <= 2000),
    address     text CHECK (char_length(address) <= 200),
    postal_code text CHECK (postal_code ~ '^[0-9]{5}$'),
    latitude    double precision CHECK (latitude BETWEEN -90 AND 90),
    longitude   double precision CHECK (longitude BETWEEN -180 AND 180),
    phone       text,
    email       text,
    website     text CHECK (website ~* '^https?://'),
    logo_url    text CHECK (logo_url ~* '^https://'),
    status      text NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending', 'published', 'archived')),
    is_demo     boolean NOT NULL DEFAULT false,
    verified_at timestamptz,
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CHECK ((latitude IS NULL) = (longitude IS NULL)),
    -- Rien n'est publié sans date de vérification.
    CHECK (status <> 'published' OR verified_at IS NOT NULL)
);
CREATE INDEX associations_city_idx ON public.associations (city_id);

CREATE TABLE public.association_category_links (
    association_id uuid NOT NULL REFERENCES public.associations (id) ON DELETE CASCADE,
    category_id    uuid NOT NULL REFERENCES public.association_categories (id) ON DELETE RESTRICT,
    PRIMARY KEY (association_id, category_id)
);
CREATE INDEX association_category_links_category_idx
    ON public.association_category_links (category_id);

CREATE TABLE public.distributions (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id    uuid NOT NULL REFERENCES public.associations (id) ON DELETE CASCADE,
    position          smallint NOT NULL DEFAULT 0,
    title             text NOT NULL CHECK (btrim(title) <> ''),
    kind              text NOT NULL CHECK (kind IN ('parcel', 'meal', 'grocery', 'produce')),
    frequency         text CHECK (frequency IN ('daily', 'weekly', 'biweekly', 'monthly')),
    description       text,
    schedule          text,
    access_conditions text,
    registration_url  text CHECK (registration_url ~* '^https?://'),
    products          text[] NOT NULL DEFAULT '{}'
);
CREATE INDEX distributions_association_idx ON public.distributions (association_id, position);

CREATE TABLE public.collection_points (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id uuid NOT NULL REFERENCES public.associations (id) ON DELETE CASCADE,
    position       smallint NOT NULL DEFAULT 0,
    name           text NOT NULL CHECK (btrim(name) <> ''),
    address        text NOT NULL CHECK (btrim(address) <> ''),
    latitude       double precision CHECK (latitude BETWEEN -90 AND 90),
    longitude      double precision CHECK (longitude BETWEEN -180 AND 180),
    schedule       text,
    description    text,
    CHECK ((latitude IS NULL) = (longitude IS NULL))
);
CREATE INDEX collection_points_association_idx
    ON public.collection_points (association_id, position);

CREATE TABLE public.association_opening_hours (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id uuid NOT NULL REFERENCES public.associations (id) ON DELETE CASCADE,
    -- Jour ISO : 1 = lundi, 7 = dimanche.
    weekday        smallint NOT NULL CHECK (weekday BETWEEN 1 AND 7),
    opening_time   time NOT NULL,
    closing_time   time NOT NULL,
    CHECK (opening_time < closing_time),
    UNIQUE (association_id, weekday, opening_time)
);

CREATE TABLE public.audit_logs (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- NULL : opération faite depuis le tableau de bord Supabase.
    admin_id    uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    action      text NOT NULL,
    entity_type text NOT NULL,
    entity_id   uuid NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_created_idx ON public.audit_logs (created_at DESC);

-- Administrateurs -------------------------------------------------------------

-- Hors du schéma `public` : l'API de Supabase ne l'expose pas. Avoir un compte
-- ne donne aucun droit, il faut figurer dans cette table.
CREATE SCHEMA private;

CREATE TABLE private.admins (
    user_id uuid PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE
);

CREATE FUNCTION private.is_admin() RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = '' AS $$
    SELECT EXISTS (SELECT 1 FROM private.admins WHERE user_id = auth.uid());
$$;

-- Historique ------------------------------------------------------------------

CREATE FUNCTION private.log_change() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = '' AS $$
BEGIN
    INSERT INTO public.audit_logs (admin_id, action, entity_type, entity_id)
    VALUES (
        auth.uid(),
        CASE
            WHEN TG_OP = 'INSERT' THEN 'create'
            WHEN to_jsonb(NEW) ->> 'status' = 'archived'
                 AND to_jsonb(OLD) ->> 'status' <> 'archived' THEN 'archive'
            ELSE 'update'
        END,
        TG_ARGV[0],
        NEW.id
    );
    RETURN NULL;
END;
$$;

CREATE TRIGGER cities_log AFTER INSERT OR UPDATE ON public.cities
    FOR EACH ROW EXECUTE FUNCTION private.log_change('city');
CREATE TRIGGER associations_log AFTER INSERT OR UPDATE ON public.associations
    FOR EACH ROW EXECUTE FUNCTION private.log_change('association');

-- Enregistrement d'une fiche --------------------------------------------------

-- La fiche et tout ce qu'elle contient, en une transaction. Les règles d'accès
-- s'appliquent : la fonction s'exécute avec les droits de l'appelant.
CREATE FUNCTION public.save_association(association_id uuid, input jsonb) RETURNS uuid
LANGUAGE plpgsql SECURITY INVOKER SET search_path = '' AS $$
#variable_conflict use_column
DECLARE
    target  uuid := coalesce(save_association.association_id, gen_random_uuid());
    before  public.associations;
    checked timestamptz;
BEGIN
    SELECT * INTO before FROM public.associations a WHERE a.id = target FOR UPDATE;

    checked := before.verified_at;
    IF coalesce((input ->> 'mark_verified')::boolean, false)
       OR (input ->> 'status' = 'published' AND before.status IS DISTINCT FROM 'published') THEN
        checked := coalesce((input ->> 'verified_at')::timestamptz, now());
    END IF;

    INSERT INTO public.associations AS a (
        id, city_id, name, slug, description, address, postal_code, latitude, longitude,
        phone, email, website, logo_url, status, is_demo, verified_at, updated_at
    ) VALUES (
        target, (input ->> 'city_id')::uuid, input ->> 'name', input ->> 'slug',
        input ->> 'description', input ->> 'address', input ->> 'postal_code',
        (input ->> 'latitude')::double precision, (input ->> 'longitude')::double precision,
        input ->> 'phone', input ->> 'email', input ->> 'website', input ->> 'logo_url',
        input ->> 'status', coalesce((input ->> 'is_demo')::boolean, false), checked, now()
    )
    ON CONFLICT (id) DO UPDATE SET
        city_id = excluded.city_id, name = excluded.name, slug = excluded.slug,
        description = excluded.description, address = excluded.address,
        postal_code = excluded.postal_code, latitude = excluded.latitude,
        longitude = excluded.longitude, phone = excluded.phone, email = excluded.email,
        website = excluded.website, logo_url = excluded.logo_url, status = excluded.status,
        is_demo = excluded.is_demo, verified_at = excluded.verified_at,
        updated_at = excluded.updated_at;

    DELETE FROM public.association_category_links l WHERE l.association_id = target;
    INSERT INTO public.association_category_links (association_id, category_id)
    SELECT target, value::uuid FROM jsonb_array_elements_text(input -> 'category_ids');

    DELETE FROM public.distributions d WHERE d.association_id = target;
    INSERT INTO public.distributions (
        association_id, position, title, kind, frequency, description, schedule,
        access_conditions, registration_url, products
    )
    SELECT target, (n - 1)::smallint, d ->> 'title', d ->> 'kind', d ->> 'frequency',
           d ->> 'description', d ->> 'schedule', d ->> 'access_conditions',
           d ->> 'registration_url',
           ARRAY(SELECT jsonb_array_elements_text(coalesce(d -> 'products', '[]')))
    FROM jsonb_array_elements(input -> 'distributions') WITH ORDINALITY AS t (d, n);

    DELETE FROM public.collection_points p WHERE p.association_id = target;
    INSERT INTO public.collection_points (
        association_id, position, name, address, latitude, longitude, schedule, description
    )
    SELECT target, (n - 1)::smallint, p ->> 'name', p ->> 'address',
           (p ->> 'latitude')::double precision, (p ->> 'longitude')::double precision,
           p ->> 'schedule', p ->> 'description'
    FROM jsonb_array_elements(input -> 'collection_points') WITH ORDINALITY AS t (p, n);

    DELETE FROM public.association_opening_hours h WHERE h.association_id = target;
    INSERT INTO public.association_opening_hours (
        association_id, weekday, opening_time, closing_time
    )
    SELECT target, (h ->> 'weekday')::smallint, (h ->> 'opening_time')::time,
           (h ->> 'closing_time')::time
    FROM jsonb_array_elements(input -> 'opening_hours') AS t (h);

    RETURN target;
END;
$$;

-- Droits ----------------------------------------------------------------------

-- Selon l'âge du projet, Supabase ouvre ou non les nouvelles tables à l'API :
-- on retire tout, puis on accorde le strict nécessaire.
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM PUBLIC, anon, authenticated;
REVOKE ALL ON FUNCTION public.save_association(uuid, jsonb) FROM PUBLIC, anon, authenticated;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA private FROM PUBLIC, anon, authenticated;

GRANT SELECT ON
    public.cities, public.association_categories, public.associations,
    public.association_category_links, public.distributions, public.collection_points,
    public.association_opening_hours
TO anon, authenticated;

-- Une fiche ou une ville ne se supprime pas depuis le site : on archive.
GRANT INSERT, UPDATE ON public.cities, public.associations TO authenticated;
GRANT INSERT, DELETE ON
    public.association_category_links, public.distributions, public.collection_points,
    public.association_opening_hours
TO authenticated;
GRANT SELECT ON public.audit_logs TO authenticated;
GRANT EXECUTE ON FUNCTION public.save_association(uuid, jsonb) TO authenticated;
GRANT USAGE ON SCHEMA private TO authenticated;
GRANT EXECUTE ON FUNCTION private.is_admin() TO authenticated;

-- Règles d'accès --------------------------------------------------------------

ALTER TABLE public.cities ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.association_categories ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.associations ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.association_category_links ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.distributions ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.collection_points ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.association_opening_hours ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.audit_logs ENABLE ROW LEVEL SECURITY;
ALTER TABLE private.admins ENABLE ROW LEVEL SECURITY;

CREATE POLICY "lecture publique" ON public.cities
    FOR SELECT TO anon, authenticated USING (true);
CREATE POLICY "lecture publique" ON public.association_categories
    FOR SELECT TO anon, authenticated USING (true);
CREATE POLICY "fiches publiées" ON public.associations
    FOR SELECT TO anon, authenticated USING (status = 'published');

-- Le contenu d'une fiche est visible quand la fiche l'est.
CREATE POLICY "comme la fiche" ON public.association_category_links
    FOR SELECT TO anon, authenticated
    USING (EXISTS (SELECT 1 FROM public.associations a WHERE a.id = association_id));
CREATE POLICY "comme la fiche" ON public.distributions
    FOR SELECT TO anon, authenticated
    USING (EXISTS (SELECT 1 FROM public.associations a WHERE a.id = association_id));
CREATE POLICY "comme la fiche" ON public.collection_points
    FOR SELECT TO anon, authenticated
    USING (EXISTS (SELECT 1 FROM public.associations a WHERE a.id = association_id));
CREATE POLICY "comme la fiche" ON public.association_opening_hours
    FOR SELECT TO anon, authenticated
    USING (EXISTS (SELECT 1 FROM public.associations a WHERE a.id = association_id));

CREATE POLICY "administration" ON public.cities FOR ALL TO authenticated
    USING ((SELECT private.is_admin())) WITH CHECK ((SELECT private.is_admin()));
CREATE POLICY "administration" ON public.associations FOR ALL TO authenticated
    USING ((SELECT private.is_admin())) WITH CHECK ((SELECT private.is_admin()));
CREATE POLICY "administration" ON public.association_category_links FOR ALL TO authenticated
    USING ((SELECT private.is_admin())) WITH CHECK ((SELECT private.is_admin()));
CREATE POLICY "administration" ON public.distributions FOR ALL TO authenticated
    USING ((SELECT private.is_admin())) WITH CHECK ((SELECT private.is_admin()));
CREATE POLICY "administration" ON public.collection_points FOR ALL TO authenticated
    USING ((SELECT private.is_admin())) WITH CHECK ((SELECT private.is_admin()));
CREATE POLICY "administration" ON public.association_opening_hours FOR ALL TO authenticated
    USING ((SELECT private.is_admin())) WITH CHECK ((SELECT private.is_admin()));
CREATE POLICY "administration" ON public.audit_logs FOR SELECT TO authenticated
    USING ((SELECT private.is_admin()));

COMMIT;
