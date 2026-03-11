# foodCampus - Documentation complète

## Table des matières

1. [Vue d'ensemble du projet](#1-vue-densemble-du-projet)
2. [Structure du projet](#2-structure-du-projet)
3. [Environnement de développement](#3-environnement-de-développement)
4. [Connexion à la base de données Supabase](#4-connexion-à-la-base-de-données-supabase)
5. [Modifier les pages existantes](#5-modifier-les-pages-existantes)
6. [Créer une nouvelle page](#6-créer-une-nouvelle-page)
7. [Gérer les données](#7-gérer-les-données)
8. [Créer des entrées en base de données](#8-créer-des-entrées-en-base-de-données)
9. [Générer l'application finale](#9-générer-lapplication-finale)
10. [Déployer sur le Play Store](#10-déployer-sur-le-play-store)
11. [Référence des fichiers](#11-référence-des-fichiers)
12. [Dépannage](#12-dépannage)

---

## 1. Vue d'ensemble du projet

foodCampus est une application mobile Flutter qui permet aux étudiants de trouver des distributions alimentaires près de leur campus.

**Technologies utilisées :**

- Flutter / Dart : framework mobile multiplateforme
- Supabase : base de données PostgreSQL hébergée dans le cloud
- GoRouter : gestion de la navigation entre les pages
- SharedPreferences : stockage local sur le téléphone (favoris, ville choisie)

**Ce que fait l'application :**

- Onboarding : l'utilisateur choisit sa ville au premier lancement
- Accueil : liste des associations de distribution alimentaire
- Détail : informations complètes sur une association
- Favoris : associations sauvegardées localement
- Dons : points de collecte de nourriture
- Suggérer : formulaire pour proposer une nouvelle association

---

## 2. Structure du projet

```
/home/tandian/Bureau/dev/foodCampus/
|
|-- lib/                          <- Tout le code Dart de l'application
|   |-- main.dart                 <- Point d'entrée, configuration Supabase
|   |-- router.dart               <- Navigation entre les pages
|   |
|   |-- constants/
|   |   |-- theme.dart            <- Couleurs, polices, styles
|   |   |-- cities.dart           <- Liste des villes (fallback sans internet)
|   |
|   |-- models/
|   |   |-- association.dart      <- Structure de données d'une association
|   |
|   |-- screens/                  <- Les pages visibles par l'utilisateur
|   |   |-- onboarding_screen.dart
|   |   |-- home_screen.dart
|   |   |-- association_detail_screen.dart
|   |   |-- city_selector_screen.dart
|   |   |-- favorites_screen.dart
|   |   |-- suggest_screen.dart
|   |   |-- donations_screen.dart
|   |
|   |-- widgets/                  <- Composants réutilisables
|   |   |-- association_card.dart <- Carte d'une association
|   |   |-- app_logo.dart         <- Logo de l'application
|   |   |-- main_scaffold.dart    <- Barre de navigation en bas
|   |
|   |-- services/
|       |-- supabase_service.dart <- Toutes les requêtes à la base de données
|       |-- storage_service.dart  <- Lecture/écriture sur le téléphone
|
|-- pubspec.yaml                  <- Liste des dépendances (packages)
|-- android/                      <- Code natif Android (ne pas toucher)
|-- build/                        <- Fichiers compilés (ne pas toucher)
```

**Règle simple :** vous travaillerez presque exclusivement dans le dossier `lib/`.

---

## 3. Environnement de développement

### Lancer l'application en mode développement

```bash
# Aller dans le projet
cd ~/Bureau/dev/foodCampus

# Lancer sur le téléphone connecté (ou émulateur)
flutter run
```

### Commandes utiles pendant le développement

Une fois l'application lancée avec `flutter run`, dans le terminal :

| Touche | Action |
|--------|--------|
| `r` | Hot reload : recharge le code sans redémarrer (garde l'état) |
| `R` | Hot restart : redémarre l'application complètement |
| `q` | Quitter |

Le hot reload est instantané. Vous modifiez un fichier, vous sauvegardez, vous appuyez sur `r` et vous voyez le changement immédiatement.

### Vérifier que tout est installé

```bash
flutter doctor
```

### Lister les appareils disponibles

```bash
flutter devices
```

---

## 4. Connexion à la base de données Supabase

### Créer un projet Supabase

1. Aller sur https://supabase.com
2. Créer un compte gratuit
3. Cliquer sur "New project"
4. Choisir un nom (ex: foodCampus) et un mot de passe
5. Attendre 2 minutes que le projet se crée

### Récupérer les clés d'API

Dans votre tableau de bord Supabase :

1. Cliquer sur "Settings" (icône engrenage)
2. Cliquer sur "API"
3. Copier deux valeurs :
   - `Project URL` : ressemble à `https://abcdefgh.supabase.co`
   - `anon public` : une longue clé commençant par `eyJ...`

### Configurer l'application

Ouvrir le fichier `lib/main.dart` et remplacer les deux lignes :

```dart
const _supabaseUrl     = 'https://VOTRE_PROJECT_ID.supabase.co';
const _supabaseAnonKey = 'VOTRE_ANON_KEY';
```

Par vos vraies valeurs, par exemple :

```dart
const _supabaseUrl     = 'https://abcdefgh.supabase.co';
const _supabaseAnonKey = 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...';
```

### Créer les tables dans Supabase

Dans le tableau de bord Supabase, cliquer sur "SQL Editor" et exécuter ce script :

```sql
-- Table des villes
CREATE TABLE cities (
  id uuid DEFAULT gen_random_uuid() PRIMARY KEY,
  name text NOT NULL,
  slug text NOT NULL UNIQUE,
  created_at timestamptz DEFAULT now()
);

-- Table des associations
CREATE TABLE associations (
  id uuid DEFAULT gen_random_uuid() PRIMARY KEY,
  city_id uuid REFERENCES cities(id),
  name text NOT NULL,
  description text,
  address text,
  zip_code text,
  latitude double precision,
  longitude double precision,
  frequency text,
  day_of_week text,
  time text,
  schedule text,
  image text,
  products text[],
  requirements text,
  capacity integer,
  registration_url text,
  contact text,
  email text,
  phone text,
  is_verified boolean DEFAULT false,
  created_at timestamptz DEFAULT now()
);

-- Table des suggestions
CREATE TABLE suggestions (
  id uuid DEFAULT gen_random_uuid() PRIMARY KEY,
  name text NOT NULL,
  description text,
  city text,
  contact text,
  status text DEFAULT 'pending',
  submitted_at timestamptz DEFAULT now()
);

-- Activer la lecture publique (Row Level Security)
ALTER TABLE cities ENABLE ROW LEVEL SECURITY;
ALTER TABLE associations ENABLE ROW LEVEL SECURITY;
ALTER TABLE suggestions ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Lecture publique" ON cities FOR SELECT USING (true);
CREATE POLICY "Lecture publique" ON associations FOR SELECT USING (true);
CREATE POLICY "Insertion publique" ON suggestions FOR INSERT WITH CHECK (true);
```

---

## 5. Modifier les pages existantes

### Principe général

Chaque page est un fichier `.dart` dans `lib/screens/`. Une page Flutter est une classe avec une méthode `build()` qui retourne l'interface graphique.

Structure type d'une page :

```dart
class MaPage extends StatefulWidget {
  @override
  State<MaPage> createState() => _MaPageState();
}

class _MaPageState extends State<MaPage> {
  // Variables de la page
  String monTexte = 'Bonjour';

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Text(monTexte),  // <- Interface graphique ici
    );
  }
}
```

### Modifier un texte

Dans `lib/screens/home_screen.dart`, cherchez le texte que vous voulez changer et modifiez-le directement. Par exemple pour changer le sous-titre :

Avant :
```dart
Text("L'aide alimentaire étudiante,\naccessible en un instant."),
```

Après :
```dart
Text("Trouvez une aide alimentaire\nprès de chez vous."),
```

### Modifier une couleur

Toutes les couleurs sont définies dans `lib/constants/theme.dart` :

```dart
class AppColors {
  static const terracotta = Color(0xFFE07856);  // couleur principale (orange)
  static const sage       = Color(0xFF9CA986);  // couleur secondaire (vert)
  static const cream      = Color(0xFFFAF8F5);  // fond de l'application
  static const white      = Color(0xFFFFFFFF);
  static const darkGray   = Color(0xFF2D2D2D);  // texte principal
  static const warmGray   = Color(0xFF8A8A8A);  // texte secondaire
}
```

Pour changer la couleur principale, modifiez la valeur hexadécimale de `terracotta`. Les codes couleur hexadécimaux se trouvent sur https://colorpicker.me.

Format : `Color(0xFF` + code hex sans le `#` + `)`.

Exemple pour du bleu `#3B82F6` : `Color(0xFF3B82F6)`.

### Modifier la barre de navigation

La barre en bas est dans `lib/widgets/main_scaffold.dart` :

```dart
static const _tabs = [
  _Tab(path: '/home',      emoji: '🏠', label: 'Accueil'),
  _Tab(path: '/donations', emoji: '🎁', label: 'Dons'),
  _Tab(path: '/favorites', emoji: '❤️', label: 'Favoris'),
  _Tab(path: '/suggest',   emoji: '➕', label: 'Suggérer'),
];
```

Modifiez `label` pour changer le texte, `emoji` pour changer l'icône.

### Modifier la page d'accueil

Fichier : `lib/screens/home_screen.dart`

Sections importantes :

- `_buildHeader()` : le logo, le titre, le sélecteur de ville
- `_buildSearchBar()` : la barre de recherche
- `_buildFilterSection()` : les filtres par fréquence
- `_buildEmpty()` : l'état vide quand aucune association n'est trouvée

### Modifier la page de détail d'une association

Fichier : `lib/screens/association_detail_screen.dart`

Pour ajouter un nouveau champ d'information, utilisez la méthode `_infoCard` :

```dart
_infoCard(
  Icons.info_outline,     // icone Material Design
  'Mon nouveau champ',    // titre
  AppColors.sage,         // couleur de l'icone
  monTexte,               // valeur affichée
),
```

### Modifier les points de collecte (Donations)

Fichier : `lib/screens/donations_screen.dart`

Les données sont codées en dur dans ce fichier (pas de base de données). Pour ajouter un point de collecte, ajoutez une entrée dans la liste `_points` :

```dart
DonationPoint(
  id: '5',
  name: 'Mon nouveau point de collecte',
  address: '5 rue Exemple',
  city: 'Paris 10e',
  accepts: ['Conserves', 'Pâtes', 'Riz'],
  schedule: 'Lun-Ven : 10h-18h',
  image: 'https://images.unsplash.com/photo-XXXXX?w=600',
  open: true,
),
```

---

## 6. Créer une nouvelle page

### Etape 1 : Créer le fichier de la page

Créer `lib/screens/ma_nouvelle_page.dart` :

```dart
import 'package:flutter/material.dart';
import '../constants/theme.dart';

class MaNouvellePageScreen extends StatelessWidget {
  const MaNouvellePageScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'Ma nouvelle page',
                style: AppTextStyles.fraunces(size: 28, weight: FontWeight.w600),
              ),
              const SizedBox(height: 12),
              Text(
                'Contenu de la page.',
                style: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
```

### Etape 2 : Ajouter la route dans router.dart

Ouvrir `lib/router.dart` et ajouter :

```dart
import 'screens/ma_nouvelle_page.dart';  // <- ajouter cet import en haut

// Dans ShellRoute > routes, ajouter :
GoRoute(path: '/ma-page', builder: (_, __) => const MaNouvellePageScreen()),
```

### Etape 3 : Ajouter l'onglet dans la navigation

Dans `lib/widgets/main_scaffold.dart` :

```dart
static const _tabs = [
  _Tab(path: '/home',      emoji: '🏠', label: 'Accueil'),
  _Tab(path: '/donations', emoji: '🎁', label: 'Dons'),
  _Tab(path: '/favorites', emoji: '❤️', label: 'Favoris'),
  _Tab(path: '/suggest',   emoji: '➕', label: 'Suggérer'),
  _Tab(path: '/ma-page',   emoji: '📋', label: 'Ma page'),  // <- ajouter ici
];
```

### Naviguer vers une page sans onglet

Pour naviguer depuis un bouton sans ajouter d'onglet :

```dart
import 'package:go_router/go_router.dart';

// Dans un bouton :
ElevatedButton(
  onPressed: () => context.push('/ma-page'),
  child: Text('Aller vers ma page'),
),

// Pour revenir en arrière :
ElevatedButton(
  onPressed: () => context.pop(),
  child: Text('Retour'),
),
```

---

## 7. Gérer les données

### Comment fonctionne le flux de données

```
Supabase (cloud)
      |
      v
supabase_service.dart  <- fait les requêtes SQL
      |
      v
Screen (page)          <- affiche les données
```

### Lire des données depuis Supabase

Toutes les requêtes sont dans `lib/services/supabase_service.dart`.

Pour ajouter une nouvelle requête, voici le modèle :

```dart
// Récupérer toutes les entrées d'une table
static Future<List<Map<String, dynamic>>> getMaDonnee() async {
  final response = await _client
      .from('ma_table')           // nom de la table dans Supabase
      .select()                    // sélectionner toutes les colonnes
      .order('name');              // trier par nom
  return List<Map<String, dynamic>>.from(response as List);
}

// Récupérer avec un filtre
static Future<List<Map<String, dynamic>>> getMaDonneeFiltree(String valeur) async {
  final response = await _client
      .from('ma_table')
      .select()
      .eq('ma_colonne', valeur)   // WHERE ma_colonne = valeur
      .order('created_at');
  return List<Map<String, dynamic>>.from(response as List);
}
```

### Utiliser les données dans une page

```dart
class MaPageState extends State<MaPage> {
  List<Map<String, dynamic>> _donnees = [];
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _charger();
  }

  Future<void> _charger() async {
    final data = await SupabaseService.getMaDonnee();
    setState(() {
      _donnees = data;
      _loading = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const CircularProgressIndicator(color: AppColors.terracotta);
    }
    return ListView.builder(
      itemCount: _donnees.length,
      itemBuilder: (_, i) => Text(_donnees[i]['name'] as String),
    );
  }
}
```

### Insérer des données depuis l'application

```dart
static Future<void> insererDonnee(Map<String, dynamic> data) async {
  await _client.from('ma_table').insert(data);
}

// Appel depuis une page :
await SupabaseService.insererDonnee({
  'name': 'Mon association',
  'city': 'Paris',
  'created_at': DateTime.now().toIso8601String(),
});
```

### Mettre à jour des données

```dart
static Future<void> mettreAJour(String id, Map<String, dynamic> data) async {
  await _client
      .from('ma_table')
      .update(data)
      .eq('id', id);
}
```

### Supprimer des données

```dart
static Future<void> supprimer(String id) async {
  await _client
      .from('ma_table')
      .delete()
      .eq('id', id);
}
```

---

## 8. Créer des entrées en base de données

### Via l'interface Supabase (recommandé pour débuter)

1. Aller sur https://supabase.com et ouvrir votre projet
2. Cliquer sur "Table Editor" dans le menu gauche
3. Sélectionner la table (ex: `cities`)
4. Cliquer sur "Insert row"
5. Remplir les champs et valider

### Ajouter des villes

Dans la table `cities`, insérer :

| name | slug |
|------|------|
| Paris | paris |
| Lyon | lyon |
| Marseille | marseille |

### Ajouter une association

Dans la table `associations`, les champs importants :

| Champ | Description | Exemple |
|-------|-------------|---------|
| city_id | L'UUID de la ville (copier depuis la table cities) | `550e8400-e29b-41d4-a716...` |
| name | Nom de l'association | Les Restos du Coeur |
| description | Description courte | Distribution alimentaire hebdomadaire |
| address | Adresse complète | 12 rue de Belleville |
| zip_code | Code postal | 75020 |
| frequency | Fréquence : `daily`, `weekly`, `biweekly`, `monthly` | weekly |
| day_of_week | Jour de distribution | Mercredi |
| time | Horaire | 14h-17h |
| image | URL d'une photo (Unsplash ou autre) | https://images.unsplash.com/... |
| products | Tableau de produits (format PostgreSQL) | `{Fruits,Légumes,Conserves}` |
| is_verified | Afficher dans l'app : true ou false | true |
| phone | Numéro de téléphone | 01 42 45 67 89 |
| email | Email de contact | contact@asso.fr |
| capacity | Nombre de personnes accueillies | 50 |

### Via SQL (pour insérer plusieurs entrées à la fois)

Dans Supabase > SQL Editor :

```sql
-- Insérer une ville
INSERT INTO cities (name, slug) VALUES ('Bordeaux', 'bordeaux');

-- Insérer une association
INSERT INTO associations (
  city_id,
  name,
  description,
  address,
  zip_code,
  frequency,
  day_of_week,
  time,
  is_verified,
  products
) VALUES (
  (SELECT id FROM cities WHERE slug = 'bordeaux'),
  'Association Solidaire Bordeaux',
  'Distribution hebdomadaire de produits frais',
  '5 place Gambetta',
  '33000',
  'weekly',
  'Jeudi',
  '15h-18h',
  true,
  ARRAY['Fruits', 'Légumes', 'Pain']
);
```

### Images pour les associations

Utilisez des images gratuites depuis Unsplash. Format d'URL recommandé :

```
https://images.unsplash.com/photo-IDENTIFIANT?w=600&q=80
```

Exemple d'identifiants utilisables :
- `photo-1488459716781-31db52582fe9` : marché alimentaire
- `photo-1542838132-92c53300491e` : légumes
- `photo-1498837167922-ddd27525d352` : fruits

---

## 9. Générer l'application finale

### APK Android (pour partager ou installer manuellement)

```bash
cd ~/Bureau/dev/foodCampus

# Compiler l'APK en mode release (optimisé, plus petit, plus rapide)
flutter build apk --release

# L'APK se trouve ici :
# build/app/outputs/flutter-apk/app-release.apk
```

Vous pouvez envoyer ce fichier `.apk` par email ou WhatsApp pour l'installer sur n'importe quel Android.

Pour installer directement sur le téléphone connecté :

```bash
adb install build/app/outputs/flutter-apk/app-release.apk
```

### AAB Android (pour le Play Store)

Le Play Store exige le format AAB, pas APK :

```bash
flutter build appbundle --release

# Le fichier se trouve ici :
# build/app/outputs/bundle/release/app-release.aab
```

### Signer l'application (obligatoire pour le Play Store)

Avant de publier, vous devez signer l'application avec une clé unique.

**Etape 1 : Générer la clé de signature (une seule fois)**

```bash
keytool -genkey -v \
  -keystore ~/foodCampus-keystore.jks \
  -keyalg RSA \
  -keysize 2048 \
  -validity 10000 \
  -alias foodCampus
```

Répondez aux questions (nom, organisation, pays). Retenez bien le mot de passe choisi.

**Etape 2 : Configurer la signature dans le projet**

Créer le fichier `android/key.properties` :

```properties
storePassword=VOTRE_MOT_DE_PASSE
keyPassword=VOTRE_MOT_DE_PASSE
keyAlias=foodCampus
storeFile=/home/tandian/foodCampus-keystore.jks
```

Modifier `android/app/build.gradle.kts` pour lire ce fichier (cette étape nécessite de suivre la documentation officielle Flutter sur la signature).

**Etape 3 : Compiler signé**

```bash
flutter build appbundle --release
```

### Optimiser la taille de l'application

```bash
# Compiler pour une architecture spécifique (plus petit)
flutter build apk --release --target-platform android-arm64

# Séparer par architecture (recommandé pour Play Store)
flutter build apk --release --split-per-abi
```

---

## 10. Déployer sur le Play Store

### Prérequis

- Compte Google Play Console : https://play.google.com/console (frais uniques de 25 USD)
- Application signée avec un AAB release
- Icone 512x512 pixels PNG
- 2 captures d'écran minimum

### Configurer le nom et l'icone de l'application

Dans `android/app/src/main/AndroidManifest.xml`, modifier :

```xml
android:label="foodCampus"
```

Pour changer l'icone, remplacer les fichiers dans :

```
android/app/src/main/res/mipmap-hdpi/ic_launcher.png    (72x72)
android/app/src/main/res/mipmap-mdpi/ic_launcher.png    (48x48)
android/app/src/main/res/mipmap-xhdpi/ic_launcher.png   (96x96)
android/app/src/main/res/mipmap-xxhdpi/ic_launcher.png  (144x144)
android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png (192x192)
```

### Numéro de version

Dans `pubspec.yaml`, modifier la ligne version :

```yaml
version: 1.0.0+1
```

Format : `VERSION_LISIBLE+CODE_INTERNE`. Le code interne doit augmenter à chaque mise à jour publiée sur le Play Store.

Exemple pour une mise à jour :

```yaml
version: 1.1.0+2
```

---

## 11. Référence des fichiers

### lib/main.dart

Point d'entrée de l'application. Ne contient que l'initialisation de Supabase et le lancement de l'app. Modifiez uniquement les deux constantes de configuration Supabase.

### lib/router.dart

Déclare toutes les routes de navigation. Ajoutez une route ici chaque fois que vous créez une nouvelle page.

### lib/constants/theme.dart

Toutes les couleurs, styles de texte et constantes visuelles. Modifiez ce fichier pour changer l'apparence globale de l'application.

### lib/constants/cities.dart

Liste de villes codée en dur. Utilisée comme fallback si Supabase n'est pas accessible. Ajoutez des villes ici si vous n'avez pas encore de base de données.

### lib/models/association.dart

Définit la structure d'une association : tous ses champs et comment les lire depuis Supabase. Si vous ajoutez une colonne dans la table Supabase, ajoutez le champ correspondant ici.

### lib/services/supabase_service.dart

Toutes les requêtes à la base de données. C'est le seul fichier qui communique avec Supabase. Ajoutez ici vos nouvelles requêtes.

### lib/services/storage_service.dart

Lecture et écriture sur le téléphone (pas dans le cloud). Gère les favoris et la ville choisie. Utilise SharedPreferences.

### lib/widgets/association_card.dart

La carte qui s'affiche dans la liste des associations. Modifiez ce fichier pour changer l'apparence de chaque carte.

### lib/widgets/main_scaffold.dart

La barre de navigation en bas de l'écran. Modifiez la liste `_tabs` pour ajouter ou modifier les onglets.

---

## 12. Dépannage

### L'application ne se lance pas

```bash
flutter clean
flutter pub get
flutter run
```

### Erreur de compilation Dart

Lisez le message d'erreur : il indique le fichier et la ligne concernée. Les erreurs courantes sont :

- `undefined name 'X'` : import manquant en haut du fichier
- `The argument type 'X' can't be assigned` : mauvais type de données
- `Expected to find ')'` : parenthèse manquante

### Les données ne s'affichent pas

1. Vérifier les clés Supabase dans `main.dart`
2. Vérifier dans Supabase > Table Editor que les données existent
3. Vérifier que `is_verified = true` pour les associations
4. Vérifier les politiques RLS dans Supabase > Authentication > Policies

### L'émulateur est lent

Préférez tester sur votre téléphone physique. Branchez le câble USB, activez le débogage USB et lancez `flutter run`.

### Téléphone non détecté

```bash
adb kill-server
adb start-server
adb devices
```

Si le téléphone affiche "unauthorized", acceptez la popup de débogage USB sur le téléphone.

### Mettre à jour les dépendances

```bash
flutter pub upgrade
flutter pub get
```

### Voir les logs en temps réel

```bash
flutter run --verbose
```

Ou dans un terminal séparé pendant que l'app tourne :

```bash
adb logcat | grep flutter
```