//! API HTTP de Distrup : un monolithe modulaire.
//!
//! `routes` associe les URL aux `handlers`, qui décodent la requête et
//! délèguent aux `services` (règles, transactions, journal), lesquels
//! utilisent les dépôts de `distrup-database`.

mod error;
mod extract;
mod handlers {
    pub mod admin;
    pub mod auth;
    pub mod public;
}
mod middleware {
    pub mod auth;
    pub mod origin;
    pub mod rate_limit;
}
mod routes;
pub mod services {
    pub mod auth;
    pub mod demo;
    pub mod directory;
    pub mod maintenance;
    pub mod moderation;
}
mod state;

pub use routes::router;
pub use state::AppState;
