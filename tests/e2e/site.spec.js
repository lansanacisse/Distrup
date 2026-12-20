// Parcours du site statique, tel qu'il est publié, avec l'annuaire réel.
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test as base } from '@playwright/test';
import { ACCOUNT, ADDRESS, mockSupabase, signIn } from './supabase.js';

const directory = JSON.parse(readFileSync(new URL('../../fixtures/annuaire.json', import.meta.url), 'utf8'));

// Toute erreur JavaScript, WebAssembly ou CSP fait échouer le test. Les tuiles
// de carte sont remplacées : les tests ne dépendent pas d'Internet.
const test = base.extend({
  db: [async ({ page }, use) => use(await mockSupabase(page)), { auto: true }],
  page: async ({ page }, use) => {
    const errors = [];
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('console', (message) => {
      const refused = message.text().startsWith('Failed to load resource')
        && (message.text().includes('status of 404') || message.location().url.startsWith(ADDRESS));
      if (message.type() === 'error' && !refused) errors.push(message.text());
    });
    await page.route('https://tile.openstreetmap.org/**', (route) => route.fulfill({
      contentType: 'image/svg+xml', body: '<svg xmlns="http://www.w3.org/2000/svg"/>',
    }));
    await use(page);
    expect(errors).toEqual([]);
  },
});

const pages = [
  ['', 'tout près de votre campus'],
  ['associations', 'Annuaire'],
  ['associations/cop1-nancy', 'Cop1 Nancy'],
  ['associations/restos-du-coeur-nancy-patton', 'Nancy Patton'],
  ['favoris', 'Favoris'],
  ['inscriptions', 'Mes inscriptions'],
  ['proposer', 'Proposer une association'],
  ['signaler', 'Signaler une erreur'],
  ['a-propos', 'À propos'],
  ['aide', 'Aide'],
  ['reglages', 'Réglages'],
  ['confidentialite', 'Confidentialité'],
  ['mentions-legales', 'Mentions légales'],
  ['soutenir', 'Soutenir Distrup'],
  ['configuration', 'Configurer l\'application'],
  ['admin', 'Tableau de bord'],
  ['admin/associations', 'Associations'],
  ['admin/associations/nouvelle', 'Nouvelle association'],
  ['admin/villes', 'Villes'],
  ['admin/historique', 'Historique'],
];

for (const [path, title] of pages) {
  test(`/${path} : s'ouvre en direct, sans débordement ni défaut d'accessibilité`, async ({ page }) => {
    if (path.startsWith('admin')) await signIn(page);
    const response = await page.goto(path);
    expect(response.status()).toBe(200);
    await expect(page.getByRole('heading', { level: 1 })).toContainText(title);
    await expect(page.getByText('Chargement…')).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa']).analyze();
    expect(violations.map((v) => `${v.id} : ${v.nodes.map((n) => n.html).join(' ')}`)).toEqual([]);
  });
}

test('une adresse inconnue répond 404 avec une page utile', async ({ page }) => {
  const response = await page.goto('nulle/part');
  expect(response.status()).toBe(404);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Cette page n\'existe pas');
  await page.goto('associations/inconnue');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Page introuvable');
});

test('onglets en bas sur téléphone, menu en haut sur ordinateur, puis retour', async ({ page, isMobile }) => {
  await page.goto('');
  await page.evaluate(() => { window.garde = true; });
  const tabs = page.getByRole('navigation', { name: 'Onglets' });
  const menu = page.getByRole('navigation', { name: 'Navigation principale' });
  await expect(isMobile ? menu : tabs).toBeHidden();
  const nav = isMobile ? tabs : menu;
  if (isMobile) {
    await expect(nav.getByRole('link')).toHaveText(['Accueil', 'Annuaire', 'Inscriptions', 'Favoris', 'Réglages']);
    await expect(nav.getByRole('link', { name: 'Accueil' })).toHaveAttribute('aria-current', 'page');
  }
  await nav.getByRole('link', { name: 'Annuaire' }).click();
  await expect(page).toHaveURL(/\/Distrup\/associations$/);
  await expect(page).toHaveTitle('Annuaire des associations | Distrup');
  await expect(nav.locator('[aria-current]')).toHaveText('Annuaire');
  if (isMobile) await expect(tabs).toBeInViewport({ ratio: 1 });
  await page.getByRole('main').getByRole('link', { name: 'Cop1 Nancy' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Cop1 Nancy');
  await page.goBack();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Annuaire');
  expect(await page.evaluate(() => window.garde)).toBe(true);
});

test('le nom du site ne paraît que sur l\'accueil, sans soulignement ni ligne', async ({ page, isMobile }) => {
  const logo = page.getByRole('link', { name: 'Distrup, accueil' });
  await page.goto('');
  await expect(logo).toBeVisible();
  await expect(page.getByRole('banner').getByRole('link', { name: /Proposer/ })).toHaveCount(0);
  for (const path of ['associations', 'inscriptions', 'favoris', 'reglages', 'aide', 'confidentialite', 'associations/cop1-brest']) {
    await page.goto(path);
    const title = page.getByRole('heading', { level: 1 });
    await expect(title).toBeVisible();
    await expect(logo).toBeHidden();
    if (isMobile) expect((await title.boundingBox()).y, path).toBeLessThan(120);
    const drawn = await page.locator('main a, main button, main li, main ul').evaluateAll((all) => all.filter((e) => {
      if (e.closest('.leaflet-container')) return false;
      const style = getComputedStyle(e);
      const line = parseFloat(style.borderTopWidth) + parseFloat(style.borderBottomWidth) > 0 && parseFloat(style.borderLeftWidth) === 0;
      return style.textDecorationLine.includes('underline') || line;
    }).map((e) => e.outerHTML.slice(0, 120)));
    expect(drawn, path).toEqual([]);
  }
});

test('réglages : pages secondaires sur téléphone, sans doublon', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'Sur ordinateur, ces pages sont dans le pied de page.');
  await page.goto('');
  await expect(page.getByRole('contentinfo')).toBeHidden();
  for (const path of ['associations', 'inscriptions', 'favoris']) {
    await expect(page.getByRole('main').locator(`a[href="/Distrup/${path}"]`)).toHaveCount(0);
  }
  const tab = page.getByRole('navigation', { name: 'Onglets' }).getByRole('link', { name: 'Réglages' });
  for (const name of ['Configurer l\'application', 'Aide', 'Signaler une erreur', 'Confidentialité', 'Mentions légales', 'Soutien et dons', 'À propos']) {
    await tab.click();
    await page.getByRole('main').getByRole('link', { name }).click();
    await expect(page).not.toHaveURL(/reglages/);
    await expect(tab).toHaveAttribute('aria-current', 'page');
  }
  await tab.click();
  await expect(page.getByRole('link', { name: 'Administration' })).toBeVisible();
});

