-- Schéma initial de Distrup. Documentation : docs/DATABASE.md

CREATE FUNCTION set_updated_at() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;

-- Annuaire --------------------------------------------------------------------

CREATE TABLE cities (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name         text NOT NULL CHECK (btrim(name) <> '' AND char_length(name) <= 120),
    slug         text NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    postal_codes text[] NOT NULL DEFAULT '{}',
    region       text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX cities_postal_codes_idx ON cities USING gin (postal_codes);

CREATE TABLE associations (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    city_id     uuid NOT NULL REFERENCES cities (id) ON DELETE RESTRICT,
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
    -- Fiche fictive, créée par `distrup-api seed-demo`.
    is_demo     boolean NOT NULL DEFAULT false,
    -- Nom et description sans accents ni majuscules, calculés par l'application.
    search_text text NOT NULL DEFAULT '',
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    verified_at timestamptz,
    CHECK ((latitude IS NULL) = (longitude IS NULL)),
    -- Rien n'est publié sans date de vérification.
    CHECK (status <> 'published' OR verified_at IS NOT NULL)
);
CREATE INDEX associations_city_status_idx ON associations (city_id, status);
CREATE INDEX associations_status_name_idx ON associations (status, search_text);

CREATE TABLE association_categories (
    id   uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL UNIQUE,
    slug text NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$')
);

CREATE TABLE association_category_links (
    association_id uuid NOT NULL REFERENCES associations (id) ON DELETE CASCADE,
    category_id    uuid NOT NULL REFERENCES association_categories (id) ON DELETE RESTRICT,
    PRIMARY KEY (association_id, category_id)
);
CREATE INDEX association_category_links_category_idx ON association_category_links (category_id);

CREATE TABLE distributions (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id    uuid NOT NULL REFERENCES associations (id) ON DELETE CASCADE,
    position          smallint NOT NULL DEFAULT 0,
    title             text NOT NULL CHECK (btrim(title) <> ''),
    kind              text NOT NULL CHECK (kind IN ('parcel', 'meal', 'grocery', 'produce')),
    frequency         text CHECK (frequency IN ('daily', 'weekly', 'biweekly', 'monthly')),
    description       text,
    schedule          text,
    access_conditions text,
    products          text[] NOT NULL DEFAULT '{}',
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX distributions_association_idx ON distributions (association_id, position);
CREATE INDEX distributions_kind_idx ON distributions (kind);

CREATE TABLE collection_points (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id uuid NOT NULL REFERENCES associations (id) ON DELETE CASCADE,
    position       smallint NOT NULL DEFAULT 0,
    name           text NOT NULL CHECK (btrim(name) <> ''),
    address        text NOT NULL CHECK (btrim(address) <> ''),
    latitude       double precision CHECK (latitude BETWEEN -90 AND 90),
    longitude      double precision CHECK (longitude BETWEEN -180 AND 180),
    schedule       text,
    description    text,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CHECK ((latitude IS NULL) = (longitude IS NULL))
);
CREATE INDEX collection_points_association_idx ON collection_points (association_id, position);

CREATE TABLE association_opening_hours (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id uuid NOT NULL REFERENCES associations (id) ON DELETE CASCADE,
    -- Jour ISO : 1 = lundi, 7 = dimanche.
    weekday        smallint NOT NULL CHECK (weekday BETWEEN 1 AND 7),
    opening_time   time NOT NULL,
    closing_time   time NOT NULL,
    CHECK (opening_time < closing_time),
    UNIQUE (association_id, weekday, opening_time)
);

-- Administration --------------------------------------------------------------

CREATE TABLE admin_users (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email         text NOT NULL CHECK (email = lower(email)),
    password_hash text NOT NULL CHECK (password_hash LIKE '$argon2id$%'),
    role          text NOT NULL DEFAULT 'moderator' CHECK (role IN ('moderator', 'admin')),
    created_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (email)
);

CREATE TABLE admin_sessions (
    id                 uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    admin_id           uuid NOT NULL REFERENCES admin_users (id) ON DELETE CASCADE,
    -- SHA-256 du jeton : une fuite de la base ne permet pas d'ouvrir une session.
    session_token_hash bytea NOT NULL UNIQUE CHECK (octet_length(session_token_hash) = 32),
    expires_at         timestamptz NOT NULL,
    created_at         timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX admin_sessions_admin_idx ON admin_sessions (admin_id);
CREATE INDEX admin_sessions_expires_idx ON admin_sessions (expires_at);

CREATE TABLE audit_logs (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- NULL : opération faite en ligne de commande, ou compte supprimé.
    admin_id    uuid REFERENCES admin_users (id) ON DELETE SET NULL,
    action      text NOT NULL,
    entity_type text NOT NULL,
    entity_id   uuid,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_created_idx ON audit_logs (created_at DESC);
CREATE INDEX audit_logs_entity_idx ON audit_logs (entity_type, entity_id);

-- Contributions ---------------------------------------------------------------

CREATE TABLE suggestions (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    proposed_name  text NOT NULL CHECK (btrim(proposed_name) <> '' AND char_length(proposed_name) <= 200),
    -- Ville telle que saisie, et ville de l'annuaire si elle est reconnue.
    proposed_city  text NOT NULL CHECK (btrim(proposed_city) <> '' AND char_length(proposed_city) <= 120),
    city_id        uuid REFERENCES cities (id) ON DELETE SET NULL,
    address        text CHECK (char_length(address) <= 200),
    schedule       text CHECK (char_length(schedule) <= 200),
    description    text CHECK (char_length(description) <= 800),
    contact_email  text,
    website        text CHECK (website ~* '^https?://'),
    source_url     text CHECK (source_url ~* '^https?://'),
    status         text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected')),
    association_id uuid REFERENCES associations (id) ON DELETE SET NULL,
    created_at     timestamptz NOT NULL DEFAULT now(),
    reviewed_at    timestamptz,
    CHECK ((status = 'pending') = (reviewed_at IS NULL))
);
CREATE INDEX suggestions_status_idx ON suggestions (status, created_at DESC);

CREATE TABLE suggestion_events (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    suggestion_id uuid NOT NULL REFERENCES suggestions (id) ON DELETE CASCADE,
    admin_id      uuid REFERENCES admin_users (id) ON DELETE SET NULL,
    action        text NOT NULL CHECK (action IN ('submitted', 'approved', 'rejected', 'imported')),
    comment       text CHECK (char_length(comment) <= 1000),
    created_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX suggestion_events_suggestion_idx ON suggestion_events (suggestion_id, created_at);

CREATE TABLE reports (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    association_id uuid NOT NULL REFERENCES associations (id) ON DELETE CASCADE,
    kind           text NOT NULL CHECK (kind IN ('schedule', 'address', 'closed', 'conditions', 'other')),
    message        text NOT NULL CHECK (char_length(message) BETWEEN 10 AND 800),
    contact_email  text,
    status         text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved')),
    created_at     timestamptz NOT NULL DEFAULT now(),
    resolved_at    timestamptz,
    CHECK ((status = 'open') = (resolved_at IS NULL))
);
CREATE INDEX reports_status_idx ON reports (status, created_at DESC);

-- Reprise de l'ancienne base Firestore ----------------------------------------

-- Correspondance entre un document Firestore et la ligne créée : rend l'import
-- rejouable sans doublon.
CREATE TABLE legacy_refs (
    collection  text NOT NULL,
    document_id text NOT NULL,
    entity_id   uuid NOT NULL,
    imported_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (collection, document_id)
);

CREATE TRIGGER cities_updated BEFORE UPDATE ON cities
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER associations_updated BEFORE UPDATE ON associations
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER distributions_updated BEFORE UPDATE ON distributions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER collection_points_updated BEFORE UPDATE ON collection_points
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
