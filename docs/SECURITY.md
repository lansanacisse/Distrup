# Sécurité et données personnelles

## Protections de l'API Rust

| Risque | Protection |
|---|---|
| Publication non vérifiée | Une suggestion ne crée jamais de fiche publique. La base refuse une fiche publiée sans date de vérification. |
| Injection SQL | Requêtes paramétrées uniquement ; SQLx 0.9 n'accepte que du SQL statique. |
| XSS | Leptos échappe tout le texte, la carte construit ses bulles en DOM, CSP stricte, liens limités à `http(s)`, images à `https`. |
| CSRF | Cookie `SameSite=Strict`, jeton lié à la session, contrôle de l'en-tête `Origin`. |
| Vol de session | Cookie `HttpOnly` et `Secure`, limité à `/api/v1/admin`, expiration après 8 h. La base ne contient que l'empreinte du jeton. |
| Mots de passe | Argon2id, 12 caractères au moins. Un e-mail inconnu prend le même temps qu'un mot de passe faux. |
| Force brute, abus | Par adresse IP : 5 connexions par 15 min, 5 envois de formulaire par 10 min, 300 requêtes par minute. Champ piège contre les robots. |
| Corps volumineux | 16 Ko pour les formulaires publics, 256 Ko pour l'administration. |
| Fuite d'information | Les erreurs internes sont journalisées, jamais renvoyées. |
| Traçabilité | Chaque action d'administration est enregistrée dans `audit_logs`. |

Aucun mot de passe n'existe dans le code. Le premier compte se crée sur le serveur avec `distrup-api create-admin`.

## Le site publié

Le site est statique et parle directement à [Supabase](SUPABASE.md) : ce sont les règles d'accès de la base qui protègent les données, pas le site. Elles sont testées dans `tests/supabase`. Les mots de passe sont vérifiés par Supabase. La session reste dans l'onglet (`sessionStorage`) et se termine quand on le ferme. La CSP n'autorise que l'adresse de la base. GitHub Pages ne permet pas d'envoyer des en-têtes ; la CSP est donc une balise `meta`, qui ne peut pas interdire l'affichage du site dans un cadre.

## Données personnelles

| Donnée | Usage | Conservation |
|---|---|---|
| Favoris, dernière ville | confort | navigateur uniquement |
| E-mail de contact (facultatif) | vérifier une information | effacé 90 jours après le traitement |
| Adresse IP | limiter les abus | mémoire de l'API, non enregistrée |
| E-mail des administrateurs | connexion | durée du compte |

Pas de compte visiteur, de publicité ni de mesure d'audience. L'annuaire vient de Supabase et les cartes d'OpenStreetMap, ce que la page de confidentialité indique. L'identifiant anonyme des anciennes suggestions Firestore n'est pas repris.

## À faire avant une mise en ligne réelle

- Compléter les mentions légales : identité de l'éditeur et de l'hébergeur.
- Relire la page de confidentialité selon l'hébergement choisi, journaux du serveur compris.
- Ajouter une double authentification si plusieurs personnes administrent le site.
- Suivre les failles des dépendances, par exemple avec `cargo audit`.

## Signaler une faille

Écrivez à contactreplay.dev@gmail.com plutôt que d'ouvrir une issue publique.
