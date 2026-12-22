# Site publié sur GitHub Pages

Le workflow [`deploy-pages.yml`](../.github/workflows/deploy-pages.yml) construit et publie le site à chaque push sur `main`.

## Publier

Le dépôt est public et Pages est activé avec la source **GitHub Actions** (**Settings > Pages**). Il suffit de fusionner dans `main`, ou de lancer le workflow à la main depuis l'onglet **Actions**. L'adresse est <https://lansanacisse.github.io/Distrup/>.

Si le dépôt redevient privé, Pages exige une offre GitHub payante et le site reste visible par tous.

## Fonctionnement

- **Chemin public** : `configure-pages` fournit `/<dépôt>` (ou rien avec un domaine personnalisé), Trunk l'écrit dans `<base href>`, l'application le lit. Rien n'est codé en dur.
- **Adresses directes** : `scripts/prerender.mjs` crée une page par adresse connue. Les autres passent par `404.html`, qui démarre aussi l'application.
- **Aucun secret** : l'annuaire est lu dans [Supabase](SUPABASE.md) avec une clé publique. Sans réponse en 3 secondes, le site affiche sa copie, `fixtures/annuaire.json`, où chaque fiche cite ses sources.
- **Moteurs de recherche** : les pages portent `noindex`, tant que l'annuaire est incomplet.

## Essayer en local

```bash
(cd apps/web && trunk build --release --public-url /Distrup/)
node scripts/prerender.mjs
node scripts/serve-static.mjs --base=/Distrup/     # http://127.0.0.1:4173/Distrup/
```

## Limites

- Les horaires ont été lus sur des sites officiels à la date de vérification de la fiche. Ils sont à relire régulièrement ; les repas du soir de Convives s'arrêtent à la fin de l'hiver.
- Propositions et signalements passent par la messagerie du visiteur (`mailto:`).
- Une fiche ajoutée dans Supabase s'affiche tout de suite, mais son adresse directe répond 404 (le site s'ouvre quand même) et la copie du site ne la connaît pas, tant que `fixtures/annuaire.json` n'est pas mis à jour.
