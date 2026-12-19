# Audit de foodCampus

État du dépôt au commit `6c70397`, avant la migration. Le code audité est conservé dans [`legacy/foodcampus`](../legacy/foodcampus).

## Architecture

- Application **Flutter** pour Android, environ 2 300 lignes, navigation avec `go_router`.
- Données dans **Cloud Firestore**, lues directement par l'application.
- **Firebase Auth anonyme** et **App Check**, uniquement pour envoyer des suggestions.
- Favoris, dernière ville et fin de l'onboarding dans `shared_preferences`.
- Scripts Node d'administration dans `firebase/` : règles, schéma, initialisation, import, contrôle.
- Ni serveur, ni interface d'administration : tout passe par la console Firebase.

## Fonctionnalités et devenir

| Fonctionnalité | Dans Distrup |
|---|---|
| Onboarding | Remplacé par la page d'accueil : un site doit répondre tout de suite. Le message est repris dans « Comment ça marche ». |
| Choix de la ville, ville mémorisée | Conservé |
| Liste par ville, filtre par fréquence, recherche | Conservé ; ajout du type d'aide, de la catégorie et du code postal |
| Fiche d'une association | Conservée ; ajout des conditions d'accès, du téléphone, de la date de vérification |
| Favoris locaux | Conservés. Ceux de l'application Android ne sont pas transférables : ils n'existent que sur chaque téléphone. |
| Suggestion d'association | Conservée, avec une source obligatoire pour pouvoir vérifier |
| FAQ, confidentialité, soutien PayPal | Conservés : `/aide`, `/confidentialite`, `/a-propos` |
| Points de collecte | Retirés du site : Distrup ne recense que les distributions. La table et la route de l'API restent, pour ne perdre aucune donnée. |
| Application Android | Conservée telle quelle, tant que le site ne la remplace pas |

## Schéma Firestore

| Collection | Contenu |
|---|---|
| `cities/{slug}` | `name`, `slug` |
| `associations/{id}` | `name`, `city_slug`, `city_name`, `is_verified`, puis facultatifs : `frequency`, `description`, `address`, `zip_code`, `latitude`, `longitude`, `day_of_week`, `time`, `schedule`, `image`, `website`, `products` |
| `suggestions/{id}` | `name`, `city`, `frequency`, `address`, `day`, `time`, `description`, `uid`, `status`, `submitted_at` |
| `rate_limits/{uid}` | dernier envoi |

## Règles de sécurité

Elles sont strictes et testées : lecture des seules fiches vérifiées, aucune écriture publique hors suggestion, champs contrôlés, un envoi toutes les deux minutes par utilisateur.

## Problèmes relevés

1. **Anti-abus contournable** : la limite porte sur un compte anonyme, qu'on peut recréer à volonté. Distrup limite par adresse IP.
2. **Aucune administration** : valider une suggestion impose de recopier ses champs dans la console, sans trace.
3. **Schéma limité** : un seul créneau en texte libre par association, pas de type d'aide, de conditions, de téléphone ni de date de vérification.
4. **Nom de ville recopié** dans chaque association : renommer une ville demande de tout modifier.
5. **Données de Nancy à revérifier** : `firebase/data/nancy.json` cite ses sources mais signale des informations incertaines, alors que cinq fiches sur sept sont marquées `is_verified`.
6. **Réservé à Android**, alors que le besoin est ponctuel : un site évite l'installation.
7. **Restes de l'ancien nom** : identifiant `com.lansanacisse.foodcampus`, logo « fC ».
8. **Version de Flutter bloquée** à 3.41.4, les suivantes exigeant une migration Gradle.

## Conservé

Les règles Firestore, les scripts et leurs tests restent en place et continuent d'être contrôlés par la CI. Rien n'a été modifié dans Firebase.
