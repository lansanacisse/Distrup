use crate::{
    error::AppResult,
    extract::Body,
    middleware::auth::Session,
    services::auth::{self, SESSION_COOKIE, SESSION_HOURS},
    state::AppState,
};
use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, Expiration, SameSite},
};
use distrup_database::repositories::admins::Admin;
use distrup_shared::{AdminSession, LoginInput};

/// Cookie invisible du JavaScript, jamais envoyé depuis un autre site et
/// limité aux routes d'administration. Il disparaît avec le navigateur ; côté
/// serveur, la session expire après [`SESSION_HOURS`] heures.
fn session_cookie(value: String, secure: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, value))
        .path("/api/v1/admin")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .expires(Expiration::Session)
        .build()
}

fn describe(admin: Admin, token: &str) -> Json<AdminSession> {
    Json(AdminSession {
        email: admin.email,
        role: admin.role,
        csrf_token: auth::csrf_token(token),
    })
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Body(input): Body<LoginInput>,
) -> AppResult<(CookieJar, Json<AdminSession>)> {
    let (admin, token) = auth::login(&state.pool, input).await?;
    tracing::info!(hours = SESSION_HOURS, "session administrateur ouverte");
    let cookie = session_cookie(token.clone(), state.config.secure_cookies);
    Ok((jar.add(cookie), describe(admin, &token)))
}

pub async fn logout(
    State(state): State<AppState>,
    session: Session,
    jar: CookieJar,
) -> AppResult<(CookieJar, StatusCode)> {
    auth::logout(&state.pool, &session.admin, &session.token).await?;
    let expired = session_cookie(String::new(), state.config.secure_cookies);
    Ok((jar.remove(expired), StatusCode::NO_CONTENT))
}

/// Permet à l'interface de retrouver sa session après un rechargement.
pub async fn session(session: Session) -> Json<AdminSession> {
    describe(session.admin, &session.token)
}
