// Lecture et validation d'un fichier d'import (data/*.json), sans accès à la base.
import { readFileSync } from 'node:fs';
import { validate } from '../schema.js';

const stripPrivate = (obj) =>
  Object.fromEntries(Object.entries(obj).filter(([k]) => !k.startsWith('_')));

export function loadImportFile(path) {
  const raw = JSON.parse(readFileSync(path, 'utf8'));
  const city = raw.city ? stripPrivate(raw.city) : null;
  const associations = Object.entries(raw.associations ?? {})
    .map(([id, data]) => ({ id, data: stripPrivate(data) }));

  const errors = [];
  if (city) {
    for (const e of validate('cities', city.slug, city)) errors.push(`ville : ${e}`);
  }
  for (const { id, data } of associations) {
    if (!/^[a-z0-9-]{1,100}$/.test(id)) errors.push(`${id} : id invalide (a-z, 0-9, -)`);
    for (const e of validate('associations', id, data)) errors.push(`${id} : ${e}`);
    if (city && data.city_slug !== city.slug) errors.push(`${id} : city_slug ≠ ${city.slug}`);
    if (city && data.city_name !== city.name) errors.push(`${id} : city_name ≠ ${city.name}`);
  }
  return { city, associations, errors };
}
