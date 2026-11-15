// Tests des règles Firestore (firestore.rules) sur l'émulateur.
// Lancer : npm test (depuis firestore-tests/)
import { after, before, beforeEach, describe, test } from 'node:test';
import { readFileSync } from 'node:fs';
import {
  assertFails,
  assertSucceeds,
  initializeTestEnvironment,
} from '@firebase/rules-unit-testing';
import {
  collection, doc, getDoc, getDocs, query, serverTimestamp, setDoc,
  Timestamp, where, writeBatch,
} from 'firebase/firestore';

let env;

before(async () => {
  env = await initializeTestEnvironment({
    projectId: 'demo-foodcampus',
    firestore: { rules: readFileSync(new URL('../firestore.rules', import.meta.url), 'utf8') },
  });
});

after(() => env.cleanup());

beforeEach(async () => {
  await env.clearFirestore();
  await env.withSecurityRulesDisabled(async (ctx) => {
    const db = ctx.firestore();
    await setDoc(doc(db, 'cities/paris'), { name: 'Paris', slug: 'paris' });
    await setDoc(doc(db, 'associations/ok'), { name: 'Visible', city_slug: 'paris', is_verified: true });
    await setDoc(doc(db, 'associations/ko'), { name: 'Cachée', city_slug: 'paris', is_verified: false });
  });
});

const anon = () => env.unauthenticatedContext().firestore();
const user = (uid = 'alice') => env.authenticatedContext(uid).firestore();

const validSuggestion = (uid) => ({
  name: 'Restos du Campus',
  city: 'Paris',
  frequency: 'weekly',
  uid,
  status: 'pending',
  submitted_at: serverTimestamp(),
});

/** Reproduit DataService.sendSuggestion. */
function submit(db, uid, overrides = {}, rateOverrides = {}) {
  const ref = doc(collection(db, 'suggestions'));
  const batch = writeBatch(db);
  batch.set(ref, { ...validSuggestion(uid), ...overrides });
  batch.set(doc(db, `rate_limits/${uid}`), {
    last_submitted_at: serverTimestamp(),
    last_suggestion_id: ref.id,
    ...rateOverrides,
  });
  return batch.commit();
}

describe('lecture publique', () => {
  test('tout le monde lit les villes', async () => {
    await assertSucceeds(getDocs(collection(anon(), 'cities')));
  });

  test('requête filtrée sur is_verified autorisée', async () => {
    const q = query(collection(anon(), 'associations'),
      where('city_slug', '==', 'paris'), where('is_verified', '==', true));
    const snap = await assertSucceeds(getDocs(q));
    if (snap.size !== 1) throw new Error(`attendu 1 association, reçu ${snap.size}`);
  });

  test('requête sans filtre is_verified refusée', async () => {
    await assertFails(getDocs(collection(anon(), 'associations')));
  });

  test('association non vérifiée illisible', async () => {
    await assertSucceeds(getDoc(doc(anon(), 'associations/ok')));
    await assertFails(getDoc(doc(anon(), 'associations/ko')));
  });

  test('aucune écriture client sur villes et associations', async () => {
    await assertFails(setDoc(doc(user(), 'cities/lyon'), { name: 'Lyon', slug: 'lyon' }));
    await assertFails(setDoc(doc(user(), 'associations/x'), { name: 'X', is_verified: true }));
  });
});

describe('suggestions', () => {
  test('utilisateur connecté : envoi valide accepté', async () => {
    await assertSucceeds(submit(user('alice'), 'alice'));
  });

  test('non connecté : refusé', async () => {
    await assertFails(submit(anon(), 'alice'));
  });

  test('une seconde suggestion dans les 2 minutes est refusée', async () => {
    const db = user('alice');
    await assertSucceeds(submit(db, 'alice'));
    await assertFails(submit(db, 'alice'));
  });

  test('accepté à nouveau après 2 minutes', async () => {
    await env.withSecurityRulesDisabled((ctx) => setDoc(doc(ctx.firestore(), 'rate_limits/alice'), {
      last_submitted_at: Timestamp.fromMillis(Date.now() - 3 * 60 * 1000),
      last_suggestion_id: 'ancienne',
    }));
    await assertSucceeds(submit(user('alice'), 'alice'));
  });

  test('deux suggestions dans un même lot : refusé', async () => {
    const db = user('alice');
    const a = doc(collection(db, 'suggestions'));
    const b = doc(collection(db, 'suggestions'));
    const batch = writeBatch(db);
    batch.set(a, validSuggestion('alice'));
    batch.set(b, validSuggestion('alice'));
    batch.set(doc(db, 'rate_limits/alice'), { last_submitted_at: serverTimestamp(), last_suggestion_id: a.id });
    await assertFails(batch.commit());
  });

  test('suggestion sans mise à jour du compteur : refusée', async () => {
    const db = user('alice');
    await assertFails(setDoc(doc(collection(db, 'suggestions')), validSuggestion('alice')));
  });

  test("usurper l'uid d'un autre : refusé", async () => {
    await assertFails(submit(user('alice'), 'bob'));
    await assertFails(submit(user('alice'), 'alice', { uid: 'bob' }));
  });

  test('statut forcé à approved : refusé', async () => {
    await assertFails(submit(user('alice'), 'alice', { status: 'approved' }));
  });

  test('champ inconnu : refusé', async () => {
    await assertFails(submit(user('alice'), 'alice', { is_verified: true }));
  });

  test('fréquence invalide : refusée', async () => {
    await assertFails(submit(user('alice'), 'alice', { frequency: 'daily' }));
  });

  test('nom vide ou trop long : refusé', async () => {
    await assertFails(submit(user('alice'), 'alice', { name: '   ' }));
    await assertFails(submit(user('alice'), 'alice', { name: 'x'.repeat(201) }));
  });

  test('description trop longue : refusée ; champs optionnels valides acceptés', async () => {
    await assertFails(submit(user('alice'), 'alice', { description: 'x'.repeat(801) }));
    await assertSucceeds(submit(user('bob'), 'bob', { address: '1 rue X', day: 'Mardi', time: '18h', description: 'ok' }));
  });

  test('date fournie par le client : refusée', async () => {
    await assertFails(submit(user('alice'), 'alice', { submitted_at: Timestamp.fromMillis(0) }));
  });

  test('personne ne relit les suggestions ni les compteurs', async () => {
    const db = user('alice');
    await assertSucceeds(submit(db, 'alice'));
    await assertFails(getDocs(collection(db, 'suggestions')));
    await assertFails(getDoc(doc(db, 'rate_limits/alice')));
  });
});