test('recherche dans l\'annuaire seulement, par nom ou code postal', async ({ page }) => {
  for (const path of ['', 'favoris', 'reglages']) {
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.getByRole('searchbox')).toHaveCount(0);
  }
  await page.goto('associations');
  const search = page.getByRole('searchbox');
  await search.fill('convives');
  await expect(page).toHaveURL(/associations\?q=convives$/);
  await expect(page.getByRole('article')).toHaveCount(1);
  await search.fill('54500');
  await expect(page).toHaveURL(/associations\?city=nancy$/);
  await expect(page.getByLabel('Ville', { exact: true })).toHaveValue('nancy');
  await expect(search).toHaveValue('');
});

test('la ville se change dans la configuration, pas sur l\'accueil', async ({ page }) => {
  // Ville retenue lors d'une visite précédente, encore sans association.
  await page.goto('');
  await page.evaluate(() => localStorage.setItem('distrup.city', JSON.stringify(['paris', 'Paris'])));
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Prochaines distributions à Paris' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Changer de ville' })).toHaveCount(0);
  await page.goto('configuration');
  // Ville sans distribution : rien n'est présélectionné.
  await expect(page.getByLabel('Ville')).toHaveValue('');
  await page.getByLabel('Ville').selectOption('Nancy');
  await page.goto('');
  await expect(page.getByRole('heading', { name: 'Prochaines distributions à Nancy' })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Prochaines distributions à Nancy' })).toBeVisible();
  await page.goto('reglages');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Réglages');
  await expect(page.getByRole('combobox')).toHaveCount(0);
});

