// Initialisation commune de l'Admin SDK pour les scripts.
//
// Cible :
//   - l'émulateur si FIRESTORE_EMULATOR_HOST est défini (ex. localhost:8080) ;
//   - sinon le projet passé avec --project=<id>, avec les identifiants
//     « Application Default Credentials » (gcloud auth application-default login)
//     ou GOOGLE_APPLICATION_CREDENTIALS (clé de compte de service, à ne
//     jamais versionner).
import { readFileSync } from 'node:fs';
import { initializeApp, applicationDefault } from 'firebase-admin/app';
import { getFirestore } from 'firebase-admin/firestore';

export function parseArgs(argv = process.argv.slice(2)) {
  const args = {};
  for (const a of argv) {
    const m = a.match(/^--([^=]+)(?:=(.*))?$/);
    if (m) args[m[1]] = m[2] ?? true;
  }
  return args;
}

export function connect(args) {
  const emulator = process.env.FIRESTORE_EMULATOR_HOST;
  const projectId = args.project || process.env.GCLOUD_PROJECT;
  if (!projectId) {
    console.error('Précisez le projet : --project=<id-du-projet-firebase>');
    process.exit(2);
  }
  initializeApp(emulator ? { projectId } : { projectId, credential: applicationDefault() });
  console.log(emulator
    ? `→ Émulateur ${emulator} (projet ${projectId})`
    : `→ Projet Firebase ${projectId}`);
  return getFirestore();
}

/** Lit la liste de secours des villes dans lib/constants/cities.dart. */
export function readFallbackCities() {
  const src = readFileSync(new URL('../../lib/constants/cities.dart', import.meta.url), 'utf8');
  const cities = [...src.matchAll(/City\(name:\s*'([^']+)',\s*slug:\s*'([^']+)'\)/g)]
    .map(([, name, slug]) => ({ name, slug }));
  if (cities.length === 0) throw new Error('Aucune ville trouvée dans cities.dart');
  return cities;
}
