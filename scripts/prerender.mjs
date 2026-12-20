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
  ...['', '/associations', '/associations/nouvelle', '/villes', '/suggestions', '/signalements', '/historique']
    .map((path) => [`admin${path}`, 'Administration', 'Aperçu de l\'administration de Distrup.']),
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
// Pas d'indexation tant que l'annuaire est incomplet et sans envoi de signalements.
template = template.replace('<meta charset="utf-8" />', '$&\n    <meta name="robots" content="noindex" />');

const replace = (html, pattern, value) => {
  if (!pattern.test(html)) throw new Error(`motif absent de index.html : ${pattern}`);
  return html.replace(pattern, () => value);
};
const render = (title, description) => replace(
  replace(template, /<title>[^<]*<\/title>/, `<title>${escape(title)} | Distrup</title>`),
  /<meta name="description" content="[^"]*" \/>/,
  `<meta name="description" content="${escape(description)}" />`,
);

for (const [path, title, description] of pages) {
  mkdirSync(join(dist, path), { recursive: true });
  writeFileSync(join(dist, path, 'index.html'), render(title, description));
}
writeFileSync(join(dist, '404.html'), render('Page introuvable', 'Cette page n\'existe pas.'));
writeFileSync(join(dist, 'index.html'), template);
writeFileSync(join(dist, '.nojekyll'), '');
console.log(`✔ ${pages.length + 2} pages dans ${dist}`);
