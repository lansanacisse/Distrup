//! Échanges réservés à l'administration.

use chrono::{DateTime, Utc};
use distrup_domain::{AdminRole, ReportKind, ReportStatus, SuggestionStatus};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

// Le mot de passe ne doit jamais apparaître dans un journal.
impl std::fmt::Debug for LoginInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginInput").finish_non_exhaustive()
    }
}

/// En-tête portant [`AdminSession::csrf_token`].
pub const CSRF_HEADER: &str = "x-csrf-token";

/// Session ouverte. `csrf_token` est à renvoyer dans l'en-tête
/// [`CSRF_HEADER`] de chaque requête qui modifie des données.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminSession {
    pub email: String,
    pub role: AdminRole,
    pub csrf_token: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dashboard {
    pub published_associations: i64,
    pub pending_associations: i64,
    pub archived_associations: i64,
    pub cities: i64,
    pub pending_suggestions: i64,
    pub open_reports: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: Uuid,
    pub name: String,
    /// Ville saisie par le visiteur.
    pub city_name: String,
    /// Ville reconnue dans l'annuaire, si elle existe.
    #[serde(default)]
    pub city_id: Option<Uuid>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub schedule: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub contact_email: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    pub status: SuggestionStatus,
    /// Brouillon créé lors de l'acceptation.
    #[serde(default)]
    pub association_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub reviewed_at: Option<DateTime<Utc>>,
}

/// Décision de modération.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReviewInput {
    pub comment: Option<String>,
    /// Obligatoire pour accepter une suggestion dont la ville est inconnue.
    pub city_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub id: Uuid,
    pub association_id: Uuid,
    pub association_name: String,
    pub kind: ReportKind,
    pub message: String,
    #[serde(default)]
    pub contact_email: Option<String>,
    pub status: ReportStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: Uuid,
    #[serde(default)]
    pub admin_email: Option<String>,
    pub action: String,
    pub entity_type: String,
    #[serde(default)]
    pub entity_id: Option<Uuid>,
    #[serde(default)]
    pub entity_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Identifiant d'une ressource qui vient d'être créée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Created {
    pub id: Uuid,
}
