//! Refuse les requêtes modifiantes émises par un autre site.
//!
//! Complète le jeton CSRF : couvre aussi la connexion et les formulaires
//! publics, qui n'ont pas encore de session.

use crate::{error::AppError, state::AppState};
use axum::{
    extract::{Request, State},
    http::{HeaderMap, header},
    middleware::Next,
    response::Response,
};

fn is_allowed(headers: &HeaderMap, allowed: &[String]) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        // Absent hors navigateur (application mobile, curl) : sans cookie
        // ambiant, il n'y a pas de risque CSRF.
        return true;
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    if allowed.iter().any(|known| known == origin) {
        return true;
    }
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
    let origin_host = origin.split_once("://").map(|(_, host)| host);
    host.is_some() && origin_host == host
}

pub async fn check(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if !request.method().is_safe() && !is_allowed(request.headers(), &state.config.allowed_origins)
    {
        return Err(AppError::Forbidden);
    }
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins() {
        let allowed = ["https://distrup.example".to_owned()];
        let check = |origin: Option<&str>| {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, "api.example".parse().unwrap());
            if let Some(origin) = origin {
                headers.insert(header::ORIGIN, origin.parse().unwrap());
            }
            is_allowed(&headers, &allowed)
        };
        assert!(check(None));
        assert!(check(Some("https://distrup.example")));
        assert!(check(Some("https://api.example")));
        assert!(!check(Some("https://distrup.example.evil.test")));
        assert!(!check(Some("null")));
    }
}
