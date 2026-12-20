// Copie l'annuaire publié dans Supabase vers un fichier :
//
//   node scripts/refresh-directory.mjs fixtures/annuaire.json
//
// Ne lit que ce qu'un visiteur voit déjà. Une réponse incomplète ou anormale
// est refusée, et le fichier reste alors tel quel.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = new URL('../', import.meta.url);
const code = readFileSync(new URL('apps/web/src/services/supabase.rs', root), 'utf8').replaceAll('\r\n', '\n');
const constant = (name) => {
  const value = code.match(new RegExp(`const ${name}: &str =\\s*"([^"]*)"`))?.[1];
  if (!value) throw new Error(`constante absente de supabase.rs : ${name}`);
  return value.replace(/\\\n\s*/g, '');
};

/** Les adresses exactes que le site demande à son ouverture. */
export const addresses = ['CITIES', 'CATEGORIES', 'ASSOCIATIONS']
  .map((name) => `${constant('URL')}/rest/v1${constant(name)}&apikey=${constant('KEY')}`);

/** Ce qui empêche de remplacer `old` par `next`, ou rien. */
export function refusal(next, old) {
  const lists = ['cities', 'categories', 'associations'];
  for (const key of lists) if (!Array.isArray(next[key]) || next[key].length === 0) return `liste vide : ${key}`;
  for (const a of next.associations) {
    if (a.status !== 'published' || !a.id || !a.slug || !a.name || !a.city?.slug || !Array.isArray(a.distributions))
      return `fiche incomplète : ${a.slug ?? a.id}`;
  }
  const before = old?.associations.filter((a) => a.status === 'published').length ?? 0;
  if (next.associations.length < before / 2) return `${next.associations.length} fiches au lieu de ${before}`;
}

async function get(address) {
  for (let attempt = 1; ; attempt++) {
    try {
      const response = await fetch(address, { signal: AbortSignal.timeout(20_000) });
      if (!response.ok) throw new Error(`réponse ${response.status}`);
      return await response.json();
    } catch (error) {
      if (attempt === 3) throw error;
      await new Promise((resolve) => setTimeout(resolve, 5_000 * attempt));
    }
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const file = process.argv[2];
  if (!file) throw new Error('indiquez le fichier à écrire');
  const old = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : undefined;
  const [cities, categories, associations] = await Promise.all(addresses.map(get));
  const next = { cities, categories, associations };
  const reason = refusal(next, old);
  if (reason) throw new Error(`copie refusée, ${reason}`);
  writeFileSync(file, `${JSON.stringify(next, null, 2)}\n`);
  console.log(`✔ ${file} : ${associations.length} fiches, ${cities.length} villes`);
}