test('distributions de la ville : l\'essentiel, dans l\'ordre des dates', async ({ page }) => {
  // Jeudi 17 décembre 2026 au matin.
  await page.clock.setFixedTime(new Date('2026-12-17T10:00:00+01:00'));
  await page.goto('');
  await expect(page.getByRole('heading', { name: 'Où êtes-vous ?' })).toBeVisible();
  await page.getByRole('button', { name: 'Nancy', exact: true }).click();
  const rows = page.getByRole('region', { name: 'Prochaines distributions à Nancy' }).getByRole('listitem');
  await expect(rows).toHaveText([
    /^Restos du Cœur, Nancy PattonOuvert maintenant, 8h30 - 12h, 13h30 - 18h/,
    /^Restos du Cœur, Nancy M.*Ouvert maintenant, 9h - 12h/,
    /^Restos du Cœur, Nancy M.*Ouvert maintenant, 9h - 12h/,
    /^ConvivesAujourd'hui, 18h30 - 20h30/,
    /^Restos du Cœur, Vandœuvre AiguillettesDemain, 15h - 19h/,
    /^Secours populaire, NancyMardi 22 décembre, 17h - 19h30/,
    // Seulement le nom, la date, les conditions et l'inscription.
    'Cop1 NancyUn samedi sur deux, 11h - 13h, reprise en janvier 2027Inscription en ligne. Carte étudiante ou certificat de scolarité. Apportez un sac.M\'inscrire',
  ]);
  // Sans inscription, le bouton mène à l'association.
  await expect(rows.nth(3).getByRole('link')).toHaveText(['Convives', 'Contacter']);
  await expect(rows.nth(3).getByRole('link', { name: /^Contacter/ })).toHaveAttribute('href', 'tel:0354511693');
  await expect(rows.nth(5).getByRole('link', { name: /^Contacter/ })).toHaveAttribute('href', /^mailto:/);
  await expect(rows.nth(0).getByRole('link', { name: /^M'inscrire/ })).toHaveAttribute('href', /^https:\/\/ad54\.restosducoeur\.org\//);
});

test('inscription chez l\'association, confirmée au retour', async ({ page, context }) => {
  await context.route('https://linktr.ee/**', (route) => route.fulfill({ contentType: 'text/html', body: 'Cop1' }));
  await page.goto('');
  await page.getByRole('button', { name: 'Nancy', exact: true }).click();
  const row = page.getByRole('main').getByRole('listitem').filter({ hasText: 'Cop1 Nancy' });
  const signUp = row.getByRole('link', { name: /^M'inscrire/ });
  const open = async () => {
    const [other] = await Promise.all([context.waitForEvent('page'), signUp.click()]);
    await expect(other).toHaveURL('https://linktr.ee/cop1nancy');
    await other.close();
  };
  await open();
  // Rien n'est inscrit tant que la personne n'a pas confirmé, même après un rechargement.
  await page.goto('inscriptions');
  await expect(page.getByText('Aucune inscription')).toBeVisible();
  await page.goto('');
  await expect(row.getByText('Votre inscription est faite ?')).toBeVisible();
  const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa']).analyze();
  expect(violations.map((v) => v.id)).toEqual([]);
  await row.getByRole('button', { name: 'Pas encore' }).click();
  await expect(row.getByText('Votre inscription est faite ?')).toHaveCount(0);

  await open();
  await row.getByRole('button', { name: 'Oui' }).click();
  await expect(row.getByText('Inscription faite')).toBeVisible();
  await page.goto('inscriptions');
  await expect(row).toBeVisible();
  await row.getByRole('button', { name: /^Retirer/ }).click();
  await expect(page.getByText('Aucune inscription')).toBeVisible();
});

test('avant l\'application, la page montre déjà son titre', async ({ page }) => {
  await page.route('**/*.wasm', () => {}); // Reste en attente.
  for (const [path, title] of [['', 'Un repas, un colis, tout près de votre campus'], ['associations', 'Annuaire'], ['favoris', 'Favoris']]) {
    await page.goto(path, { waitUntil: 'commit' });
    await expect(page.locator('#chargement').getByText(title)).toBeVisible();
  }
  // Dans une autre langue, pas d'éclair de français.
  await page.evaluate(() => localStorage.setItem('distrup.lang', '"en"'));
  await page.goto('favoris', { waitUntil: 'commit' });
  await expect(page.locator('#chargement').getByText('Favoris')).toBeHidden();
});

test('une page laissée ouverte change de jour toute seule', async ({ page }) => {
  // Dimanche 20 décembre 2026, peu avant minuit.
  await page.clock.install({ time: new Date('2026-12-20T23:58:00+01:00') });
  await page.goto('');
  await page.getByRole('button', { name: 'Nancy', exact: true }).click();
  const patton = page.getByRole('main').getByRole('listitem').filter({ hasText: 'Nancy Patton' });
  await expect(patton).toContainText('Demain, 8h30 - 12h');
  await page.clock.runFor('05:00');
  await expect(patton).toContainText('Aujourd\'hui, 8h30 - 12h');
  await page.clock.runFor('09:00:00');
  await expect(patton).toContainText('Ouvert maintenant, 8h30 - 12h');
  // Une fiche ouverte suit aussi.
  await patton.getByRole('link', { name: 'Restos du Cœur, Nancy Patton', exact: true }).click();
  await expect(page.getByText('Prochaine : aujourd\'hui')).toBeVisible();
  await page.clock.runFor('10:00:00');
  await expect(page.getByText('Prochaine : demain')).toBeVisible();
});

test('aucune distribution annoncée un jour férié', async ({ page }) => {
  await page.clock.setFixedTime(new Date('2026-12-24T21:00:00+01:00'));
  await page.goto('');
  await page.getByRole('button', { name: 'Nancy', exact: true }).click();
  await page.getByRole('main').getByRole('link', { name: 'Convives', exact: true }).click();
  await expect(page.getByText('Prochaine : lundi 28 décembre')).toBeVisible();
  // Deux vendredis fériés de suite : la date d'après, et non le rythme habituel.
  await page.goto('associations/restos-du-coeur-brest');
  await expect(page.getByText('Prochaine : vendredi 8 janvier')).toBeVisible();
});

test('les anciennes fiches fictives disparaissent des favoris et des inscriptions', async ({ page }) => {
  await page.addInitScript(() => {
    const id = '378152b2-d7da-4c3c-a7a1-b6523f1671e3';
    localStorage.setItem('distrup.favorites', JSON.stringify([id]));
    localStorage.setItem('distrup.registered', JSON.stringify([{ association: id, distribution: 'Panier de saison' }]));
  });
  await page.goto('favoris');
  await expect(page.getByText('Aucun favori')).toBeVisible();
  for (const link of await page.getByRole('link', { name: /^(Favoris|Inscriptions|Mes inscriptions)/ }).all()) {
    await expect(link).not.toContainText('1');
  }
  await page.goto('inscriptions');
  await expect(page.getByText('Aucune inscription')).toBeVisible();
});

test('filtres, partage par adresse, état vide', async ({ page }) => {
  await page.goto('associations');
  await expect(page.getByRole('status')).toHaveText('18 associations');
  await expect(page.getByText(/fictive/i)).toHaveCount(0);

  // Quatre filtres visibles d'emblée, sans défilement, dans cet ordre.
  const filters = page.getByRole('search').getByRole('combobox');
  await expect(filters).toHaveCount(4);
  expect(await filters.evaluateAll((all) => all.map((f) => f.id))).toEqual(['ville', 'aide', 'frequence', 'categorie']);
  for (const filter of await filters.all()) await expect(filter).toBeInViewport({ ratio: 1 });
  await expect(filters.first().getByRole('option')).toHaveText(['Toutes', 'Brest', 'Lyon', 'Nancy', 'Toulouse']);

  await page.getByLabel('Ville', { exact: true }).selectOption('Nancy');
  await expect(page).toHaveURL(/city=nancy/);
  await page.getByLabel('Type d\'aide').selectOption('Repas chaud');
  await expect(page).toHaveURL(/city=nancy/);
  await expect(page.getByRole('article')).toHaveCount(1);
  await page.reload();
  await expect(page.getByLabel('Ville', { exact: true })).toHaveValue('nancy');
  await expect(page.getByRole('article')).toHaveCount(1);

  await page.getByLabel('Nom ou mot-clé').fill('zzz');
  await expect(page.getByText('Aucun résultat')).toBeVisible();
  await page.getByRole('button', { name: 'Effacer les filtres' }).click();
  await expect(page.getByRole('status')).toHaveText('18 associations');
  await expect(page.getByLabel('Nom ou mot-clé')).toHaveValue('');
  await expect(page.getByLabel('Ville', { exact: true })).toHaveValue('');
});

test('les fiches fictives ne sont plus publiées', async ({ page }) => {
  expect((await page.goto('associations/le-panier-lorrain')).status()).toBe(404);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Page introuvable');
});

test('favoris : ajout, persistance, retrait', async ({ page }) => {
  await page.goto('favoris');
  await expect(page.getByText('Aucun favori')).toBeVisible();
  await page.goto('associations/cop1-nancy');
  await page.getByRole('button', { name: 'Ajouter aux favoris' }).click();
  await expect(page.getByRole('button', { name: 'Dans vos favoris' })).toBeVisible();
  await page.goto('favoris');
  await expect(page.getByRole('article')).toHaveCount(1);
  await page.reload();
  await page.getByRole('button', { name: 'Ajouter Cop1 Nancy aux favoris', pressed: true }).click();
  await expect(page.getByText('Aucun favori')).toBeVisible();
});

test('la carte de la fiche et l\'absence de collecte', async ({ page }) => {
  await page.goto('associations/cop1-nancy');
  await expect(page.locator('.map-pin')).toHaveCount(1);
  await page.locator('.map-pin').click();
  await expect(page.locator('.leaflet-popup-content')).toContainText('32 rue Sainte-Anne');
  // Seule la mention légale de la carte cite OpenStreetMap.
  await expect(page.locator('a[href*="openstreetmap"]')).toHaveCount(1);
  await expect(page.getByText(/collecte|où donner/i)).toHaveCount(0);
  for (const path of ['collectes', 'villes']) expect((await page.goto(path)).status()).toBe(404);
});

test('proposition : contrôle et e-mail préparé', async ({ page }) => {
  await page.goto('proposer');
  await page.getByRole('button', { name: 'Envoyer la proposition' }).click();
  await expect(page.getByText('Certains champs sont à corriger.')).toBeVisible();
  await expect(page.getByLabel('Nom de l\'association')).toHaveAttribute('aria-invalid', 'true');

  await page.getByLabel('Nom de l\'association').fill('<b>Repas</b> du test');
  await page.getByLabel('Ville', { exact: true }).fill('Metz');
  await page.getByLabel('Lien pour vérifier').fill('javascript:alert(1)');
  await page.getByRole('button', { name: 'Envoyer la proposition' }).click();
  await expect(page.getByLabel('Lien pour vérifier')).toHaveAttribute('aria-invalid', 'true');
  await page.getByLabel('Lien pour vérifier').fill('https://example.org/');
  await page.getByRole('button', { name: 'Envoyer la proposition' }).click();
  await expect(page.getByRole('heading', { name: 'Plus qu\'une étape' })).toBeVisible();
  const mail = new URL(await page.getByRole('link', { name: 'Ouvrir l\'e-mail' }).getAttribute('href'));
  expect(mail.pathname).toBe('contactreplay.dev@gmail.com');
  expect(mail.searchParams.get('subject')).toBe('Proposition : <b>Repas</b> du test');
  expect(mail.searchParams.get('body')).toContain('Lien pour vérifier : https://example.org/');

  // Jamais publiée d'elle-même.
  await page.goto('associations?q=repas+du+test');
  await expect(page.getByText('Aucun résultat')).toBeVisible();
});

test('signalement depuis une fiche', async ({ page }) => {
  await page.goto('associations/cop1-nancy');
  await page.getByRole('link', { name: 'Signaler une erreur' }).first().click();
  await expect(page.getByLabel('Association', { exact: true })).toHaveValue('cop1-nancy');
  await page.getByLabel('Précisions').fill('Fermé en août.');
  await page.getByRole('button', { name: 'Envoyer le signalement' }).click();
  await expect(page.getByRole('heading', { name: 'Plus qu\'une étape' })).toBeVisible();
  const mail = new URL(await page.getByRole('link', { name: 'Ouvrir l\'e-mail' }).getAttribute('href'));
  expect(mail.pathname).toBe('contactreplay.dev@gmail.com');
  expect(mail.searchParams.get('body')).toContain('Précisions : Fermé en août.');
});

test('administration : connexion, création, archivage, historique, déconnexion', async ({ page, db, isMobile }) => {
  test.slow();
  // Sur téléphone, la fiche est en rubriques à déplier.
  const unfold = async (title) => {
    const button = page.getByRole('button', { name: new RegExp(`^${title}`), expanded: false });
    if (isMobile && await button.count()) await button.click();
  };
  const menu = (name) => page.getByRole('navigation', { name: 'Administration' }).getByRole('link', { name }).click();
  await page.goto('admin/associations/nouvelle');
  await page.getByLabel('E-mail').fill(ACCOUNT.email);
  await page.getByLabel('Mot de passe').fill('faux');
  await page.getByRole('button', { name: 'Se connecter' }).click();
  await expect(page.getByText('E-mail ou mot de passe incorrect.')).toBeVisible();
  await page.getByLabel('Mot de passe').fill(ACCOUNT.password);
  await page.getByRole('button', { name: 'Se connecter' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Nouvelle association');
  // Proposés par e-mail seulement.
  await expect(page.getByRole('link', { name: /Suggestions|Signalements/ })).toHaveCount(0);

  await unfold('Distributions');
  await page.getByRole('button', { name: 'Ajouter une distribution' }).click();
  if (isMobile) {
    for (const title of ['Distributions', 'Présentation']) await page.getByRole('button', { name: title, expanded: true }).click();
  }
  // L'erreur déplie sa rubrique et on arrive sur le premier champ fautif.
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.getByText('Choisissez une ville.')).toBeVisible();
  await expect(page.getByLabel('Nom', { exact: true })).toBeFocused();
  await expect(page.getByLabel('Titre')).toHaveAttribute('aria-invalid', 'true');
  await expect(page.getByLabel('Titre')).toBeVisible();

  // Nom déjà pris : l'adresse est complétée avec la ville.
  await page.getByLabel('Nom', { exact: true }).fill('Convives repas du soir');
  await page.getByLabel('Ville', { exact: true }).selectOption('Nancy');
  await page.getByLabel('Titre').fill('Repas du soir');
  await unfold('Horaires');
  await page.getByRole('button', { name: 'Ajouter un créneau' }).click();
  await page.getByLabel('Ouverture', { exact: true }).fill('18:00');
  await page.getByLabel('Fermeture', { exact: true }).fill('20:00');
  await unfold('Publication');
  await page.getByLabel('État').selectOption('Publiée');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  const row = page.getByRole('link', { name: /Convives repas du soir/ });
  await expect(row).toBeVisible();
  await expect(page.getByText('« Convives repas du soir » est enregistrée, visible sur le site.')).toBeVisible();
  expect(db.associations.at(-1).slug).toBe('convives-repas-du-soir-nancy');

  // La fiche apparaît sur le site public, et la session survit au rechargement.
  if (isMobile) await page.goto('admin');
  await page.getByRole('link', { name: 'Voir le site' }).click();
  await page.goto('associations?q=repas+du+soir');
  await expect(page.getByRole('link', { name: 'Convives repas du soir' })).toBeVisible();
  await page.goto('admin/associations');
  await page.getByLabel('Rechercher').fill('repas du soir');
  await expect(page.locator('main li')).toHaveCount(1);
  await row.click();
  if (isMobile) {
    // Enregistrer reste à portée, sans défilement.
    await expect(page.getByRole('button', { name: 'Enregistrer' })).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole('button', { name: /^Horaires/ })).toContainText('1 créneau');
    for (const title of ['Horaires', 'Distributions', 'Publication']) await unfold(title);
  }
  await expect(page.getByLabel('Titre')).toHaveValue('Repas du soir');
  await expect(page.getByLabel('Fermeture', { exact: true })).toHaveValue('20:00');
  await page.getByRole('button', { name: 'Archiver' }).click();
  await page.getByRole('button', { name: 'Confirmer l\'archivage' }).click();
  await expect(row).toContainText('Archivée');
  await expect(page.getByText('est archivée, invisible sur le site.')).toBeVisible();
  await page.goto('associations');
  await expect(page.getByRole('status')).toHaveText('18 associations');

  await page.goto('admin');
  await menu('Villes');
  await page.getByRole('button', { name: 'Ajouter une ville' }).click();
  // Au-dessus des onglets, sans défilement.
  await expect(page.getByRole('button', { name: 'Enregistrer' })).toBeInViewport({ ratio: 1 });
  const bar = isMobile ? await page.getByRole('navigation', { name: 'Administration' }).boundingBox() : null;
  const save = await page.getByRole('button', { name: 'Enregistrer' }).boundingBox();
  if (bar) expect(save.y + save.height).toBeLessThanOrEqual(bar.y);
  await page.getByLabel('Nom', { exact: true }).fill('Nancy');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.locator('#name-erreur')).toHaveText('Cette ville existe déjà.');
  await page.getByLabel('Nom', { exact: true }).fill('Metz');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.getByRole('button', { name: 'Modifier Metz' })).toBeVisible();
  await expect(page.getByText('Metz est enregistrée.')).toBeVisible();

  await menu('Historique');
  await expect(page.getByRole('main').getByRole('listitem')).toHaveText([/Création : Metz.*\d{4}, \d+h\d{2}$/, /Archivage : Convives repas du soir/, /Création : Convives repas du soir/]);
  await expect(page.getByRole('main').getByRole('link', { name: 'Convives repas du soir' }).first()).toHaveAttribute('href', /\/admin\/associations\/[0-9a-f-]{36}$/);

  await page.goto('admin');
  const account = page.getByText(ACCOUNT.email).filter({ visible: true });
  if (!isMobile) {
    const profile = page.getByRole('button', { name: 'Profil' });
    await expect(profile).toBeInViewport({ ratio: 1 });
    await expect(account).toHaveCount(0);
    await profile.click();
    await expect(account).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(account).toHaveCount(0);
    await profile.click();
    await page.getByRole('heading', { level: 1 }).click();
    await expect(account).toHaveCount(0);
    await profile.click();
  }
  await expect(account).toBeVisible();
  await page.getByRole('button', { name: 'Se déconnecter' }).click();
  await expect(page.getByLabel('Mot de passe')).toBeVisible();
  await page.reload();
  await expect(page.getByLabel('Mot de passe')).toBeVisible();
});

test('administration : une saisie non enregistrée n\'est pas perdue sans prévenir', async ({ page, isMobile }) => {
  await signIn(page);
  const questions = [];
  let answer = false;
  page.on('dialog', (dialog) => {
    questions.push(dialog.type());
    return answer ? dialog.accept() : dialog.dismiss();
  });
  const name = page.getByLabel('Nom', { exact: true });
  const back = isMobile
    ? page.getByRole('main').getByRole('link', { name: 'Associations' })
    : page.getByRole('navigation', { name: 'Administration' }).getByRole('link', { name: 'Associations' });
  const open = async () => {
    await page.getByRole('link', { name: /^Cop1 Nancy/ }).click();
    const group = page.getByRole('button', { name: /^Présentation/ });
    if (isMobile) await group.click();
    await expect(name).toHaveValue('Cop1 Nancy');
  };
  await page.goto('admin/associations');
  await open();
  // Rien de changé, ou remis comme avant : pas de question.
  await name.fill('Autre');
  await name.fill('Cop1 Nancy');
  await back.click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Associations');
  expect(questions).toEqual([]);

  await open();
  await name.fill('Cop1 modifié');
  await back.click();
  await expect(name).toHaveValue('Cop1 modifié');
  await page.getByRole('link', { name: 'Annuler' }).click();
  await expect(name).toHaveValue('Cop1 modifié');
  await page.evaluate(() => history.back());
  await expect.poll(() => questions.length).toBe(3);
  await expect(name).toHaveValue('Cop1 modifié');
  expect(questions).toEqual(['confirm', 'confirm', 'confirm']);
  answer = true;
  await back.click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Associations');
  await expect(page.getByRole('link', { name: /^Cop1 Nancy/ })).toBeVisible();
  // Ailleurs, plus de question.
  await page.getByRole('navigation', { name: 'Administration' }).getByRole('link', { name: 'Villes' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Villes');
  expect(questions).toHaveLength(4);
});

test('administration : le formulaire des villes prévient aussi', async ({ page }) => {
  await signIn(page);
  let asked = 0;
  let answer = false;
  page.on('dialog', (dialog) => {
    asked += 1;
    return answer ? dialog.accept() : dialog.dismiss();
  });
  const name = page.getByLabel('Nom', { exact: true });
  await page.goto('admin/villes');
  // Rien de saisi : pas de question.
  await page.getByRole('button', { name: 'Ajouter une ville' }).click();
  await page.getByRole('button', { name: 'Annuler' }).click();
  await expect(name).toHaveCount(0);
  expect(asked).toBe(0);

  await page.getByRole('button', { name: 'Ajouter une ville' }).click();
  await name.fill('Metz');
  const ways = [
    page.getByRole('button', { name: 'Annuler' }),
    page.getByRole('button', { name: 'Modifier Nancy' }),
    page.getByRole('navigation', { name: 'Administration' }).getByRole('link', { name: 'Historique' }),
  ];
  for (const [index, way] of ways.entries()) {
    await way.click();
    expect(asked).toBe(index + 1);
    await expect(name).toHaveValue('Metz');
  }
  answer = true;
  await page.getByRole('button', { name: 'Modifier Nancy' }).click();
  await expect(name).toHaveValue('Nancy');
  expect(asked).toBe(4);
  // Le formulaire remplacé n'est pas modifié ; un enregistrement ne demande rien.
  await page.getByRole('button', { name: 'Annuler' }).click();
  await page.getByRole('button', { name: 'Ajouter une ville' }).click();
  await name.fill('Metz');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.getByText('Metz est enregistrée.')).toBeVisible();
  await page.getByRole('navigation', { name: 'Administration' }).getByRole('link', { name: 'Historique' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Historique');
  expect(asked).toBe(4);
});

test('administration : erreurs effacées à la correction, distributions numérotées, filtres gardés', async ({ page }) => {
  await signIn(page);
  await page.goto('admin/associations/nouvelle');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.locator('#name-erreur')).toHaveText('Ce champ est obligatoire.');
  await page.getByLabel('Nom', { exact: true }).fill('Essai');
  await expect(page.locator('#name-erreur')).toBeEmpty();
  await page.getByLabel('Ville', { exact: true }).selectOption('Nancy');
  await expect(page.getByText(/Choisissez une ville|Certains champs/)).toHaveCount(0);

  // Seul le créneau à l'envers est marqué.
  for (const [index, from, to] of [[0, '10:00', '12:00'], [1, '20:00', '18:00']]) {
    await page.getByRole('button', { name: 'Ajouter un créneau' }).click();
    await page.getByLabel('Ouverture', { exact: true }).nth(index).fill(from);
    await page.getByLabel('Fermeture', { exact: true }).nth(index).fill(to);
  }
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.getByLabel('Fermeture', { exact: true }).nth(1)).toHaveAttribute('aria-invalid', 'true');
  await expect(page.getByLabel('Fermeture', { exact: true }).nth(0)).toHaveAttribute('aria-invalid', 'false');
  await page.getByLabel('Fermeture', { exact: true }).nth(1).fill('21:00');
  await expect(page.locator('[aria-invalid=true]')).toHaveCount(0);

  for (const title of ['Colis', 'Repas']) {
    await page.getByRole('button', { name: 'Ajouter une distribution' }).click();
    await page.getByLabel('Titre').last().fill(title);
  }
  await expect(page.getByRole('heading', { level: 3 })).toHaveText(['Distribution 1', 'Distribution 2']);
  await page.getByRole('button', { name: 'Retirer la distribution 1' }).click();
  await expect(page.getByRole('heading', { level: 3 })).toHaveText(['Distribution 1']);
  await expect(page.getByLabel('Titre')).toHaveValue('Repas');
  const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa']).analyze();
  expect(violations.map((v) => `${v.id} : ${v.nodes.map((n) => n.html).join(' ')}`)).toEqual([]);

  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.getByText('« Essai » est enregistrée, invisible sur le site.')).toBeVisible();
  await page.getByLabel('État').selectOption('En attente');
  await page.getByLabel('Rechercher').fill('essai');
  await expect(page).toHaveURL(/\?q=essai&status=pending$/);
  await page.reload();
  await expect(page.getByLabel('État')).toHaveValue('pending');
  await expect(page.getByLabel('Rechercher')).toHaveValue('essai');
  await expect(page.locator('main li')).toHaveCount(1);
});

test('administration : onglets en bas et fiche en rubriques sur téléphone', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'téléphone seulement');
  await signIn(page);
  await page.goto('admin');
  const tabs = page.getByRole('navigation', { name: 'Administration' });
  await expect(tabs.getByRole('link')).toHaveText(['Accueil', 'Associations', 'Villes', 'Historique']);
  for (const [tab, title] of [['Associations', 'Associations'], ['Villes', 'Villes'], ['Historique', 'Historique'], ['Accueil', 'Tableau de bord']]) {
    await tabs.getByRole('link', { name: tab }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(title);
    await expect(tabs.locator('[aria-current]')).toHaveText(tab);
    await expect(tabs).toBeInViewport({ ratio: 1 });
  }
  await page.goto('admin/associations');
  await expect(tabs).toBeInViewport({ ratio: 1 });
  // Une fiche prend tout l'écran ; on revient par la flèche.
  await page.getByRole('link', { name: /Cop1 Nancy/ }).click();
  await expect(page.getByRole('button', { name: /^Présentation/ })).toContainText('Cop1 Nancy, Nancy');
  await expect(tabs).toBeHidden();
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
  for (const title of ['Présentation', 'Lieu', 'Horaires', 'Distributions', 'Publication']) {
    await page.getByRole('button', { name: new RegExp(`^${title}`) }).click();
  }
  const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa']).analyze();
  expect(violations.map((v) => `${v.id} : ${v.nodes.map((n) => n.html).join(' ')}`)).toEqual([]);
  await page.getByRole('link', { name: 'Associations' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Associations');
});

test('administration : une session expirée est renouvelée, une session refusée est fermée', async ({ page, db }) => {
  await signIn(page, -10);
  await page.goto('admin');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Tableau de bord');
  expect(db.calls).toContain('POST /auth/v1/token');
  await page.evaluate(() => sessionStorage.setItem('distrup.admin', JSON.stringify({
    access_token: 'x', refresh_token: 'perdu', expires_at: 0, user: { email: 'x' },
  })));
  await page.reload();
  await expect(page.getByLabel('Mot de passe')).toBeVisible();
});

test('annuaire : ce qui change dans la base apparaît sur le site', async ({ page, db }) => {
  Object.assign(db.associations.find((a) => a.slug === 'cop1-nancy'), { name: 'Cop1 modifié' });
  const added = { ...db.associations[0], id: '11111111-1111-4111-8111-111111111111', slug: 'nouvelle', name: 'Nouvelle' };
  db.associations.push(added);
  await page.addInitScript((id) => localStorage.setItem('distrup.favorites', JSON.stringify([id])), added.id);
  await page.goto('associations');
  await expect(page.getByRole('status')).toHaveText('19 associations');
  await expect(page.getByRole('link', { name: 'Cop1 modifié' })).toBeVisible();
  await page.goto('favoris');
  await expect(page.getByRole('article')).toHaveCount(1);

  // Base en pause : copie du site, sans perdre le favori qu'elle ne connaît pas.
  db.down = true;
  await page.goto('associations');
  await expect(page.getByRole('status')).toHaveText('18 associations');
  await expect(page.getByRole('link', { name: 'Cop1 Nancy' })).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem('distrup.favorites'))).toContain(added.id);
  db.down = false;
  await page.goto('favoris');
  await expect(page.getByRole('article')).toHaveCount(1);
});

test('annuaire : une base muette ne bloque pas le site', async ({ page }) => {
  await page.route(`${ADDRESS}/**`, () => {});
  await page.goto('associations');
  await expect(page.getByRole('article')).toHaveCount(9, { timeout: 8_000 });
});

test('écrans vides : une illustration et une action', async ({ page }) => {
  for (const [path, title] of [
    ['favoris', 'Aucun favori'],
    ['inscriptions', 'Aucune inscription'],
    ['associations?q=zzzzzz', 'Aucun résultat'],
    ['nulle-part', 'Cette page n\'existe pas'],
  ]) {
    await page.goto(path);
    await expect(page.getByRole('heading', { name: title })).toBeVisible();
    await expect(page.locator('[data-sticker] svg')).toBeVisible();
    await expect(page.locator('main .btn-primary').last()).toBeVisible();
  }
});

test('soutien : don, partage du lien et autres façons d\'aider', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, 'share', { configurable: true, value: async (data) => { window.partage = data.url; } });
  });
  await page.goto('soutenir');
  await expect(page.getByRole('link', { name: 'Donner sur Ko-fi' })).toHaveAttribute('href', 'https://ko-fi.com/tandian');
  await page.getByRole('button', { name: 'Partager' }).click();
  await expect.poll(() => page.evaluate(() => window.partage)).toMatch(/^http.*\/Distrup\/$/);
  for (const name of ['Proposer', 'Signaler']) {
    await expect(page.getByRole('main').getByRole('link', { name, exact: true })).toBeVisible();
  }
});

