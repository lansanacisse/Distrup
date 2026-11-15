// Initialise la base : crée les villes de lib/constants/cities.dart.
// Idempotent : une ville existante est mise à jour, rien n'est supprimé.
//
//   node scripts/seed.js --project=<id>           # villes
//   node scripts/seed.js --project=<id> --demo    # + une association de démo
//                                                 #   (émulateur uniquement)
import { connect, parseArgs, readFallbackCities } from './admin.js';
import { validate } from '../schema.js';

const args = parseArgs();
const db = connect(args);

const batch = db.batch();
const cities = readFallbackCities();
for (const city of cities) {
  const errors = validate('cities', city.slug, city);
  if (errors.length) throw new Error(`Ville ${city.slug} invalide : ${errors.join(', ')}`);
  batch.set(db.collection('cities').doc(city.slug), city, { merge: true });
}

if (args.demo) {
  if (!process.env.FIRESTORE_EMULATOR_HOST) {
    console.error('--demo est réservé à l\'émulateur.');
    process.exit(2);
  }
  const demo = {
    name: 'Épicerie solidaire (démo)',
    city_slug: 'paris',
    city_name: 'Paris',
    is_verified: true,
    frequency: 'weekly',
    day_of_week: 'Mardi',
    time: '18h - 20h',
    address: '1 rue de la Démo',
    zip_code: '75005',
    description: 'Association fictive pour tester l\'application.',
    products: ['Fruits', 'Légumes', 'Pâtes'],
  };
  const errors = validate('associations', 'demo', demo);
  if (errors.length) throw new Error(`Démo invalide : ${errors.join(', ')}`);
  batch.set(db.collection('associations').doc('demo'), demo);
}

await batch.commit();
console.log(`✔ ${cities.length} villes écrites${args.demo ? ' + 1 association de démo' : ''}.`);
