// Scripts d'administration (seed, check-data) contre l'émulateur.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { initializeApp } from 'firebase-admin/app';
import { getFirestore } from 'firebase-admin/firestore';

const project = '--project=demo-foodcampus';
const run = (script, ...args) => {
  try {
    return { code: 0, out: execFileSync('node', [`scripts/${script}`, project, ...args], { encoding: 'utf8' }) };
  } catch (e) {
    return { code: e.status, out: `${e.stdout}${e.stderr}` };
  }
};

const db = getFirestore(initializeApp({ projectId: 'demo-foodcampus' }, 'scripts-test'));

test('seed crée les villes puis check-data valide la base', async () => {
  for (const c of ['cities', 'associations', 'suggestions']) {
    await db.recursiveDelete(db.collection(c));
  }

  const seed = run('seed.js', '--demo');
  assert.equal(seed.code, 0, seed.out);
  assert.equal((await db.collection('cities').get()).size, 14);
  assert.equal((await db.doc('cities/clermont-ferrand').get()).data().name, 'Clermont-Ferrand');

  // Idempotent.
  assert.equal(run('seed.js').code, 0);
  assert.equal((await db.collection('cities').get()).size, 14);

  const ok = run('check-data.js');
  assert.equal(ok.code, 0, ok.out);
  assert.match(ok.out, /Toutes les données sont conformes/);
});

test('check-data signale une saisie console incorrecte', async () => {
  await db.doc('associations/mauvaise').set({
    name: 'Mauvaise saisie',
    city_slug: 'bordeaux',
    city_name: 'Bordeaux',
    is_verified: 'true',
    image: 'http://non-securise.example/a.png',
  });

  const res = run('check-data.js');
  assert.equal(res.code, 1, res.out);
  assert.match(res.out, /associations\/mauvaise/);
  assert.match(res.out, /ne correspond à aucune ville/);
  assert.match(res.out, /« is_verified » doit être un booléen/);
  assert.match(res.out, /« image » doit commencer par https:\/\//);

  await db.doc('associations/mauvaise').delete();
});
