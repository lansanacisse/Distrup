// Écrit supabase/seed.sql : l'annuaire publié (fixtures/annuaire.json) avec
// les mêmes identifiants, pour que les favoris des visiteurs restent valables.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const path = (name) => fileURLToPath(new URL(`../${name}`, import.meta.url));
export const directory = JSON.parse(readFileSync(path('fixtures/annuaire.json'), 'utf8'));

const text = (value) => (value == null ? 'NULL' : `'${String(value).replaceAll("'", "''")}'`);
const list = (values) => `ARRAY[${values.map(text).join(', ')}]::text[]`;
const rows = (items, row) => items.map((item) => `    (${row(item)})`).join(',\n');

function association(a) {
  const { id, city, categories, _sources, updated_at, ...fields } = a;
  const input = {
    ...fields,
    city_id: city.id,
    category_ids: categories.map((c) => c.id),
    distributions: a.distributions.map(({ id, ...d }) => d),
    collection_points: a.collection_points.map(({ id, ...p }) => p),
  };
  return `SELECT public.save_association('${id}', ${text(JSON.stringify(input, null, 1))}::jsonb);`;
}

export const seed = `-- Produit par scripts/supabase-seed.mjs, ne pas modifier à la main.
-- À exécuter une fois, après schema.sql.
BEGIN;

INSERT INTO public.cities (id, name, slug, postal_codes, region) VALUES
${rows(directory.cities, (c) => [text(c.id), text(c.name), text(c.slug), list(c.postal_codes), text(c.region)].join(', '))};

INSERT INTO public.association_categories (id, name, slug) VALUES
${rows(directory.categories, (c) => [text(c.id), text(c.name), text(c.slug)].join(', '))};

${directory.associations.map(association).join('\n\n')}

COMMIT;
`;

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  writeFileSync(path('supabase/seed.sql'), seed);
  console.log(`✔ supabase/seed.sql : ${directory.associations.length} fiches`);
}
