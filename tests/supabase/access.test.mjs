// Règles d'accès de la base Supabase, sur un PostgreSQL embarqué.
import { PGlite } from '@electric-sql/pglite';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { before, test } from 'node:test';
import { directory, seed } from '../../scripts/supabase-seed.mjs';

const read = (name) =>
  readFileSync(new URL(`../../supabase/${name}`, import.meta.url), 'utf8').replaceAll('\r\n', '\n');
const ADMIN = '00000000-0000-4000-8000-000000000001';
const STRANGER = '00000000-0000-4000-8000-000000000002';
const NANCY = directory.cities.find((c) => c.slug === 'nancy').id;
// Une fiche archivée reste en base, mais aucun visiteur ne la voit.
const PUBLIC = directory.associations.filter((a) => a.status === 'published');
const TABLES = [
  'cities',
  'association_categories',
  'associations',
  'association_category_links',
  'distributions',
  'collection_points',
  'association_opening_hours',
];
const DRAFT = {
  name: 'Brouillon',
  slug: 'brouillon',
  city_id: NANCY,
  status: 'pending',
  category_ids: [directory.categories[0].id],
  distributions: [{ title: 'Colis', kind: 'parcel', products: ['riz'] }],
  opening_hours: [{ weekday: 1, opening_time: '09:00', closing_time: '12:00' }],
  collection_points: [{ name: 'Point', address: '1 rue X' }],
};

let db;
before(async () => {
  db = new PGlite();
  // Ce que Supabase fournit, avec ses droits les plus larges (anciens projets).
  await db.exec(`
    CREATE ROLE anon; CREATE ROLE authenticated;
    GRANT USAGE ON SCHEMA public TO anon, authenticated;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON TABLES TO anon, authenticated;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON FUNCTIONS TO anon, authenticated;
    CREATE SCHEMA auth; GRANT USAGE ON SCHEMA auth TO anon, authenticated;
    CREATE TABLE auth.users (id uuid PRIMARY KEY);
    CREATE FUNCTION auth.uid() RETURNS uuid LANGUAGE sql STABLE AS
      $$ SELECT nullif(current_setting('request.jwt.claim.sub', true), '')::uuid $$;
    INSERT INTO auth.users VALUES ('${ADMIN}'), ('${STRANGER}');`);
  await db.exec(read('schema.sql'));
  await db.exec(read('seed.sql'));
  await db.exec(`INSERT INTO private.admins VALUES ('${ADMIN}')`);
});

/** Exécute une requête comme le ferait l'API, puis annule tout. */
async function as(role, user, action) {
  await db.exec('BEGIN');
  try {
    await db.query(`SELECT set_config('request.jwt.claim.sub', $1, true)`, [user ?? '']);
    await db.exec(`SET LOCAL ROLE ${role}`);
    return await action();
  } finally {
    await db.exec('ROLLBACK');
  }
}
const visitor = (action) => as('anon', null, action);
const stranger = (action) => as('authenticated', STRANGER, action);
const admin = (action) => as('authenticated', ADMIN, action);
const count = async (table) => (await db.query(`SELECT count(*)::int n FROM ${table}`)).rows[0].n;
const save = async (id, input) =>
  (await db.query('SELECT public.save_association($1, $2) id', [id, input])).rows[0].id;
const denied = { code: '42501' };

test('seed.sql est à jour', () => assert.equal(read('seed.sql'), seed));

test("l'annuaire relu est identique au fichier publié", () =>
  visitor(async () => {
    const { rows } = await db.query(`
      SELECT a.*, to_jsonb(c) city,
        (SELECT jsonb_agg(to_jsonb(d) ORDER BY position) FROM distributions d WHERE d.association_id = a.id) distributions,
        (SELECT jsonb_agg(k.slug ORDER BY k.slug) FROM association_category_links l
           JOIN association_categories k ON k.id = l.category_id WHERE l.association_id = a.id) categories,
        (SELECT jsonb_agg(jsonb_build_object('weekday', weekday, 'opening_time', left(opening_time::text, 5),
           'closing_time', left(closing_time::text, 5)) ORDER BY weekday, opening_time)
           FROM association_opening_hours h WHERE h.association_id = a.id) hours
      FROM associations a JOIN cities c ON c.id = a.city_id`);
    assert.equal(rows.length, PUBLIC.length);
    for (const expected of PUBLIC) {
      const found = rows.find((r) => r.id === expected.id);
      for (const key of ['name', 'slug', 'description', 'address', 'postal_code', 'latitude',
        'longitude', 'phone', 'email', 'website', 'logo_url', 'status', 'is_demo'])
        assert.equal(found[key], expected[key], `${expected.slug} : ${key}`);
      assert.equal(+found.verified_at, +new Date(expected.verified_at));
      assert.equal(found.city.slug, expected.city.slug);
      assert.deepEqual(found.categories, expected.categories.map((c) => c.slug).sort());
      assert.equal(found.distributions.length, expected.distributions.length);
      expected.distributions.forEach(({ id, ...d }, i) => {
        for (const key in d) assert.deepEqual(found.distributions[i][key], d[key], `${expected.slug} : ${key}`);
      });
      const hours = expected.opening_hours.map((h) => ({ ...h,
        opening_time: h.opening_time.slice(0, 5), closing_time: h.closing_time.slice(0, 5) }));
      hours.sort((a, b) => a.weekday - b.weekday || a.opening_time.localeCompare(b.opening_time));
      assert.deepEqual(found.hours ?? [], hours);
    }
  }));

