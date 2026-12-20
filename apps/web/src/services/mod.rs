//! Accès aux données et au navigateur. Les pages ne connaissent ni `fetch`,
//! ni les fixtures, ni `localStorage`.

pub mod admin;
mod admin_demo;
pub mod device;
pub mod directory;
pub mod favorites;
mod http;
pub mod local;
pub mod mail;
pub mod map;
pub mod registrations;
pub mod theme;
pub mod time;

/// Adresse de l'API, fixée à la compilation par `DISTRUP_API_URL` (par exemple
/// `/api/v1`). Absente, le site fonctionne en démonstration autonome.
pub const API_URL: Option<&str> = option_env!("DISTRUP_API_URL");

pub const fn is_demo() -> bool {
    API_URL.is_none()
}

/// Laisse les fixtures et l'API partager la même signature.
pub type Reply<T> = Result<T, distrup_shared::ApiError>;

pub fn not_found() -> distrup_shared::ApiError {
    distrup_shared::ApiError::new("not_found", "Cette page n'existe pas ou plus.")
}
