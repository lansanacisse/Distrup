use crate::error::AppError;
use axum::{
    Json,
    extract::{FromRequest, FromRequestParts, Path, Query, Request},
    http::request::Parts,
};
use distrup_shared::Form;
use serde::de::DeserializeOwned;

/// Corps JSON, avec les erreurs au format de l'API.
pub struct Body<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Body<T> {
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, AppError> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => {
                tracing::debug!(%rejection, "corps refusé");
                Err(AppError::BadRequest(
                    "La requête est illisible ou trop volumineuse.".into(),
                ))
            }
        }
    }
}

/// Formulaire JSON nettoyé et validé.
pub struct Valid<T>(pub T);

impl<T: DeserializeOwned + Form, S: Send + Sync> FromRequest<S> for Valid<T> {
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, AppError> {
        let Body(form) = Body::<T>::from_request(request, state).await?;
        form.checked().map(Self).map_err(AppError::Invalid)
    }
}

pub struct Params<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequestParts<S> for Params<T> {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, AppError> {
        Query::<T>::from_request_parts(parts, state)
            .await
            .map(|Query(value)| Self(value))
            .map_err(|_| AppError::BadRequest("Un paramètre de recherche est invalide.".into()))
    }
}

/// Segment d'URL. Illisible, il désigne une ressource qui n'existe pas.
pub struct Segment<T>(pub T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for Segment<T> {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, AppError> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(value)| Self(value))
            .map_err(|_| AppError::NotFound)
    }
}