test('toutes les tables ont des règles d’accès', async () => {
  const { rows } = await db.query(`SELECT relname FROM pg_class
    WHERE relnamespace IN ('public'::regnamespace, 'private'::regnamespace)
      AND relkind = 'r' AND NOT relrowsecurity`);
  assert.deepEqual(rows, []);
});

for (const [who, run] of [['un visiteur', visitor], ['un compte sans droits', stranger]]) {
  test(`${who} ne peut rien écrire`, async () => {
    for (const table of TABLES) {
      await assert.rejects(run(() => db.query(`INSERT INTO ${table} DEFAULT VALUES`)), table);
      await assert.rejects(run(() => db.query(`TRUNCATE ${table} CASCADE`)), denied, table);
      for (const statement of [`UPDATE ${table} SET ${table.endsWith('links') ? 'category_id = category_id' : 'id = id'}`, `DELETE FROM ${table}`]) {
        // Refus net, ou zéro ligne touchée par les règles.
        const touched = await run(() => db.query(statement)).then((r) => r.affectedRows, (e) => {
          assert.equal(e.code, '42501', statement);
          return 0;
        });
        assert.equal(touched, 0, statement);
      }
    }
    await assert.rejects(run(() => db.query(
      `INSERT INTO cities (name, slug) VALUES ('Metz', 'metz')`)), denied);
    await assert.rejects(run(() => save(null, DRAFT)), denied);
    await assert.rejects(run(() => save(directory.associations[0].id, DRAFT)), denied);
  });

  test(`${who} ne voit ni brouillon, ni archive, ni historique, ni administrateur`, async () => {
    await db.exec('BEGIN');
    try {
      const draft = await save(null, DRAFT);
      await db.query(`UPDATE associations SET status = 'archived' WHERE slug = 'cop1-nancy'`);
      await db.query(`SELECT set_config('request.jwt.claim.sub', $1, true)`, [run === visitor ? '' : STRANGER]);
      await db.exec(`SET LOCAL ROLE ${run === visitor ? 'anon' : 'authenticated'}`);
      assert.equal(await count('associations'), PUBLIC.length - 1);
      for (const table of TABLES.slice(3))
        assert.equal((await db.query(`SELECT count(*)::int n FROM ${table} WHERE association_id = $1`, [draft])).rows[0].n, 0, table);
    } finally {
      await db.exec('ROLLBACK');
    }
    const logs = await run(() => count('audit_logs')).catch((e) => (assert.equal(e.code, '42501'), 0));
    assert.equal(logs, 0);
    await assert.rejects(run(() => count('private.admins')), denied);
    await assert.rejects(run(() => db.query(`INSERT INTO private.admins VALUES ('${STRANGER}')`)), denied);
  });
}

test("l'administrateur crée, modifie, publie et archive, avec un historique", () =>
  admin(async () => {
    const id = await save(null, DRAFT);
    const one = async () => (await db.query('SELECT * FROM associations WHERE id = $1', [id])).rows[0];
    assert.equal((await one()).verified_at, null);
    const next = { ...DRAFT, name: 'Nouveau nom', status: 'published', opening_hours: [],
      distributions: [{ title: 'Un', kind: 'meal' }, { title: 'Deux', kind: 'produce' }] };
    assert.equal(await save(id, next), id);
    const published = await one();
    assert.equal(published.name, 'Nouveau nom');
    assert.ok(published.verified_at);
    const titles = await db.query('SELECT title FROM distributions WHERE association_id = $1 ORDER BY position', [id]);
    assert.deepEqual(titles.rows.map((r) => r.title), ['Un', 'Deux']);
    await db.query(`UPDATE associations SET status = 'archived' WHERE id = $1`, [id]);
    const logs = await db.query('SELECT action, admin_id FROM audit_logs WHERE entity_id = $1', [id]);
    assert.deepEqual(logs.rows.map((r) => r.action).sort(), ['archive', 'create', 'update']);
    assert.ok(logs.rows.every((r) => r.admin_id === ADMIN));
    await db.query(`INSERT INTO cities (name, slug) VALUES ('Metz', 'metz')`);
  }));

test("l'administrateur ne peut ni supprimer une fiche, ni effacer l'historique, ni nommer quelqu'un", async () => {
  for (const statement of ['DELETE FROM associations', 'DELETE FROM cities', 'DELETE FROM audit_logs',
    `INSERT INTO private.admins VALUES ('${STRANGER}')`])
    await assert.rejects(admin(() => db.query(statement)), denied, statement);
});

test('un enregistrement refusé ne laisse rien à moitié', async () => {
  const id = directory.associations[0].id;
  const bad = { ...DRAFT, slug: directory.associations[0].slug, distributions: [{ title: 'X', kind: 'inconnu' }] };
  await assert.rejects(admin(() => save(id, bad)), { code: '23514' });
  const { rows } = await db.query('SELECT name FROM associations WHERE id = $1', [id]);
  assert.equal(rows[0].name, directory.associations[0].name);
});
