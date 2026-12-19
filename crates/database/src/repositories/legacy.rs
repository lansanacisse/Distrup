//! Reprise des documents Firestore de foodCampus.

use crate::{DbResult, PgConnection};
use chrono::{DateTime, Utc};
use distrup_domain::SuggestionStatus;
use uuid::Uuid;

/// Ligne créée lors d'un import précédent de ce document.
pub async fn find(
    conn: &mut PgConnection,
    collection: &str,
    document_id: &str,
) -> DbResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT entity_id FROM legacy_refs WHERE collection = $1 AND document_id = $2",
    )
    .bind(collection)
    .bind(document_id)
    .fetch_optional(conn)
    .await?)
}

pub async fn remember(
    conn: &mut PgConnection,
    collection: &str,
    document_id: &str,
    entity_id: Uuid,
) -> DbResult<()> {
    sqlx::query("INSERT INTO legacy_refs (collection, document_id, entity_id) VALUES ($1, $2, $3)")
        .bind(collection)
        .bind(document_id)
        .bind(entity_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Rétablit l'état d'origine d'une suggestion importée. Firestore ne gardait
/// pas la date de décision : celle de l'envoi en tient lieu.
pub async fn restore_suggestion(
    conn: &mut PgConnection,
    id: Uuid,
    status: SuggestionStatus,
    created_at: DateTime<Utc>,
) -> DbResult<()> {
    sqlx::query(
        "UPDATE suggestions SET status = $2, created_at = $3,
            reviewed_at = CASE WHEN $2 = 'pending' THEN NULL ELSE $3 END
         WHERE id = $1",
    )
    .bind(id)
    .bind(status.as_str())
    .bind(created_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Références dont la ligne n'existe plus : doit toujours valoir zéro.
pub async fn count_dangling(conn: &mut PgConnection) -> DbResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM legacy_refs r
         WHERE NOT EXISTS (SELECT 1 FROM associations a
                           WHERE r.collection = 'associations' AND a.id = r.entity_id)
           AND NOT EXISTS (SELECT 1 FROM suggestions s
                           WHERE r.collection = 'suggestions' AND s.id = r.entity_id)",
    )
    .fetch_one(conn)
    .await?)
}
