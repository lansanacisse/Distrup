// Exporte Firestore dans un fichier JSON pour la migration vers PostgreSQL.
// Lecture seule : ne modifie rien dans Firebase.
//
//   node scripts/export.js --project=<id> --out=../../../exports/firestore.json
//
// `rate_limits` (anti-abus) et `uid` (identifiant anonyme des auteurs de
// suggestions) ne sont pas exportés : le nouveau système n'en a pas besoin.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { connect, parseArgs } from './admin.js';

const args = parseArgs();
if (typeof args.out !== 'string') {
  console.error('Précisez le fichier de sortie : --out=../../../exports/firestore.json');
  process.exit(2);
}

/** Horodatages Firestore en ISO 8601, sans l'identifiant de l'auteur. */
const plain = (data) => Object.fromEntries(
  Object.entries(data)
    .filter(([key]) => key !== 'uid')
    .map(([key, value]) => [
      key,
      typeof value?.toDate === 'function' ? value.toDate().toISOString() : value,
    ]),
);

const db = connect(args);
const data = { exported_at: new Date().toISOString() };
for (const name of ['cities', 'associations', 'suggestions']) {
  const snap = await db.collection(name).get();
  data[name] = Object.fromEntries(snap.docs.map((d) => [d.id, plain(d.data())]));
}

mkdirSync(dirname(args.out), { recursive: true });
// « wx » : refuse d'écraser un export existant.
writeFileSync(args.out, `${JSON.stringify(data, null, 2)}\n`, { flag: 'wx' });
console.log(`✔ ${args.out} : ${Object.keys(data.cities).length} ville(s), ` +
  `${Object.keys(data.associations).length} association(s), ` +
  `${Object.keys(data.suggestions).length} suggestion(s).`);
