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
  assert.equal((await db.collection('cities').get()).size, 15);
  assert.equal((await db.doc('cities/clermont-ferrand').get()).data().name, 'Clermont-Ferrand');

  // Idempotent.
  assert.equal(run('seed.js').code, 0);
  assert.equal((await db.collection('cities').get()).size, 15);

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

test('import : --dry-run valide sans écrire, puis import idempotent', async () => {
  await db.recursiveDelete(db.collection('associations'));

  const dry = run('import.js', '--file=data/nancy.json', '--dry-run');
  assert.equal(dry.code, 0, dry.out);
  assert.match(dry.out, /rien n'a été écrit/);
  assert.equal((await db.collection('associations').get()).size, 0);

  for (let i = 0; i < 2; i++) {
    const res = run('import.js', '--file=data/nancy.json');
    assert.equal(res.code, 0, res.out);
  }
  const docs = await db.collection('associations').get();
  assert.equal(docs.size, 7);
  assert.equal(docs.docs.filter((d) => d.data().is_verified === true).length, 5);
  const cop1 = (await db.doc('associations/nancy-cop1').get()).data();
  assert.equal(cop1.city_slug, 'nancy');
  assert.equal(cop1._sources, undefined, 'les clés _ ne doivent pas être importées');

  const check = run('check-data.js');
  assert.equal(check.code, 0, check.out);
});

test('import : un fichier invalide est refusé sans rien écrire', async () => {
  const { writeFileSync, mkdtempSync } = await import('node:fs');
  const { join } = await import('node:path');
  const { tmpdir } = await import('node:os');
  const file = join(mkdtempSync(join(tmpdir(), 'fc-')), 'bad.json');
  writeFileSync(file, JSON.stringify({
    city: { name: 'Nancy', slug: 'nancy' },
    associations: { 'nancy-bad': { name: 'X', city_slug: 'nancy', city_name: 'Nancy', is_verified: 'oui' } },
  }));
  const before = (await db.collection('associations').get()).size;
  const res = run('import.js', `--file=${file}`);
  assert.equal(res.code, 1, res.out);
  assert.match(res.out, /rien n'a été écrit/);
  assert.equal((await db.collection('associations').get()).size, before);
});
