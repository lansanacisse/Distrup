// Cohérence entre schema.js, firestore.rules et les modèles Dart.
// Ne nécessite pas l'émulateur.
import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { collections, FREQUENCIES, SUGGESTION_MIN_INTERVAL_MINUTES, validate } from './schema.js';
import { readFallbackCities } from './scripts/admin.js';

const read = (p) => readFileSync(new URL(p, import.meta.url), 'utf8');
const rules = read('../firestore.rules');
const suggestionDart = read('../lib/models/suggestion.dart');
const associationDart = read('../lib/models/association.dart');

const dartConst = (src, name) => {
  const m = src.match(new RegExp(`static const ${name} = (\\d+);`));
  assert.ok(m, `constante ${name} introuvable`);
  return Number(m[1]);
};

describe('suggestions : mêmes limites partout', () => {
  const fields = collections.suggestions.fields;
  const dartNames = {
    name: 'maxName', city: 'maxCity', address: 'maxAddress',
    day: 'maxDay', time: 'maxTime', description: 'maxDescription',
  };

  for (const [field, dartName] of Object.entries(dartNames)) {
    test(`${field} : schema = Dart = rules`, () => {
      const max = fields[field].max;
      assert.equal(dartConst(suggestionDart, dartName), max, 'lib/models/suggestion.dart');
      const fn = fields[field].required ? 'requiredString' : 'optionalString';
      assert.match(rules, new RegExp(`${fn}\\(request\\.resource\\.data, '${field}', ${max}\\)`),
        'firestore.rules');
    });
  }

  test('liste des champs autorisés identique dans les règles', () => {
    const m = rules.match(/match \/suggestions\/\{id\}[\s\S]*?hasOnly\(\[([\s\S]*?)\]\)/);
    const ruleFields = m[1].match(/'([a-z_]+)'/g).map((s) => s.slice(1, -1)).sort();
    assert.deepEqual(ruleFields, Object.keys(fields).sort());
  });

  test('fréquences identiques', () => {
    assert.match(rules, /frequency in \['weekly', 'monthly'\]/);
    assert.deepEqual(FREQUENCIES, ['weekly', 'monthly']);
    assert.match(suggestionDart, /frequencies = \['weekly', 'monthly'\]/);
    assert.match(associationDart, /frequencies = \['weekly', 'monthly'\]/);
  });

  test('délai entre deux envois identique', () => {
    assert.match(rules, new RegExp(`duration\\.value\\(${SUGGESTION_MIN_INTERVAL_MINUTES}, 'm'\\)`));
    assert.match(suggestionDart, new RegExp(`Duration\\(minutes: ${SUGGESTION_MIN_INTERVAL_MINUTES}\\)`));
  });
});

describe('associations : champs lus par l\'app = champs du schéma', () => {
  test('chaque champ lu dans association.dart existe dans le schéma', () => {
    const read = [...associationDart.matchAll(/data\['([a-z_]+)'\]/g)].map((m) => m[1]);
    const unknown = [...new Set(read)].filter((f) => !(f in collections.associations.fields));
    assert.deepEqual(unknown, []);
  });
});

describe('villes de secours', () => {
  test('conformes au schéma cities', () => {
    for (const c of readFallbackCities()) {
      assert.deepEqual(validate('cities', c.slug, c), [], c.slug);
    }
  });
});

describe('validate()', () => {
  test('détecte les erreurs typiques de saisie console', () => {
    const errors = validate('associations', 'x', {
      name: 'Asso', city_slug: 'paris', city_name: 'Paris',
      is_verified: 'true', latitude: '48', image: 'http://x', couleur: 'bleu',
    });
    assert.equal(errors.length, 4, errors.join('\n'));
  });

  test('accepte une association complète valide', () => {
    assert.deepEqual(validate('associations', 'x', {
      name: 'Asso', city_slug: 'paris', city_name: 'Paris', is_verified: true,
      frequency: 'monthly', latitude: 48.85, longitude: 2.35,
      image: 'https://cdn.example.org/a.png', website: 'http://example.org',
      products: ['Fruits'],
    }), []);
  });
});

describe('fichiers data/*.json', () => {
  test('tous conformes au schéma', async () => {
    const { readdirSync } = await import('node:fs');
    const { loadImportFile } = await import('./scripts/import-file.js');
    const dir = new URL('./data/', import.meta.url);
    for (const f of readdirSync(dir).filter((n) => n.endsWith('.json'))) {
      const { errors } = loadImportFile(new URL(f, dir));
      assert.deepEqual(errors, [], f);
    }
  });
});
