# Schéma de la base Firestore

Source de vérité exécutable : [`schema.js`](schema.js). Les règles d'accès sont dans [`../firestore.rules`](../firestore.rules) et l'index composite dans [`../firestore.indexes.json`](../firestore.indexes.json). Le test `schema.test.js` échoue si ces fichiers ou les modèles Dart divergent.

```
cities/{slug}            ← lecture publique
associations/{id}        ← lecture publique si is_verified == true
suggestions/{id}         ← création seule (utilisateur anonyme), aucune lecture
rate_limits/{uid}        ← écrit avec chaque suggestion, aucune lecture
```

Aucun client ne peut écrire dans `cities` ni `associations` : ces collections se gèrent depuis la console Firebase (ou l'Admin SDK, qui contourne les règles).

## `cities/{slug}`

L'identifiant du document **est** le slug (`paris`, `clermont-ferrand`).

| Champ | Type | Obligatoire | Contraintes |
|---|---|---|---|
| `name` | string | oui | ≤ 120 caractères, nom affiché |
| `slug` | string | oui | ≤ 60, `^[a-z0-9]+(-[a-z0-9]+)*$`, identique à l'id |

Si la collection est vide ou injoignable, l'app affiche la liste de secours `lib/constants/cities.dart`. `npm run seed` copie cette liste dans Firestore.

## `associations/{id}`

Identifiant automatique. **Une association n'apparaît dans l'app que si `is_verified` vaut `true`.**

| Champ | Type | Obligatoire | Contraintes |
|---|---|---|---|
| `name` | string | oui | ≤ 200 |
| `city_slug` | string | oui | slug d'un document `cities` existant |
| `city_name` | string | oui | nom de la ville (dénormalisé pour l'affichage) |
| `is_verified` | boolean | oui | `true` = publié |
| `frequency` | string | | `weekly` ou `monthly` |
| `description` | string | | ≤ 2000 |
| `address` | string | | ≤ 200 |
| `zip_code` | string | | ≤ 10 |
| `latitude` | number | | −90 à 90 |
| `longitude` | number | | −180 à 180 |
| `day_of_week` | string | | ≤ 60, ex. « Mardi » |
| `time` | string | | ≤ 60, ex. « 18h - 20h » |
| `schedule` | string | | ≤ 200, texte libre utilisé s'il n'y a ni jour ni heure |
| `image` | string | | URL commençant par `https://` |
| `website` | string | | URL commençant par `https://` ou `http://` |
| `products` | array<string> | | ≤ 30 éléments |

Index composite : `city_slug` ↑, `is_verified` ↑, `name` ↑ (requête de l'écran d'accueil).

> Saisie dans la console : attention aux types. `is_verified` doit être un **booléen** (pas le texte `"true"`) et `latitude` un **nombre**. Lancez `npm run check-data -- --project=<id>` après chaque ajout.

## `suggestions/{id}`

Écrit par le formulaire « Suggérer ». Modération : passer `status` à `approved` ou `rejected` dans la console, puis créer l'association correspondante.

| Champ | Type | Obligatoire | Contraintes (imposées par les règles) |
|---|---|---|---|
| `name` | string | oui | 1 à 200, non vide après trim |
| `city` | string | oui | 1 à 120 |
| `frequency` | string | oui | `weekly` ou `monthly` |
| `address` | string | | ≤ 200 |
| `day` | string | | ≤ 60 |
| `time` | string | | ≤ 60 |
| `description` | string | | ≤ 800 |
| `uid` | string | oui | = uid Firebase Auth (anonyme) de l'auteur |
| `status` | string | oui | `pending` à la création (`approved` / `rejected` ensuite) |
| `submitted_at` | timestamp | oui | heure serveur (`request.time`) |

Tout autre champ est refusé.

## `rate_limits/{uid}`

| Champ | Type | Contraintes |
|---|---|---|
| `last_submitted_at` | timestamp | heure serveur |
| `last_suggestion_id` | string | id de la suggestion écrite dans le même lot, ≤ 64 |

Fonctionnement de l'anti-abus :
1. L'app écrit la suggestion **et** `rate_limits/{uid}` dans un seul lot.
2. Les règles n'acceptent la suggestion que si, après le lot, `rate_limits/{uid}` porte l'heure serveur et l'id de **cette** suggestion. Un lot ne peut donc créer qu'une suggestion.
3. La mise à jour de `rate_limits/{uid}` est refusée si le précédent envoi date de moins de **2 minutes**.

Limite connue : un utilisateur peut recréer un compte anonyme pour obtenir un nouvel uid. App Check (Play Integrity) réserve l'accès aux vraies installations de l'app et rend cet abus beaucoup plus coûteux. Voir le README pour l'activer.

## Outils (`firebase/`)

```bash
cd firebase && npm ci

npm test                                   # règles + schéma + scripts (émulateur, Java 21+)
npm run emulator                           # émulateur Firestore local
npm run seed -- --project=<id>             # crée/actualise les villes
npm run check-data -- --project=<id>       # contrôle les données (lecture seule)
npm run deploy:rules -- --project=<id>     # déploie règles + index
```

Pour viser un vrai projet, les scripts utilisent vos identifiants Google : `gcloud auth application-default login`, ou bien `GOOGLE_APPLICATION_CREDENTIALS` pointant vers une clé de compte de service. **Ne versionnez jamais cette clé.**
