# FoodCampus

L'aide alimentaire étudiante, accessible en un instant.

---

## Philosophie

La précarité alimentaire touche aujourd'hui plus d'un étudiant sur cinq en France. Pourtant, les associations qui distribuent de la nourriture gratuitement sont souvent méconnues, dispersées, difficiles à trouver. FoodCampus est né d'une conviction simple : l'information doit circuler librement, et aucun étudiant ne devrait ignorer qu'une aide existe près de chez lui.

L'application ne se substitue pas aux associations. Elle les rend visibles.

---

## Ce que fait FoodCampus

- Recenser les distributions alimentaires étudiantes par ville
- Afficher les horaires, adresses et conditions d'accès
- Permettre à chacun de sauvegarder ses associations favorites
- Indiquer les points de collecte pour ceux qui souhaitent donner
- Offrir un formulaire simple pour signaler une association manquante

---

## Stack technique

- Flutter / Dart — application mobile Android et iOS
- Supabase — base de données PostgreSQL hébergée
- GoRouter — navigation
- SharedPreferences — stockage local des favoris

---

## Lancer le projet

```bash
# Installer les dépendances
flutter pub get

# Configurer les clés Supabase dans lib/main.dart
# const _supabaseUrl     = 'https://VOTRE_PROJECT_ID.supabase.co';
# const _supabaseAnonKey = 'VOTRE_ANON_KEY';

# Lancer sur téléphone connecté
flutter run

# Compiler un APK
flutter build apk --release
```

---

## Structure

```
lib/
├── main.dart               # Point d'entrée et configuration Supabase
├── router.dart             # Navigation
├── constants/              # Couleurs, typographie, villes
├── models/                 # Structure des données
├── screens/                # Pages de l'application
├── widgets/                # Composants réutilisables
└── services/               # Requêtes Supabase et stockage local
```

---

## Contribuer

Les suggestions d'associations manquantes peuvent être soumises directement depuis l'application. Pour contribuer au code, ouvrez une issue ou une pull request.