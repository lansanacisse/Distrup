import assert from 'node:assert/strict';
import test from 'node:test';
import { addresses, refusal } from '../../scripts/refresh-directory.mjs';
import { directory } from '../../scripts/supabase-seed.mjs';

const published = directory.associations.filter((a) => a.status === 'published');
const copy = (associations) => ({ ...directory, associations });

test('la sauvegarde accepte un annuaire normal, même sans copie précédente', () => {
  assert.equal(refusal(copy(published), directory), undefined);
  assert.equal(refusal(copy(published)), undefined);
  assert.equal(refusal(copy(published.slice(1)), directory), undefined);
});

test('la sauvegarde refuse une réponse vide, tronquée ou non publiée', () => {
  assert.match(refusal({}, directory), /liste vide/);
  assert.match(refusal(copy([]), directory), /liste vide/);
  assert.match(refusal(copy(published.slice(0, 2)), directory), /2 fiches au lieu de/);
  assert.match(refusal(copy([...published, { ...published[0], status: 'draft' }]), directory), /fiche incomplète/);
  assert.match(refusal(copy([{ ...published[0], distributions: undefined }]), undefined), /fiche incomplète/);
});

test('la sauvegarde lit les adresses publiques du site', () => {
  assert.equal(addresses.length, 3);
  for (const address of addresses) {
    assert.doesNotThrow(() => new URL(address));
    assert.match(address, /^https:\/\/[a-z0-9]+\.supabase\.co\/rest\/v1\/\w+\?select=\S+&apikey=sb_publishable_/);
  }
});
