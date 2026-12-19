//! Appels à l'API Axum.

use super::Reply;
use distrup_shared::{ApiError, CSRF_HEADER};
use gloo_net::http::{Method, RequestBuilder, Response};
use serde::{Serialize, de::DeserializeOwned};
use std::cell::RefCell;

thread_local! {
    /// Jeton CSRF de la session ouverte, gardé en mémoire uniquement.
    static CSRF: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn set_csrf(token: Option<String>) {
    CSRF.set(token);
}

fn unreachable(_: gloo_net::Error) -> ApiError {
    ApiError::new(
        "network",
        "Impossible de joindre Distrup. Vérifiez votre connexion puis réessayez.",
    )
}

async fn send(base: &str, method: Method, path: &str, body: Option<String>) -> Reply<Response> {
    let mut builder = RequestBuilder::new(&format!("{base}{path}")).method(method);
    if let Some(token) = CSRF.with_borrow(Clone::clone) {
        builder = builder.header(CSRF_HEADER, &token);
    }
    let request = match body {
        Some(body) => builder
            .header("Content-Type", "application/json")
            .body(body),
        None => builder.build(),
    }
    .map_err(unreachable)?;
    let response = request.send().await.map_err(unreachable)?;
    if response.ok() {
        Ok(response)
    } else {
        Err(response.json().await.unwrap_or_else(unreachable))
    }
}

pub async fn get<T: DeserializeOwned>(base: &str, path: &str) -> Reply<T> {
    send(base, Method::GET, path, None)
        .await?
        .json()
        .await
        .map_err(unreachable)
}

fn encode(body: &impl Serialize) -> Reply<Option<String>> {
    serde_json::to_string(body)
        .map(Some)
        .map_err(|error| ApiError::new("client", error.to_string()))
}

/// Requête dont seule la réussite importe.
pub async fn submit(base: &str, method: Method, path: &str, body: &impl Serialize) -> Reply<()> {
    send(base, method, path, encode(body)?).await.map(|_| ())
}

/// Requête dont la réponse est lue.
pub async fn exchange<T: DeserializeOwned>(
    base: &str,
    method: Method,
    path: &str,
    body: &impl Serialize,
) -> Reply<T> {
    send(base, method, path, encode(body)?)
        .await?
        .json()
        .await
        .map_err(unreachable)
}
