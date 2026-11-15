# foodCampus

L'aide alimentaire étudiante, accessible en un instant.


La précarité alimentaire touche aujourd'hui plus d'un étudiant sur cinq en France. Pourtant, les associations qui distribuent de la nourriture gratuitement sont souvent méconnues, dispersées, difficiles à trouver. foodCampus est né d'une conviction simple : l'information doit circuler librement, et aucun étudiant ne devrait ignorer qu'une aide existe près de chez lui.

L'application ne se substitue pas aux associations. Elle les rend visibles.



## Ce que fait foodCampus

- Recenser les distributions alimentaires étudiantes par ville
- Afficher les horaires, adresses et conditions d'accès
- Permettre à chacun de sauvegarder ses associations favorites
- Indiquer les points de collecte pour ceux qui souhaitent donner
- Offrir un formulaire simple pour signaler une association manquante



## Contribuer

Les suggestions d'associations manquantes peuvent être soumises directement depuis l'application. Pour contribuer au code, ouvrez une issue ou une pull request.


## Configuration

L'application lit maintenant la configuration Supabase au lancement via `dart-define`.

```bash
flutter run \
  --dart-define=SUPABASE_URL=https://qjvagpzxpzayddkeadxx.supabase.co \
  --dart-define=SUPABASE_ANON_KEY=your-anon-key
```

Le schéma Supabase du dépôt inclut aussi des garde-fous pour les suggestions et les URL d'associations.

## Base de données

Le schéma complet est versionné dans `supabase/migrations/` :

- `20260416120000_initial_schema.sql` : tables `cities`, `associations`, `suggestions`, contraintes et RLS
- `20260416121500_security_hardening.sql` : RPC `submit_suggestion` limitée en débit, garde-fous sur les URL

Les deux scripts sont idempotents. Pour les appliquer : `supabase db push` (ou les coller dans l'éditeur SQL dans cet ordre).

## Tests

```bash
flutter analyze
flutter test
```

La CI GitHub Actions (`.github/workflows/ci.yml`) lance l'analyse et les tests à chaque push et pull request.