test('soutien : sans partage natif, le lien est copié', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.addInitScript(() => { delete Navigator.prototype.share; });
  await page.goto('soutenir');
  await page.getByRole('button', { name: 'Partager' }).click();
  await expect(page.getByText('Lien copié.')).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toMatch(/\/Distrup\/$/);
});

test('configuration : la ville choisie s\'applique à l\'accueil', async ({ page }) => {
  await page.goto('configuration');
  await page.getByLabel('Ville').selectOption('Nancy');
  await page.goto('');
  await expect(page.getByRole('heading', { name: 'Prochaines distributions à Nancy' })).toBeVisible();
  await page.goto('configuration');
  await expect(page.getByLabel('Ville')).toHaveValue('nancy');
});

test('configuration : apparence sombre, gardée et lisible sur chaque page', async ({ page }) => {
  test.setTimeout(60_000);
  await signIn(page);
  const background = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  await page.goto('configuration');
  expect(await background()).toBe('rgb(255, 255, 255)');
  await page.getByLabel('Apparence').selectOption('Sombre');
  await expect.poll(background).toBe('rgb(28, 10, 25)');
  await page.evaluate(() => localStorage.setItem('distrup.city', '["nancy","Nancy"]'));
  for (const path of ['', 'associations', 'associations/convives-repas-du-soir', 'favoris', 'proposer', 'signaler', 'reglages', 'configuration', 'soutenir', 'aide', 'confidentialite', 'nulle-part', 'admin', 'admin/associations']) {
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.getByText('Chargement…')).toHaveCount(0);
    expect(await background()).toBe('rgb(28, 10, 25)');
    const { violations } = await new AxeBuilder({ page }).withTags(['wcag2aa']).analyze();
    expect(violations.map((v) => `${path} ${v.id} : ${v.nodes.map((n) => n.html).join(' ')}`)).toEqual([]);
  }
  // « Comme l'appareil » suit le réglage du téléphone.
  await page.goto('configuration');
  await page.getByLabel('Apparence').selectOption('auto');
  await page.emulateMedia({ colorScheme: 'light' });
  await expect.poll(background).toBe('rgb(255, 255, 255)');
  await page.emulateMedia({ colorScheme: 'dark' });
  await expect.poll(background).toBe('rgb(28, 10, 25)');
});

