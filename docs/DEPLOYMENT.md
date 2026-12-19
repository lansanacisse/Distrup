# Déploiement complet

Trois conteneurs : PostgreSQL, l'API, et Caddy qui sert le site, obtient le certificat HTTPS et transmet `/api` à l'API. Il faut un serveur Linux avec Docker et un nom de domaine qui pointe vers lui, ports 80 et 443 ouverts.

```bash
git clone <dépôt> distrup && cd distrup
cp .env.example .env
# POSTGRES_PASSWORD : openssl rand -hex 24
# SITE_ADDRESS : https://votre-domaine
docker compose up -d --build

# Premier compte (le mot de passe est lu sur l'entrée standard)
docker compose exec -it api distrup-api create-admin vous@example.org
```

Changer `SITE_ADDRESS` suffit pour passer en HTTPS ; c'est aussi l'origine acceptée par l'API.

| Variable de l'API | Défaut | Rôle |
|---|---|---|
| `DATABASE_URL` | obligatoire | connexion à PostgreSQL |
| `BIND_ADDR` | `127.0.0.1:3000` | adresse d'écoute |
| `ALLOWED_ORIGINS` | vide | origines acceptées, séparées par des virgules |
| `SECURE_COOKIES` | `true` | `false` uniquement en HTTP local |
| `TRUST_PROXY` | `false` | `true` seulement derrière un proxy qui contrôle `X-Forwarded-For` |
| `RUST_LOG` | `info` | détail des journaux |

## Mettre à jour

Sauvegardez d'abord la base ([commande](DATABASE.md#sauvegarde)), puis :

```bash
git pull && docker compose up -d --build
```

Les migrations s'appliquent au démarrage de l'API. Elles ne se défont pas seules : revenir en arrière après un changement de schéma demande de restaurer la sauvegarde.

## Reprendre les données de foodCampus

Voir [la migration](MIGRATION_FIREBASE_POSTGRESQL.md). L'image `api` contient l'importeur :

```bash
docker compose run --rm -v ./exports:/exports:ro --entrypoint distrup-import api /exports/firestore.json --dry-run
```

## Reste à faire

Aucun serveur n'est encore choisi. Il faudra automatiser la sauvegarde hors du serveur et surveiller `/health`.
