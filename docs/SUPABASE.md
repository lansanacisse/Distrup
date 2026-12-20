# Base Supabase

Le site reste statique, sur GitHub Pages. Il lit l'annuaire dans Supabase et l'administration (`/admin`) y écrit, sans serveur à nous. Le code est dans `apps/web/src/services/supabase.rs`.

Les propositions et les signalements arrivent par e-mail : l'administration ne les montre pas.

| Fichier | Contenu |
|---|---|
| `supabase/schema.sql` | tables, historique, droits et règles d'accès |
| `supabase/seed.sql` | l'annuaire publié, produit par `node scripts/supabase-seed.mjs` |
| `tests/supabase` | tests des règles sur un PostgreSQL embarqué : `npm ci && npm test` |

Le schéma reprend les tables de `migrations/` utiles à l'annuaire. L'API Rust et ses migrations sont conservées, mais ne servent pas avec Supabase.

## Qui peut faire quoi

| | Visiteur | Compte sans droits | Administrateur |
|---|---|---|---|
| Fiches publiées, villes, catégories | lecture | lecture | lecture et modification des fiches et des villes |
| Brouillons, archives, historique | non | non | lecture |
| Supprimer une fiche ou une ville | non | non | non, une fiche s'archive |
| Nommer un administrateur | non | non | non, seulement depuis le tableau de bord Supabase |

## Installation

1. Créer un projet dans une région précise de l'Union européenne : Paris (`eu-west-3`) ou Francfort (`eu-central-1`).
2. Authentication : désactiver l'inscription de nouveaux utilisateurs.
3. SQL Editor : exécuter `schema.sql`, puis `seed.sql`.
4. Authentication, Users : créer le compte administrateur, puis lui donner ses droits dans SQL Editor :

```sql
INSERT INTO private.admins SELECT id FROM auth.users WHERE email = 'adresse-du-compte';
```

## Clés

L'adresse du projet et la clé **publishable** (`sb_publishable_…`) sont publiques : ce sont les règles d'accès qui protègent les données. La clé **secret** (`sb_secret_…`) et le mot de passe de la base contournent ces règles : jamais dans le code, dans un message ni sur GitHub.

## Limites de l'offre gratuite

L'offre gratuite met le projet en pause après une semaine sans activité et n'a pas de sauvegarde. La tâche GitHub « Sauvegarde de l'annuaire » (`.github/workflows/backup.yml`) lit donc la base chaque nuit. Si une fiche publiée a changé, elle garde la nouvelle version dans la branche `sauvegarde` et republie le site, dont la copie de secours est ainsi à jour.

Elle ne lit que les données publiques : ni les brouillons, ni les fiches archivées, ni l'historique, ni les comptes n'y sont. Une réponse vide, ou avec moitié moins de fiches, est refusée et la tâche échoue.

Pour retrouver une fiche, ouvrir l'historique de `annuaire.json` dans la branche `sauvegarde`. Pour tout remettre dans un projet neuf, après `schema.sql` :

```sh
git show origin/sauvegarde:annuaire.json > fixtures/annuaire.json
node scripts/supabase-seed.mjs   # écrit supabase/seed.sql, à exécuter dans l'éditeur SQL
```
