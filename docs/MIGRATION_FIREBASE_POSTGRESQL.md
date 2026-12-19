# De Firestore à PostgreSQL

Firebase n'est jamais modifié : l'export lit, l'import n'écrit que dans PostgreSQL.

## 1. Exporter

```bash
cd legacy/foodcampus/firebase && npm ci
npm run export -- --project=<projet> --out=../../../exports/firestore.json
```

L'accès est celui des autres scripts du dossier (connexion Firebase CLI ou compte de service). `exports/` est ignoré par git, car les suggestions viennent d'utilisateurs. Le script refuse d'écraser un fichier.

## 2. Contrôler

```bash
cargo run -p distrup-importer -- exports/firestore.json --dry-run --report rapport.json
```

Tout est exécuté puis annulé. Le bilan liste les fiches créées, déjà importées, en double, refusées, et les avertissements.

## 3. Importer

La même commande sans `--dry-run`. Elle se fait en une transaction et peut être relancée : un document déjà repris est ignoré, une fiche existante n'est jamais modifiée. Elle se termine en erreur si un document est refusé.

Les fichiers de `firebase/data/`, comme `nancy.json`, s'importent de la même façon.

## Correspondances

| Firestore | PostgreSQL |
|---|---|
| `city_slug`, `city_name` | `associations.city_id`, ville créée si besoin |
| `is_verified` | ignoré par défaut : **tout arrive en attente**. `--publish-verified` publie les fiches marquées vérifiées, à la date de l'import. |
| `frequency`, `day_of_week`, `time`, `schedule`, `products` | une distribution |
| `day_of_week` et `time` sans ambiguïté, chaque semaine | un horaire d'ouverture en plus |
| `zip_code` numérique | texte de cinq chiffres |
| `image` | `logo_url`, seulement en `https` |
| suggestions | reprises avec leur statut et leur date, sans `uid` |
| `rate_limits` | non repris |

Le type d'aide n'existait pas : il est **déduit du texte** et chaque déduction figure dans les avertissements.

## Bascule conseillée

1. Importer, puis vérifier chaque fiche auprès de l'association avant de la publier.
2. Mettre le site en ligne avec l'API.
3. Refaire un export et un import pour les dernières suggestions.
4. Retirer l'application Android quand le site la remplace, puis archiver le projet Firebase. Ne rien supprimer avant d'avoir une sauvegarde.

## État

L'importeur est testé avec `nancy.json` et des documents invalides. L'export n'a **pas encore été lancé** sur le projet Firebase réel.
