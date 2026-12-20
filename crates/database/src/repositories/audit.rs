use crate::{DbResult, PgConnection, PgPool};
use chrono::{DateTime, Utc};
use distrup_shared::{AuditEntry, Dashboard};
use uuid::Uuid;

/// Journalise une opération, dans la même transaction que celle-ci.
pub async fn record(
    conn: &mut PgConnection,
    admin_id: Option<Uuid>,
    action: &str,
    entity_type: &str,
    entity_id: Option<Uuid>,
) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO audit_logs (admin_id, action, entity_type, entity_id)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(admin_id)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .execute(conn)
    .await?;
    Ok(())
}

type AuditRow = (
    Uuid,
    Option<String>,
    String,
    String,
    Option<Uuid>,
    Option<String>,
    DateTime<Utc>,
);

pub async fn list(pool: &PgPool) -> DbResult<Vec<AuditEntry>> {
    let rows: Vec<AuditRow> = sqlx::query_as(
        "SELECT l.id, u.email, l.action, l.entity_type, l.entity_id,
                coalesce(a.name, c.name), l.created_at
         FROM audit_logs l LEFT JOIN admin_users u ON u.id = l.admin_id
         LEFT JOIN associations a ON a.id = l.entity_id
         LEFT JOIN cities c ON c.id = l.entity_id
         ORDER BY l.created_at DESC, l.id LIMIT 200",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, admin_email, action, entity_type, entity_id, entity_name, created_at)| {
                AuditEntry {
                    id,
                    admin_email,
                    action,
                    entity_type,
                    entity_id,
                    entity_name,
                    created_at,
                }
            },
        )
        .collect())
}

pub async fn dashboard(pool: &PgPool) -> DbResult<Dashboard> {
    let (published, pending, archived, cities, suggestions, reports): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM associations WHERE status = 'published'),
                (SELECT count(*) FROM associations WHERE status = 'pending'),
                (SELECT count(*) FROM associations WHERE status = 'archived'),
                (SELECT count(*) FROM cities),
                (SELECT count(*) FROM suggestions WHERE status = 'pending'),
                (SELECT count(*) FROM reports WHERE status = 'open')",
    )
    .fetch_one(pool)
    .await?;
    Ok(Dashboard {
        published_associations: published,
        pending_associations: pending,
        archived_associations: archived,
        cities,
        pending_suggestions: suggestions,
        open_reports: reports,
    })
}
