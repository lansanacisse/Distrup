use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use distrup_database::DbError;
use distrup_shared::ApiError;
use std::collections::BTreeMap;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug)]
pub enum AppError {
    Invalid(BTreeMap<String, String>),
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict(String),
    TooManyRequests,
    Internal(String),
}

impl AppError {
    pub fn field(name: &str, message: &str) -> Self {
        Self::Invalid(BTreeMap::from([(name.to_owned(), message.to_owned())]))
    }

    pub fn internal(error: impl std::fmt::Display) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<DbError> for AppError {
    fn from(error: DbError) -> Self {
        match error {
            DbError::NotFound => Self::NotFound,
            DbError::Conflict(constraint) if constraint.ends_with("slug_key") => Self::field(
                "slug",
                "Cette adresse est déjà utilisée par une autre fiche.",
            ),
            DbError::Conflict(_) => {
                Self::Conflict("Cette opération a déjà été faite ou crée un doublon.".into())
            }
            DbError::Rejected(constraint) => {
                tracing::warn!(constraint, "donnée refusée par la base");
                Self::BadRequest("Ces informations sont incohérentes.".into())
            }
            other => Self::internal(other),
        }
    }
}

impl From<distrup_database::sqlx::Error> for AppError {
    fn from(error: distrup_database::sqlx::Error) -> Self {
        DbError::from(error).into()
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            Self::Invalid(fields) => (StatusCode::UNPROCESSABLE_ENTITY, ApiError::invalid(fields)),
            Self::BadRequest(message) => (
                StatusCode::BAD_REQUEST,
                ApiError::new("bad_request", message),
            ),
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                ApiError::new(
                    "unauthorized",
                    "Connexion requise ou identifiants incorrects.",
                ),
            ),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                ApiError::new("forbidden", "Vous n'avez pas accès à cette opération."),
            ),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                ApiError::new("not_found", "Cette ressource n'existe pas."),
            ),
            Self::Conflict(message) => (StatusCode::CONFLICT, ApiError::new("conflict", message)),
            Self::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                ApiError::new(
                    "rate_limited",
                    "Trop de demandes. Réessayez dans quelques minutes.",
                ),
            ),
            // Le détail reste dans les journaux du serveur.
            Self::Internal(detail) => {
                tracing::error!(detail, "erreur interne");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ApiError::new("internal", "Une erreur est survenue. Réessayez plus tard."),
                )
            }
        };
        (status, Json(body)).into_response()
    }
}
