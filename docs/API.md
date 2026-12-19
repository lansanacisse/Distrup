# API

Préfixe `/api/v1`, JSON uniquement. Les types sont dans [`crates/shared`](../crates/shared/src).

## Publique

| Méthode | Adresse | Rôle |
|---|---|---|
| GET | `/cities` | villes et nombre de fiches publiées |
| GET | `/cities/{slug}` | une ville |
| GET | `/categories` | catégories d'association |
| GET | `/associations` | fiches publiées, filtrées et paginées |
| GET | `/associations/{slug}` | une fiche publiée |
| GET | `/distributions` | distributions des fiches publiées |
| GET | `/collections` | points de collecte des fiches publiées ; le site ne l'utilise plus |
| POST | `/suggestions` | proposer une association |
| POST | `/reports` | signaler une erreur |

Filtres de `/associations` : `q`, `city` (slug), `category` (slug), `kind` (`parcel`, `meal`, `grocery`, `produce`), `frequency` (`daily`, `weekly`, `biweekly`, `monthly`), `ids` (100 au plus, séparés par des virgules), `page`, `per_page` (9 par défaut, 50 au plus).

```json
{ "items": [], "total": 0, "page": 1, "per_page": 9 }
```

## Administration

Toutes ces routes exigent une session, sauf `login`. Les écritures exigent aussi l'en-tête `x-csrf-token`, dont la valeur est donnée par `login` et `session`.

| Méthode | Adresse | Rôle requis |
|---|---|---|
| POST | `/admin/login`, `/admin/logout` | |
| GET | `/admin/session`, `/admin/dashboard`, `/admin/audit-logs` | modérateur |
| GET | `/admin/suggestions`, `/admin/reports` | modérateur |
| POST | `/admin/suggestions/{id}/approve`, `/admin/suggestions/{id}/reject` | modérateur |
| POST | `/admin/reports/{id}/resolve` | modérateur |
| GET | `/admin/associations`, `/admin/associations/{id}` | modérateur |
| POST, PUT, DELETE | `/admin/associations`, `/admin/associations/{id}` | administrateur |
| POST, PUT | `/admin/cities`, `/admin/cities/{id}` | administrateur |

`DELETE` archive la fiche. Approuver une suggestion crée une fiche **en attente** et renvoie son identifiant.

## Erreurs

```json
{ "code": "invalid", "message": "…", "fields": { "distributions.0.title": "…" } }
```

| Statut | Cas |
|---|---|
| 400 | requête illisible |
| 401 | session absente ou expirée, identifiants incorrects |
| 403 | jeton CSRF, origine ou rôle refusé |
| 404 | introuvable ou non publié |
| 409 | suggestion déjà traitée, doublon |
| 413 | corps trop volumineux |
| 422 | champs invalides, détaillés dans `fields` |
| 429 | trop de requêtes |

`GET /health`, hors préfixe, répond 200 quand la base est joignable.
