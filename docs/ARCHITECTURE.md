# Architecture

```mermaid
flowchart LR
  subgraph Navigateur
    web["apps/web<br/>Leptos, WebAssembly"]
  end
  web -- démonstration --> fixtures["fixtures/annuaire.json<br/>inclus dans le .wasm"]
  web -- "DISTRUP_API_URL" --> caddy[Caddy]
  caddy --> api["crates/api<br/>Axum"]
  api --> db[("PostgreSQL")]
  importer["crates/importer"] --> db
  firestore[("Firestore")] -. "export.js, lecture seule" .-> importer
```

## Dépendances entre crates

`domain` ne dépend de rien. `shared` s'appuie dessus et décrit tout ce qui passe entre le site et l'API. `database` contient le SQL, `api` les cas d'usage. Le site n'utilise que `domain` et `shared`.

Un formulaire est donc validé par **le même code** dans le navigateur, pour répondre vite, et sur le serveur, qui seul fait foi.

## Frontend

- `services/` : seul endroit qui connaît l'origine des données. `directory` (annuaire) et `admin` choisissent à la compilation entre l'API et la démonstration.
- `services/favorites.rs` : trait `FavoritesStore`. Un compte utilisateur fournirait une seconde implémentation, sans changer les pages.
- `components/`, `layouts/`, `pages/` : l'interface. Le layout public et celui de l'administration sont séparés.
- `styles/main.css` : couleurs, polices et composants. Les jetons de `@theme` serviront de référence à une future application mobile.

### Pourquoi un rendu dans le navigateur

GitHub Pages n'exécute aucun serveur. Les pages sont des composants Leptos ordinaires et les données passent par des ressources asynchrones : passer au rendu serveur demandera de remplacer `LocalResource` par `Resource`, l'accès direct à `localStorage` et le point d'entrée, pas les pages.

### Un piège de `view!`

Dans une valeur d'attribut, `>` est lu comme la fin de la balise. Calculez la valeur avant `view!`, ou entourez-la d'accolades.

## Backend

`handlers` traduit HTTP, `services` porte les règles et les transactions, `repositories` le SQL. Chaque écriture d'un administrateur et sa trace dans l'historique sont dans la même transaction.

Un seul exemplaire de l'API est prévu : les compteurs anti-abus sont en mémoire. Pour en lancer plusieurs, il faudra les partager.

## Vers le mobile

L'API est versionnée (`/api/v1`) et renvoie du JSON. Une application pourra la consommer ; si elle est en Rust, elle réutilisera `domain` et `shared`. Les sessions d'administration reposent sur un cookie de navigateur : une application aurait besoin d'un autre mode d'authentification.
