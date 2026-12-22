# Distrup

L'aide alimentaire étudiante, accessible en un instant.

Les associations qui distribuent de la nourriture aux étudiants existent, mais elles sont dispersées et souvent méconnues. Distrup les recense : où, quand, à quelles conditions. Le site ne les remplace pas, il les rend visibles. Il s'appuie uniquement sur des structures existantes dont les distributions sont gratuites.

**Démo en ligne :** <https://lansanacisse.github.io/Distrup/>, publiée à chaque fusion dans `main` ([détails](docs/GITHUB_PAGES.md)). Elle présente de vraies structures de Nancy, enregistrées dans [Supabase](docs/SUPABASE.md).

## Fonctionnalités

- Annuaire filtrable, recherche par nom ou code postal, fiches détaillées
- Prochaines distributions de sa ville, dès l'accueil
- Inscription sur la page de l'association, confirmée au retour puis gardée dans le navigateur
- Favoris sans compte, conservés dans le navigateur
- Proposition d'association et signalement d'erreur, toujours vérifiés avant publication
- Administration : fiches, villes, historique

## Deux versions

Le même frontend se compile de deux façons.

| | Site publié (par défaut) | Avec l'API Rust |
|---|---|---|
| Données | Supabase, avec une copie dans le site (`fixtures/annuaire.json`) | PostgreSQL |
| Propositions et signalements | envoyés par e-mail depuis la messagerie du visiteur | envoyés et modérés |
| Administration | compte Supabase, historique | compte, rôles, suggestions, signalements, historique |
| Hébergement | GitHub Pages et Supabase, gratuits | Docker sur un serveur |

## Technologies

Rust partout : [Leptos](https://leptos.dev) et WebAssembly, Tailwind CSS et Trunk pour le site ; Axum, SQLx et PostgreSQL pour l'API. Les règles de validation sont écrites une seule fois et partagées. Voir [l'architecture](docs/ARCHITECTURE.md).

## Installation

- [Rust](https://rustup.rs) stable (1.94 ou plus), puis `rustup target add wasm32-unknown-unknown`
- [Trunk](https://trunkrs.dev) 0.22.2 ; il télécharge lui-même Tailwind et `wasm-opt`
- Node.js 22 ou plus, pour les pages statiques et les tests de bout en bout
- Docker, pour PostgreSQL et le déploiement complet

## Développement

### Le site seul

```bash
cd apps/web
trunk serve          # http://localhost:8080, sur la vraie base Supabase
```

### Avec l'API et PostgreSQL

```bash
cp .env.example .env               # puis définir POSTGRES_PASSWORD
docker compose up -d db

export DATABASE_URL=postgres://distrup:<mot de passe>@127.0.0.1:5432/distrup
export ALLOWED_ORIGINS=http://localhost:8080 SECURE_COOKIES=false
cargo run -p distrup-api -- create-admin vous@example.org
cargo run -p distrup-api -- seed-demo      # facultatif : associations fictives
cargo run -p distrup-api -- serve          # http://127.0.0.1:3000

# Dans un autre terminal
cd apps/web && DISTRUP_API_URL=/api/v1 trunk serve
```

Les migrations s'appliquent toutes seules à chaque commande de `distrup-api`.

### Tout dans Docker

```bash
docker compose up -d --build       # http://localhost
```

## Tests

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace                          # sans base de données
cargo test --workspace --all-features           # avec DATABASE_URL

# Parcours dans un vrai navigateur, sur le site tel que publié
(cd apps/web && trunk build --release --public-url /Distrup/)
node scripts/prerender.mjs
cd tests/e2e && npm ci && npx playwright install chromium && npm test

# Règles d'accès de Supabase, sur un PostgreSQL embarqué
cd tests/supabase && npm ci && npm test
```

Chaque test de base de données crée puis supprime sa propre base temporaire.

## Organisation

```
apps/web/          site et administration (Leptos)
crates/domain      vocabulaire métier, validation, texte
crates/shared      types et formulaires échangés entre le site et l'API
crates/config      variables d'environnement
crates/database    migrations et requêtes SQL
crates/api         serveur Axum
crates/importer    reprise des données Firestore
fixtures/          annuaire réel du site, associations fictives de test
migrations/        schéma PostgreSQL
scripts/           préparation et service du site statique
tests/e2e/         parcours Playwright
legacy/foodcampus/ ancienne application Flutter et Firebase
```

## Documentation

[Audit de l'existant](docs/AUDIT_EXISTANT.md) · [Architecture](docs/ARCHITECTURE.md) · [Base de données](docs/DATABASE.md) · [API](docs/API.md) · [Sécurité](docs/SECURITY.md) · [Déploiement](docs/DEPLOYMENT.md) · [GitHub Pages](docs/GITHUB_PAGES.md) · [Migration Firebase](docs/MIGRATION_FIREBASE_POSTGRESQL.md) · [Feuille de route](docs/ROADMAP.md)

## Licence

Aucune licence n'a encore été choisie : le code reste sous droit d'auteur. Les composants tiers inclus (Leaflet, police Inter Tight) gardent leur licence, placée à côté de leurs fichiers.