const languages = [
  ['en', 'English', 'App settings'],
  ['es', 'Español', 'Configurar la aplicación'],
  ['ar', 'العربية', 'إعداد التطبيق'],
  ['zh', '中文', '应用设置'],
  ['it', 'Italiano', 'Configura l\'applicazione'],
];
for (const [code, name, title] of languages) {
  test(`configuration : tout le site public est traduit (${code})`, async ({ page }) => {
    test.setTimeout(60_000);
    const missing = [];
    page.on('console', (message) => {
      if (message.text().includes('traduction absente')) missing.push(message.text());
    });
    await page.goto('configuration');
    await page.getByLabel('Langue').selectOption(name);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(title);
    await expect(page.locator('html')).toHaveAttribute('lang', code);
    await expect(page.locator('html')).toHaveAttribute('dir', code === 'ar' ? 'rtl' : 'ltr');
    await page.evaluate(() => localStorage.setItem('distrup.city', '["nancy","Nancy"]'));
    // Toutes les fiches, pour vérifier toutes les phrases de l'annuaire.
    const sheets = directory.associations.filter((a) => a.status === 'published').map((a) => `associations/${a.slug}`);
    for (const path of ['', ...sheets, 'associations?q=zzz', 'inscriptions', 'favoris', 'proposer', 'signaler', 'reglages', 'soutenir', 'aide', 'a-propos', 'confidentialite', 'mentions-legales', 'nulle-part']) {
      await page.goto(path);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
      await expect(page.locator('main [role=status]').filter({ hasText: /…$/ })).toHaveCount(0);
      // Mots français courants, hors noms propres et adresses.
      const text = await page.locator('body').innerText();
      expect(text.match(/\b(vous|votre|vos|avec|sont|pour|dans|aux|proposer|accueil|aide)\b/gi), path).toBeNull();
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), path).toBeLessThanOrEqual(0);
    }
    expect(missing).toEqual([]);
    // L'administration reste en français.
    await page.goto('admin');
    await expect(page.locator('html')).toHaveAttribute('lang', 'fr');
    await page.goto('configuration');
    await page.locator('#langue').selectOption('Français');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Configurer l\'application');
  });
}

