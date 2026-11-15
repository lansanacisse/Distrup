// Schéma de la base Firestore de foodCampus : source de vérité exécutable.
//
// Utilisé par :
//   - scripts/check-data.js : contrôle les documents saisis dans la console
//   - scripts/seed.js       : initialise les villes
//   - rules.test.js         : vérifie que firestore.rules applique ces limites
//   - schema.test.js        : vérifie la cohérence avec lib/models/*.dart
// Documentation lisible : schema.md

/**
 * Types de champs :
 *   string  : chaîne non vide après trim, `max` = longueur maximale
 *   enum    : une des valeurs de `values`
 *   number  : nombre, bornes `min` / `max` facultatives
 *   bool    : booléen
 *   strings : liste de chaînes
 *   url     : chaîne commençant par un des `schemes`
 *   timestamp : horodatage Firestore
 */
export const FREQUENCIES = ['weekly', 'monthly'];

export const SLUG_PATTERN = /^[a-z0-9]+(-[a-z0-9]+)*$/;

export const collections = {
  cities: {
    description: 'Villes couvertes. Identifiant du document = slug.',
    docId: 'slug',
    access: 'lecture publique ; écriture console/Admin SDK uniquement',
    fields: {
      name: { type: 'string', required: true, max: 120, doc: 'Nom affiché' },
      slug: { type: 'string', required: true, max: 60, pattern: SLUG_PATTERN,
              doc: 'Identique à l\'id du document' },
    },
  },

  associations: {
    description: 'Distributions alimentaires. N\'apparaissent que si is_verified == true.',
    docId: 'auto',
    access: 'lecture publique si is_verified ; écriture console/Admin SDK uniquement',
    fields: {
      name:        { type: 'string', required: true, max: 200 },
      city_slug:   { type: 'string', required: true, max: 60, ref: 'cities',
                     doc: 'Slug de la ville (cities/{slug})' },
      city_name:   { type: 'string', required: true, max: 120,
                     doc: 'Nom de la ville, dénormalisé pour l\'affichage' },
      is_verified: { type: 'bool', required: true,
                     doc: 'Publié dans l\'app uniquement si true' },
      frequency:   { type: 'enum', values: FREQUENCIES },
      description: { type: 'string', max: 2000 },
      address:     { type: 'string', max: 200 },
      zip_code:    { type: 'string', max: 10 },
      latitude:    { type: 'number', min: -90, max: 90 },
      longitude:   { type: 'number', min: -180, max: 180 },
      day_of_week: { type: 'string', max: 60, doc: 'Ex. « Mardi »' },
      time:        { type: 'string', max: 60, doc: 'Ex. « 18h - 20h »' },
      schedule:    { type: 'string', max: 200,
                     doc: 'Texte libre si ni jour ni heure (« 1er lundi du mois »)' },
      image:       { type: 'url', schemes: ['https://'], max: 2000 },
      website:     { type: 'url', schemes: ['https://', 'http://'], max: 2000 },
      products:    { type: 'strings', maxItems: 30, doc: 'Ex. ["Fruits", "Pâtes"]' },
    },
  },

  suggestions: {
    description: 'Formulaire « Suggérer » de l\'app. Création seule, modération dans la console.',
    docId: 'auto',
    access: 'création par un utilisateur connecté (anonyme), 1 toutes les 2 min ; aucune lecture',
    fields: {
      name:         { type: 'string', required: true, max: 200 },
      city:         { type: 'string', required: true, max: 120 },
      frequency:    { type: 'enum', required: true, values: FREQUENCIES },
      address:      { type: 'string', max: 200 },
      day:          { type: 'string', max: 60 },
      time:         { type: 'string', max: 60 },
      description:  { type: 'string', max: 800 },
      uid:          { type: 'string', required: true, max: 128,
                      doc: 'Uid Firebase Auth (anonyme) de l\'auteur' },
      status:       { type: 'enum', required: true, values: ['pending', 'approved', 'rejected'],
                      doc: 'Toujours « pending » à la création ; modifié par l\'admin' },
      submitted_at: { type: 'timestamp', required: true, doc: 'Heure serveur' },
    },
  },

  rate_limits: {
    description: 'Dernier envoi de suggestion par utilisateur (anti-abus).',
    docId: 'uid',
    access: 'écrit uniquement avec une suggestion, dans le même lot ; aucune lecture',
    fields: {
      last_submitted_at:  { type: 'timestamp', required: true },
      last_suggestion_id: { type: 'string', required: true, max: 64 },
    },
  },
};

/** Délai minimal entre deux suggestions d'un même utilisateur. */
export const SUGGESTION_MIN_INTERVAL_MINUTES = 2;

/**
 * Vérifie un document par rapport au schéma d'une collection.
 * @returns {string[]} liste d'erreurs lisibles (vide si conforme)
 */
export function validate(collection, id, data) {
  const spec = collections[collection];
  if (!spec) return [`collection inconnue : ${collection}`];
  const errors = [];

  for (const key of Object.keys(data)) {
    if (!(key in spec.fields)) errors.push(`champ inconnu « ${key} »`);
  }

  for (const [key, f] of Object.entries(spec.fields)) {
    const v = data[key];
    if (v === undefined || v === null) {
      if (f.required) errors.push(`champ obligatoire manquant « ${key} »`);
      continue;
    }
    const err = checkField(f, v);
    if (err) errors.push(`« ${key} » ${err}`);
  }

  if (spec.docId === 'slug' && data.slug !== undefined && data.slug !== id) {
    errors.push(`l'id du document (${id}) doit être égal au slug (${data.slug})`);
  }
  return errors;
}

function checkField(f, v) {
  switch (f.type) {
    case 'string':
      if (typeof v !== 'string') return `doit être un texte (reçu ${typeof v})`;
      if (v.trim() === '') return 'ne doit pas être vide';
      if (f.max && v.length > f.max) return `dépasse ${f.max} caractères`;
      if (f.pattern && !f.pattern.test(v)) return `format invalide (${f.pattern})`;
      return null;
    case 'enum':
      return f.values.includes(v) ? null : `doit valoir ${f.values.join(' ou ')}`;
    case 'number':
      if (typeof v !== 'number' || Number.isNaN(v)) return 'doit être un nombre';
      if (f.min !== undefined && v < f.min) return `doit être ≥ ${f.min}`;
      if (f.max !== undefined && v > f.max) return `doit être ≤ ${f.max}`;
      return null;
    case 'bool':
      return typeof v === 'boolean' ? null : 'doit être un booléen (true/false)';
    case 'strings':
      if (!Array.isArray(v) || v.some((x) => typeof x !== 'string')) return 'doit être une liste de textes';
      if (f.maxItems && v.length > f.maxItems) return `dépasse ${f.maxItems} éléments`;
      return null;
    case 'url':
      if (typeof v !== 'string') return 'doit être un texte';
      if (f.max && v.length > f.max) return `dépasse ${f.max} caractères`;
      return f.schemes.some((s) => v.toLowerCase().startsWith(s))
        ? null : `doit commencer par ${f.schemes.join(' ou ')}`;
    case 'timestamp':
      return typeof v?.toMillis === 'function' ? null : 'doit être un horodatage';
    default:
      return `type de schéma inconnu ${f.type}`;
  }
}
