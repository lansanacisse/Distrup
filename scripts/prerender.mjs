// Prépare `apps/web/dist` pour un hébergement statique (GitHub Pages).
//
//   node scripts/prerender.mjs
//   node scripts/prerender.mjs --shell   (avec l'API : la CSP seulement)
//
// - une page HTML par adresse connue, avec son titre et sa description, pour
//   qu'un lien partagé ou un rechargement réponde 200 ;
// - `404.html`, qui démarre aussi l'application, pour toutes les autres ;
// - une politique de sécurité (CSP), que Pages ne permet pas d'envoyer en
//   en-tête HTTP.
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dist = join(root, 'apps/web/dist');
const shell = process.argv.includes('--shell');
const data = JSON.parse(readFileSync(join(root, 'fixtures/annuaire.json'), 'utf8'));

// Seule adresse extérieure que le site peut interroger.
const [supabase] = readFileSync(join(root, 'apps/web/src/services/supabase.rs'), 'utf8')
  .match(/https:\/\/[a-z0-9]+\.supabase\.co/);

const escape = (text) => text
  .replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');

const pages = [
  ['associations', 'Annuaire des associations', 'Colis, repas chauds, épiceries gratuites : filtrez selon votre ville et vos besoins.'],
  ['inscriptions', 'Mes inscriptions', 'Les distributions auxquelles vous êtes inscrit.'],
  ['favoris', 'Favoris', 'Vos associations, enregistrées dans ce navigateur uniquement.'],
  ['proposer', 'Proposer une association', 'Faites connaître une association qui aide les étudiants.'],
  ['signaler', 'Signaler une erreur', 'Un horaire a changé, un lieu a fermé ? Dites-le-nous.'],
  ['a-propos', 'À propos', 'Pourquoi Distrup existe et comment les informations sont vérifiées.'],
  ['aide', 'Aide', 'Les questions les plus fréquentes.'],
  ['reglages', 'Réglages', 'L\'aide et les informations sur Distrup.'],
  ['configuration', 'Configurer l\'application', 'Ville, langue et apparence.'],
  ['soutenir', 'Soutenir Distrup', 'Don, partage et autres façons d\'aider Distrup.'],
  ['mentions-legales', 'Mentions légales', 'Éditeur et hébergeur de Distrup.'],
  ['confidentialite', 'Confidentialité', 'Distrup n\'a ni compte visiteur, ni publicité, ni mesure d\'audience.'],
  ...['', '/associations', '/associations/nouvelle', '/villes', '/historique']
    .map((path) => [`admin${path}`, 'Administration', 'Administration de Distrup.']),
  ...data.associations.filter((a) => a.status === 'published')
    .map((a) => [`associations/${a.slug}`, a.name, `${a.distributions[0].title}, ${a.distributions[0].schedule}. ${a.city.name}.`]),
];

// Le navigateur calcule l'empreinte des scripts avec des fins de ligne Unix.
let template = readFileSync(join(dist, 'index.html'), 'utf8').replaceAll('\r\n', '\n');
if (template.includes('Content-Security-Policy')) {
  console.error('Déjà préparé : relancez `trunk build` avant ce script.');
  process.exit(2);
}

const hashes = [...template.matchAll(/<script[^>]*>([\s\S]*?)<\/script>/g)]
  .map(([, code]) => `'sha256-${createHash('sha256').update(code).digest('base64')}'`);
if (hashes.length === 0) throw new Error('script de démarrage introuvable dans index.html');
const csp = [
  "default-src 'self'",
  `script-src 'self' 'wasm-unsafe-eval' ${hashes.join(' ')}`,
  ...(shell ? [] : [`connect-src 'self' ${supabase}`]),
  "img-src 'self' data: https:",
  "object-src 'none'",
  "base-uri 'self'",
  "form-action 'self'",
].join('; ');
template = template.replace('<meta charset="utf-8" />', `$&
    <meta http-equiv="Content-Security-Policy" content="${csp}" />
    <meta name="referrer" content="strict-origin-when-cross-origin" />`);
if (shell) {
  writeFileSync(join(dist, 'index.html'), template);
  console.log('✔ politique de sécurité ajoutée');
  process.exit(0);
}
// L'annuaire se charge en même temps que l'application : mêmes adresses que
// dans supabase.rs, sinon le navigateur le demanderait deux fois.
const code = readFileSync(join(root, 'apps/web/src/services/supabase.rs'), 'utf8').replaceAll('\r\n', '\n');
const constant = (name) => {
  const value = code.match(new RegExp(`const ${name}: &str =\\s*"([^"]*)"`))?.[1];
  if (!value) throw new Error(`constante absente de supabase.rs : ${name}`);
  return value.replace(/\\\n\s*/g, '');
};
const preloads = ['CITIES', 'CATEGORIES', 'ASSOCIATIONS']
  .map((name) => `${supabase}/rest/v1${constant(name)}&apikey=${constant('KEY')}`)
  .map((href) => `<link rel="preload" as="fetch" crossorigin href="${escape(href)}" />`)
  .join('\n    ');
// Pas d'indexation tant que l'annuaire est incomplet.
template = template.replace('<meta charset="utf-8" />', `$&
    <meta name="robots" content="noindex" />
    ${preloads}`);

const replace = (html, pattern, value) => {
  if (!pattern.test(html)) throw new Error(`motif absent de index.html : ${pattern}`);
  return html.replace(pattern, () => value);
};
// Ailleurs que sur l'accueil, la page s'ouvre sur son titre seul.
const shellOf = (title) => `<div id="chargement" aria-hidden="true">
      <div class="max-md:hidden md:min-h-19"></div>
      <div class="wrap pt-6 pb-5 md:pt-14 md:pb-8">${title ? `<p class="text-4xl leading-none md:text-7xl">${escape(title)}</p>` : ''}</div>
      <div class="fixed inset-x-0 bottom-0 h-[4.375rem] bg-plum md:hidden"></div>
    </div>
    <noscript>`;
const render = (title, description, heading = title) => replace(
  replace(replace(template, /<div id="chargement"[\s\S]*?<noscript>/, shellOf(heading)), /<title>[^<]*<\/title>/, `<title>${escape(title)} | Distrup</title>`),
  /<meta name="description" content="[^"]*" \/>/,
  `<meta name="description" content="${escape(description)}" />`,
);

for (const [path, title, description] of pages) {
  mkdirSync(join(dist, path), { recursive: true });
  const heading = { associations: 'Annuaire', aide: 'Aide et FAQ' }[path] ?? title;
  // Une fiche et l'administration ont leur propre disposition : pas de titre.
  const bare = path.startsWith('associations/') || path.startsWith('admin');
  writeFileSync(join(dist, path, 'index.html'), render(title, description, bare ? '' : heading));
}
writeFileSync(join(dist, '404.html'), render('Page introuvable', 'Cette page n\'existe pas.', ''));
writeFileSync(join(dist, 'index.html'), template);
writeFileSync(join(dist, '.nojekyll'), '');
console.log(`✔ ${pages.length + 2} pages dans ${dist}`);