test('les messages d\'erreur suivent la langue', async ({ page }) => {
  await page.goto('');
  await page.evaluate(() => localStorage.setItem('distrup.lang', '"en"'));
  await page.goto('signaler');
  await page.getByRole('button', { name: 'Send the report' }).click();
  await expect(page.getByText('This field is required.').first()).toBeVisible();
});

test('les traductions couvrent les mêmes textes', () => {
  const keys = (code) => Object.keys(JSON.parse(readFileSync(new URL(`../../apps/web/locales/${code}.json`, import.meta.url), 'utf8')));
  for (const [code] of languages) expect(keys(code)).toEqual(keys('en'));
});

test('chaque association a son propre logo, servi par le site', async ({ page }) => {
  const loaded = async (images) => {
    for (const image of await images.all()) {
      await image.scrollIntoViewIfNeeded();
      await expect(image).toHaveAttribute('src', /\/public\/logos\//);
      await expect.poll(() => image.evaluate((i) => i.complete && i.naturalWidth > 0)).toBe(true);
    }
  };
  const logos = page.locator('article img[data-logo]');
  const files = new Set();
  for (const [number, count] of [[1, 9], [2, 9]]) {
    await page.goto(`associations?page=${number}`);
    await expect(logos).toHaveCount(count);
    await loaded(logos);
    for (const src of await logos.evaluateAll((all) => all.map((i) => i.src))) files.add(src);
  }
  expect(files.size).toBe(8);
  await page.goto('associations/convives-repas-du-soir');
  await expect(page.locator('header img[data-logo]')).toBeVisible();
  await page.goto('');
  await page.getByRole('button', { name: 'Nancy', exact: true }).click();
  await expect(page.locator('main li img[data-logo]')).toHaveCount(7);
  await loaded(page.locator('main li img[data-logo]'));
});
