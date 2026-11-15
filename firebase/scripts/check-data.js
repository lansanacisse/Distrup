// Contrôle les données saisies dans la console Firebase par rapport au
// schéma (schema.js). Lecture seule : ne modifie rien.
//
//   node scripts/check-data.js --project=<id>
//
// Code de sortie 1 si au moins un document est non conforme.
import { connect, parseArgs } from './admin.js';
import { collections, validate } from '../schema.js';

const db = connect(parseArgs());
let problems = 0;

const report = (path, errors) => {
  if (!errors.length) return;
  problems += errors.length;
  console.log(`✘ ${path}`);
  for (const e of errors) console.log(`    - ${e}`);
};

const cities = new Map();
for (const doc of (await db.collection('cities').get()).docs) {
  cities.set(doc.id, doc.data());
  report(`cities/${doc.id}`, validate('cities', doc.id, doc.data()));
}

const assocs = await db.collection('associations').get();
for (const doc of assocs.docs) {
  const data = doc.data();
  const errors = validate('associations', doc.id, data);
  const city = cities.get(data.city_slug);
  if (data.city_slug && !city) {
    errors.push(`city_slug « ${data.city_slug} » ne correspond à aucune ville`);
  } else if (city && data.city_name && city.name !== data.city_name) {
    errors.push(`city_name « ${data.city_name} » ≠ nom de la ville « ${city.name} »`);
  }
  report(`associations/${doc.id}`, errors);
}

const pending = await db.collection('suggestions').where('status', '==', 'pending').count().get();

console.log('');
console.log(`Villes : ${cities.size} · Associations : ${assocs.size} ` +
  `(${assocs.docs.filter((d) => d.data().is_verified === true).length} publiées) · ` +
  `Suggestions en attente : ${pending.data().count}`);
console.log(`Collections connues : ${Object.keys(collections).join(', ')}`);

if (problems) {
  console.log(`\n${problems} problème(s) détecté(s).`);
  process.exit(1);
}
console.log('\n✔ Toutes les données sont conformes au schéma.');
