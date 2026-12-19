//! Accès PostgreSQL : migrations et dépôts.
//!
//! Les lectures prennent le pool ; les écritures prennent une connexion, pour
//! que l'appelant décide des limites de la transaction. Toutes les requêtes
//! sont statiques et paramétrées.

pub mod repositories {
    pub mod admins;
    pub mod associations;
    pub mod audit;
    pub mod cities;
    pub mod legacy;
    pub mod reports;
    pub mod suggestions;
}

pub use sqlx::{self, PgConnection, PgPool};

use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

/// Migrations versionnées du dossier `migrations/`.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("ressource introuvable")]
    NotFound,
    /// Unicité ou état incompatible.
    #[error("conflit : {0}")]
    Conflict(String),
    /// Donnée refusée par une contrainte de la base.
    #[error("donnée refusée : {0}")]
    Rejected(String),
    #[error("donnée illisible en base : {0}")]
    Corrupt(#[from] distrup_domain::ParseEnumError),
    #[error("migration impossible : {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error(transparent)]
    Sqlx(sqlx::Error),
}

impl From<sqlx::Error> for DbError {
    fn from(error: sqlx::Error) -> Self {
        use sqlx::error::ErrorKind;
        if matches!(error, sqlx::Error::RowNotFound) {
            return Self::NotFound;
        }
        if let Some(db) = error.as_database_error() {
            let constraint = db.constraint().unwrap_or("contrainte").to_owned();
            match db.kind() {
                ErrorKind::UniqueViolation => return Self::Conflict(constraint),
                ErrorKind::ForeignKeyViolation
                | ErrorKind::CheckViolation
                | ErrorKind::NotNullViolation => return Self::Rejected(constraint),
                _ => {}
            }
        }
        Self::Sqlx(error)
    }
}

pub type DbResult<T> = Result<T, DbError>;

pub async fn connect(url: &str) -> DbResult<PgPool> {
    Ok(PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(url)
        .await?)
}

pub async fn migrate(pool: &PgPool) -> DbResult<()> {
    Ok(MIGRATOR.run(pool).await?)
}
