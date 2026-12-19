// Importe des associations (et leur ville) depuis un fichier JSON de data/.
//
//   node scripts/import.js --file=data/nancy.json --project=<id> --dry-run
//   node scripts/import.js --file=data/nancy.json --project=<id>
//
// Format du fichier :
//   { "city": { "name", "slug" },
//     "associations": { "<id-du-document>": { ...champs du schéma } } }
// Les clés commençant par « _ » (sources, notes) ne sont pas importées.
// Chaque fiche est validée avec schema.js : en cas d'erreur, rien n'est écrit.
// Idempotent : un document existant avec le même id est remplacé.
import { connect, parseArgs } from './admin.js';
import { loadImportFile } from './import-file.js';

const args = parseArgs();
if (!args.file) {
  console.error('Précisez le fichier : --file=data/<ville>.json');
  process.exit(2);
}

const { city, associations, errors } = loadImportFile(args.file);
if (errors.length) {
  console.error('✘ Fichier invalide, rien n\'a été écrit :');
  for (const e of errors) console.error(`    - ${e}`);
  process.exit(1);
}

const db = connect(args);

if (!city) {
  const slugs = [...new Set(associations.map((a) => a.data.city_slug))];
  for (const slug of slugs) {
    if (!(await db.doc(`cities/${slug}`).get()).exists) {
      console.error(`✘ La ville « ${slug} » n'existe pas : ajoutez "city" au fichier.`);
      process.exit(1);
    }
  }
}

console.log(`${city ? `Ville : ${city.name} (${city.slug})\n` : ''}Associations :`);
for (const { id, data } of associations) {
  console.log(`  ${data.is_verified ? '● publiée    ' : '○ non publiée'}  ${id}  —  ${data.name}`);
}

if (args['dry-run']) {
  console.log('\n(--dry-run) Fichier valide, rien n\'a été écrit.');
  process.exit(0);
}

const batch = db.batch();
if (city) batch.set(db.doc(`cities/${city.slug}`), city, { merge: true });
for (const { id, data } of associations) batch.set(db.doc(`associations/${id}`), data);
await batch.commit();
console.log(`\n✔ ${associations.length} association(s) importée(s)` +
  ` (${associations.filter((a) => a.data.is_verified).length} publiée(s)).`);
