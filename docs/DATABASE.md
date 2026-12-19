# Base de données

PostgreSQL 18. Le schéma fait foi : [`migrations/`](../migrations). `distrup-api` applique les migrations au démarrage.

```mermaid
erDiagram
  cities ||--o{ associations : accueille
  associations ||--o{ distributions : propose
  associations ||--o{ association_opening_hours : ouvre
  associations ||--o{ collection_points : gere
  associations ||--o{ association_category_links : ""
  association_categories ||--o{ association_category_links : ""
  associations ||--o{ reports : recoit
  cities |o--o{ suggestions : ""
  associations |o--o{ suggestions : "issue de"
  suggestions ||--o{ suggestion_events : ""
  admin_users ||--o{ admin_sessions : ouvre
  admin_users |o--o{ audit_logs : ""
```

## Règles garanties par la base

- Une fiche ne peut pas être `published` sans date de vérification.
- Slugs uniques et normalisés, coordonnées complètes ou absentes, heure de fermeture après l'ouverture.
- Une ville utilisée ne peut pas être supprimée.
- Une suggestion traitée a toujours une date de décision.

## Choix

- **Archiver au lieu de supprimer** : `DELETE` sur une association la passe à `archived`.
- **Distributions, horaires et points de collecte** sont remplacés en bloc avec leur fiche, dans une transaction. Leurs identifiants changent donc à chaque enregistrement.
- **`search_text`** contient le nom et la description sans accents, calculés par le même code que la recherche de la démonstration.
- **`is_demo`** marque les fiches fictives, que le site signale toujours.
- **`legacy_refs`** relie chaque document Firestore à la ligne créée, ce qui rend l'import rejouable.

## Modifier le schéma

Ajoutez un fichier `migrations/000N_sujet.sql`. Ne modifiez jamais une migration déjà appliquée : SQLx refuserait de démarrer.

## Sauvegarde

```bash
docker compose exec -T db pg_dump -U distrup -Fc distrup > distrup.dump
docker compose exec -T db pg_restore -U distrup -d distrup --clean --if-exists < distrup.dump
```
