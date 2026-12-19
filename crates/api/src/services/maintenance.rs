//! Nettoyage périodique des données qui n'ont plus à être conservées.

use distrup_database::{
    DbResult, PgPool,
    repositories::{admins, suggestions},
};
use std::time::Duration;

/// Durée de conservation des e-mails de contact après traitement.
const CONTACT_RETENTION_DAYS: i32 = 90;

async fn run_once(pool: &PgPool) -> DbResult<()> {
    let sessions = admins::purge_expired_sessions(pool).await?;
    let contacts = suggestions::purge_contact_emails(pool, CONTACT_RETENTION_DAYS).await?;
    tracing::info!(sessions, contacts, "nettoyage effectué");
    Ok(())
}

pub async fn run_forever(pool: PgPool) {
    let mut ticks = tokio::time::interval(Duration::from_secs(6 * 3600));
    loop {
        ticks.tick().await;
        if let Err(error) = run_once(&pool).await {
            tracing::error!(%error, "nettoyage impossible");
        }
    }
}
