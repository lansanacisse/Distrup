// Connexion Firestore commune aux scripts d'administration.
//
// Cible :
//   - l'émulateur si FIRESTORE_EMULATOR_HOST est défini (ex. localhost:8080) ;
//   - sinon le projet passé avec --project=<id>, avec, par ordre de priorité :
//       1. GOOGLE_APPLICATION_CREDENTIALS (clé de compte de service, à ne
//          jamais versionner) ;
//       2. « Application Default Credentials » (gcloud auth application-default login) ;
//       3. la connexion Firebase CLI (`npx firebase login`), lue dans le
//          profil de l'utilisateur.
//
// Les scripts utilisent @google-cloud/firestore (le client sur lequel repose
// firebase-admin), qui accepte aussi des identifiants utilisateur.
import { existsSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { Firestore } from '@google-cloud/firestore';

export function parseArgs(argv = process.argv.slice(2)) {
  const args = {};
  for (const a of argv) {
    const m = a.match(/^--([^=]+)(?:=(.*))?$/);
    if (m) args[m[1]] = m[2] ?? true;
  }
  return args;
}

function adcPath() {
  return process.platform === 'win32'
    ? join(process.env.APPDATA ?? '', 'gcloud', 'application_default_credentials.json')
    : join(homedir(), '.config', 'gcloud', 'application_default_credentials.json');
}

/** Identifiants « authorized_user » issus de `firebase login`, ou null. */
function firebaseCliCredentials() {
  const store = join(homedir(), '.config', 'configstore', 'firebase-tools.json');
  if (!existsSync(store)) return null;
  const token = JSON.parse(readFileSync(store, 'utf8')).tokens?.refresh_token;
  if (!token) return null;
  // Client OAuth public de la CLI Firebase (défini par firebase-tools).
  const api = createRequire(import.meta.url)('firebase-tools/lib/api.js');
  return {
    type: 'authorized_user',
    client_id: api.clientId(),
    client_secret: api.clientSecret(),
    refresh_token: token,
  };
}

export function connect(args) {
  const emulator = process.env.FIRESTORE_EMULATOR_HOST;
  const projectId = args.project || process.env.GCLOUD_PROJECT;
  if (!projectId) {
    console.error('Précisez le projet : --project=<id-du-projet-firebase>');
    process.exit(2);
  }

  if (emulator) {
    console.log(`→ Émulateur ${emulator} (projet ${projectId})`);
    return new Firestore({ projectId });
  }

  if (process.env.GOOGLE_APPLICATION_CREDENTIALS || existsSync(adcPath())) {
    console.log(`→ Projet Firebase ${projectId} (Application Default Credentials)`);
    return new Firestore({ projectId });
  }

  const credentials = firebaseCliCredentials();
  if (!credentials) {
    console.error('Aucun identifiant : lancez `npx firebase login` (ou gcloud auth application-default login).');
    process.exit(2);
  }
  console.log(`→ Projet Firebase ${projectId} (connexion Firebase CLI)`);
  return new Firestore({ projectId, credentials });
}

/** Lit la liste de secours des villes dans lib/constants/cities.dart. */
export function readFallbackCities() {
  const src = readFileSync(new URL('../../lib/constants/cities.dart', import.meta.url), 'utf8');
  const cities = [...src.matchAll(/City\(name:\s*'([^']+)',\s*slug:\s*'([^']+)'\)/g)]
    .map(([, name, slug]) => ({ name, slug }));
  if (cities.length === 0) throw new Error('Aucune ville trouvée dans cities.dart');
  return cities;
}
