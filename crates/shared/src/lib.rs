//! Contrat JSON entre l'API Axum et ses clients (site web aujourd'hui,
//! applications mobiles demain).

mod admin;
mod directory;
mod fixtures;
mod forms;
mod query;

pub use admin::*;
pub use directory::*;
pub use fixtures::Fixtures;
pub use forms::*;
pub use query::*;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Corps de toute réponse d'erreur de l'API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    /// Code stable, destiné aux programmes.
    pub code: String,
    /// Message en français, affichable tel quel.
    pub message: String,
    /// Erreurs par champ de formulaire.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

impl ApiError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
            fields: BTreeMap::new(),
        }
    }

    pub fn invalid(fields: BTreeMap<String, String>) -> Self {
        Self {
            code: "invalid".to_owned(),
            message: "Certains champs sont à corriger.".to_owned(),
            fields,
        }
    }
}
