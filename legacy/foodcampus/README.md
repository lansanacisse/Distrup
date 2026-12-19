# foodCampus, l'ancienne application (Flutter et Firebase)

> Conservée pendant la migration. Le projet actuel est décrit dans le [README principal](../../README.md). Les commandes ci-dessous se lancent depuis ce dossier.

L'aide alimentaire étudiante, accessible en un instant.


La précarité alimentaire touche aujourd'hui plus d'un étudiant sur cinq en France. Pourtant, les associations qui distribuent de la nourriture gratuitement sont souvent méconnues, dispersées, difficiles à trouver. Distrup est né d'une conviction simple : l'information doit circuler librement, et aucun étudiant ne devrait ignorer qu'une aide existe près de chez lui.

L'application ne se substitue pas aux associations. Elle les rend visibles.



## Ce que fait Distrup

- Recenser les distributions alimentaires étudiantes par ville
- Afficher les horaires, adresses et conditions d'accès
- Permettre à chacun de sauvegarder ses associations favorites
- Indiquer les points de collecte pour ceux qui souhaitent donner
- Offrir un formulaire simple pour signaler une association manquante



## Contribuer

Les suggestions d'associations manquantes peuvent être soumises directement depuis l'application. Pour contribuer au code, ouvrez une issue ou une pull request.


## Architecture

- **App** : Flutter (Android), `lib/`
- **Données** : Cloud Firestore, avec un schéma documenté dans [`firebase/schema.md`](firebase/schema.md)
- **Sécurité** : [`firestore.rules`](firestore.rules), Firebase Auth anonyme pour les suggestions, App Check (Play Integrity)
- **Outils** : [`firebase/`](firebase/) contient l’émulateur, les tests des règles, l’initialisation des villes et le contrôle des données

## Configuration

La configuration Firebase est injectée au build par `--dart-define`. Aucun `google-services.json` n’est lu par l’app ni versionné.

1. Téléchargez `google-services.json` depuis la console Firebase (*Paramètres du projet > Vos applications > Android*, package `com.lansanacisse.foodcampus`).
2. Recopiez ses valeurs dans `firebase.env.json` à la racine, sur le modèle de `firebase.env.example.json`. Ce fichier est ignoré par git.
   - `FIREBASE_API_KEY` = `client[0].api_key[0].current_key`
   - `FIREBASE_APP_ID` = `client[0].client_info.mobilesdk_app_id`
   - `FIREBASE_MESSAGING_SENDER_ID` = `project_info.project_number`
   - `FIREBASE_PROJECT_ID` = `project_info.project_id`
3. Lancez l’app :

```bash
flutter run --dart-define-from-file=firebase.env.json
```

Projet de développement actuel : `devfoodcampus` (projet par défaut dans `.firebaserc`).

Sans ces valeurs, l’app affiche un écran « Configuration Firebase manquante ».

### Mise en place d’un projet Firebase

1. Créez le projet, puis ajoutez une application Android (`com.lansanacisse.foodcampus`).
2. Créez la base **Firestore** en mode production. Choisissez la région une fois pour toutes, par exemple `eur3` (Europe).
3. Dans **Authentication**, activez le fournisseur **Anonyme**.
4. Déployez les règles et l’index : `cd firebase && npm ci && npm run deploy:rules -- --project=<id>`.
5. Créez les villes : `npm run seed -- --project=<id>`.
6. Ajoutez les associations dans la console en suivant [`firebase/schema.md`](firebase/schema.md), puis vérifiez-les avec `npm run check-data -- --project=<id>`.
7. Configurez **App Check** : fournisseur Play Integrity, avec l’empreinte SHA-256 de la clé de signature. Activez l’application stricte pour Firestore et Authentication une fois l’app publiée.
   En debug, l’app utilise le fournisseur de débogage : enregistrez le jeton affiché dans les logs dans la console App Check.

## Tests

```bash
flutter analyze
flutter test

# Règles Firestore, cohérence du schéma, scripts (émulateur, Java 21+)
cd firebase && npm ci && npm test
```

La CI GitHub Actions (`.github/workflows/ci.yml`) lance tout cela à chaque push et pull request.
