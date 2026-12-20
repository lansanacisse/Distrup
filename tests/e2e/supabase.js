// Fausse base Supabase, en mémoire : les tests n'atteignent jamais la vraie.
// Les vraies règles d'accès sont testées dans tests/supabase.
import { randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
export const ADDRESS = read('apps/web/src/services/supabase.rs').match(/https:\/\/[a-z0-9]+\.supabase\.co/)[0];
export const ACCOUNT = { email: 'admin@example.org', password: 'mot-de-passe-de-test' };

export const session = (seconds = 3600) => ({
  access_token: 'jeton',
  refresh_token: 'renouvellement',
  expires_at: Math.floor(Date.now() / 1000) + seconds,
  user: { email: ACCOUNT.email },
});

export async function mockSupabase(page) {
  const db = { ...JSON.parse(read('fixtures/annuaire.json')), logs: [], down: false, calls: [] };
  const log = (action, entity_type, entity_id) => db.logs.unshift({
    id: randomUUID(), admin_id: randomUUID(), action, entity_type, entity_id, created_at: new Date().toISOString(),
  });
  const conflict = [409, { code: '23505', message: 'duplicate key value violates unique constraint "x_slug_key"' }];

  const answer = (request) => {
    const url = new URL(request.url());
    const call = `${request.method()} ${url.pathname.replace('/rest/v1', '')}`;
    const body = request.postDataJSON?.() ?? null;
    const admin = request.headers().authorization === 'Bearer jeton';
    const id = url.searchParams.get('id')?.replace('eq.', '');
    db.calls.push(call);
    if (!admin && !call.startsWith('GET') && !call.includes('/auth/')) return [401, { code: '42501', message: 'refus' }];
    switch (call) {
      case 'GET /cities': return [200, db.cities];
      case 'GET /association_categories': return [200, db.categories];
      case 'GET /audit_logs': return admin ? [200, db.logs] : [401, { code: '42501', message: 'refus' }];
      case 'GET /associations':
        return [200, db.associations.filter((a) => (admin || a.status === 'published') && (!id || a.id === id))];
      case 'PATCH /associations': {
        const found = db.associations.find((a) => a.id === id);
        Object.assign(found, body);
        log('archive', 'association', id);
        return [200, [{ id }]];
      }
      case 'POST /rpc/save_association': {
        const { association_id, input } = body;
        if (db.associations.some((a) => a.slug === input.slug && a.id !== association_id)) return conflict;
        const { city_id, category_ids, mark_verified, ...fields } = input;
        const saved = {
          ...fields,
          id: association_id ?? randomUUID(),
          city: db.cities.find((c) => c.id === city_id),
          categories: db.categories.filter((c) => category_ids.includes(c.id)),
          distributions: input.distributions.map((d) => ({ id: randomUUID(), ...d })),
          collection_points: input.collection_points.map((p) => ({ id: randomUUID(), ...p })),
          verified_at: input.status === 'published' ? new Date().toISOString() : null,
          updated_at: new Date().toISOString(),
        };
        const at = db.associations.findIndex((a) => a.id === association_id);
        if (at < 0) db.associations.push(saved); else db.associations[at] = saved;
        log(at < 0 ? 'create' : 'update', 'association', saved.id);
        return [200, saved.id];
      }
      case 'POST /cities': {
        if (db.cities.some((c) => c.slug === body.slug)) return conflict;
        const city = { id: randomUUID(), ...body };
        db.cities.push(city);
        log('create', 'city', city.id);
        return [201, [{ id: city.id }]];
      }
      case 'POST /auth/v1/logout': return [204, ''];
      case 'POST /auth/v1/token':
        if (url.searchParams.get('grant_type') === 'refresh_token') {
          return body.refresh_token === 'renouvellement' ? [200, session()] : [400, { error_code: 'refresh_token_not_found' }];
        }
        return body.email === ACCOUNT.email && body.password === ACCOUNT.password
          ? [200, session()] : [400, { error_code: 'invalid_credentials' }];
      default: throw new Error(`appel imprévu : ${call}`);
    }
  };

  await page.route(`${ADDRESS}/**`, async (route) => {
    const headers = { 'access-control-allow-origin': '*', 'access-control-allow-headers': '*, authorization', 'access-control-allow-methods': '*' };
    if (db.down) return route.abort();
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers });
    const [status, body] = answer(route.request());
    return route.fulfill({ status, headers, contentType: 'application/json', body: status === 204 ? '' : JSON.stringify(body) });
  });
  return db;
}

/** Ouvre l'onglet avec une session d'administration. */
export const signIn = (page, seconds) => page.addInitScript(
  (value) => { if (!sessionStorage.getItem('distrup.admin')) sessionStorage.setItem('distrup.admin', value); },
  JSON.stringify(session(seconds)),
);
