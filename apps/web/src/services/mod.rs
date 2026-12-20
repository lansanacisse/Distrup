//! Accès aux données et au navigateur. Les pages ne connaissent ni `fetch`,
//! ni les fixtures, ni `localStorage`.

pub mod admin;
pub mod device;
pub mod directory;
pub mod favorites;
mod http;
pub mod leave;
pub mod local;
pub mod mail;
pub mod map;
pub mod registrations;
mod supabase;
pub mod theme;
pub mod time;

/// Adresse de l'API Rust, fixée à la compilation par `DISTRUP_API_URL` (par
/// exemple `/api/v1`). Absente, comme sur GitHub Pages, le site lit l'annuaire
/// dans Supabase.
pub const API_URL: Option<&str> = option_env!("DISTRUP_API_URL");

/// Sans API, les propositions et les signalements partent par e-mail.
pub const fn is_static() -> bool {
    API_URL.is_none()
}

pub type Reply<T> = Result<T, distrup_shared::ApiError>;

pub fn not_found() -> distrup_shared::ApiError {
    distrup_shared::ApiError::new("not_found", "Cette page n'existe pas ou plus.")
}
