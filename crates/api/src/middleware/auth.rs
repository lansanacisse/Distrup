//! Authentification et droits des routes d'administration.

use crate::{
    error::AppError,
    services::auth::{self, SESSION_COOKIE},
    state::AppState,
};
use axum::{
    extract::{FromRequestParts, Request, State},
    http::request::Parts,
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;
use distrup_database::repositories::admins::{self, Admin};
use distrup_shared::CSRF_HEADER;

/// Session valide, déposée dans la requête par [`require_session`].
#[derive(Clone)]
pub struct Session {
    pub admin: Admin,
    pub token: String,
}

/// Barrière de toutes les routes `/admin` hormis la connexion : session
/// valable, et jeton CSRF pour tout ce qui modifie des données.
pub async fn require_session(
    State(state): State<AppState>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = jar
        .get(SESSION_COOKIE)
        .map(|cookie| cookie.value().to_owned())
        .ok_or(AppError::Unauthorized)?;
    let admin = admins::find_by_session(&state.pool, &auth::token_hash(&token))
        .await?
        .ok_or(AppError::Unauthorized)?;
    if !request.method().is_safe() {
        let sent = request
            .headers()
            .get(CSRF_HEADER)
            .map(|value| value.as_bytes())
            .unwrap_or_default();
        if !auth::constant_time_eq(sent, auth::csrf_token(&token).as_bytes()) {
            return Err(AppError::Forbidden);
        }
    }
    request.extensions_mut().insert(Session { admin, token });
    Ok(next.run(request).await)
}

impl<S: Send + Sync> FromRequestParts<S> for Session {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, AppError> {
        parts
            .extensions
            .get::<Session>()
            .cloned()
            .ok_or(AppError::Unauthorized)
    }
}

/// Session dont le rôle permet de modifier l'annuaire.
pub struct Editor(pub Admin);

impl<S: Send + Sync> FromRequestParts<S> for Editor {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, AppError> {
        let session = Session::from_request_parts(parts, state).await?;
        if session.admin.role.can_edit_directory() {
            Ok(Self(session.admin))
        } else {
            Err(AppError::Forbidden)
        }
    }
}
