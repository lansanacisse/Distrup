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

Les données sont stockées dans **Cloud Firestore**. La configuration Firebase est injectée au build via `dart-define` (pas de `google-services.json` à versionner). Les valeurs se trouvent dans la console Firebase, rubrique *Paramètres du projet > Vos applications > Android*.

```bash
flutter run   --dart-define=FIREBASE_API_KEY=...   --dart-define=FIREBASE_APP_ID=1:...:android:...   --dart-define=FIREBASE_MESSAGING_SENDER_ID=...   --dart-define=FIREBASE_PROJECT_ID=...
```

## Base de données

| Collection | Contenu | Accès client |
|---|---|---|
| `cities/{slug}` | `name`, `slug` | lecture |
| `associations/{id}` | `name`, `city_slug`, `city_name`, `is_verified`, `description`, `address`, `zip_code`, `latitude`, `longitude`, `frequency` (`weekly`/`monthly`), `day_of_week`, `time`, `schedule`, `image` (https), `website`, `products` (liste) | lecture si `is_verified == true` |
| `suggestions/{id}` | formulaire « Suggérer » + `uid`, `status`, `submitted_at` | création seule |
| `rate_limits/{uid}` | dernier envoi d’un utilisateur | écrit avec la suggestion |

Les villes et associations s’ajoutent depuis la console Firebase. Une association n’apparaît dans l’app que si `is_verified` vaut `true`. Sans ville en base, l’app affiche la liste de secours `lib/constants/cities.dart` (le `slug` doit correspondre à `city_slug`).

L’envoi d’une suggestion connecte l’utilisateur **anonymement** (Firebase Auth). Les règles (`firestore.rules`) imposent 2 minutes entre deux envois par utilisateur et valident chaque champ.

Déployer règles et index :

```bash
npx firebase-tools deploy --only firestore --project <id-du-projet>
```

## Tests

```bash
flutter analyze
flutter test

# Règles Firestore (émulateur, Java 21+ requis)
cd firestore-tests && npm ci && npm test
```

La CI GitHub Actions (`.github/workflows/ci.yml`) lance l’analyse, les tests Flutter et les tests des règles à chaque push et pull request.
