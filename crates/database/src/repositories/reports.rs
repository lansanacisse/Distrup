use crate::{DbResult, PgConnection, PgPool};
use chrono::{DateTime, Utc};
use distrup_shared::{Report, ReportInput};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct ReportRow {
    id: Uuid,
    association_id: Uuid,
    association_name: String,
    kind: String,
    message: String,
    contact_email: Option<String>,
    status: String,
    created_at: DateTime<Utc>,
}

pub async fn insert(
    conn: &mut PgConnection,
    association_id: Uuid,
    input: &ReportInput,
) -> DbResult<Uuid> {
    Ok(sqlx::query_scalar(
        "INSERT INTO reports (association_id, kind, message, contact_email)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(association_id)
    .bind(input.kind.as_str())
    .bind(&input.message)
    .bind(&input.contact_email)
    .fetch_one(conn)
    .await?)
}

pub async fn list(pool: &PgPool) -> DbResult<Vec<Report>> {
    let rows: Vec<ReportRow> = sqlx::query_as(
        "SELECT r.id, r.association_id, a.name AS association_name, r.kind, r.message,
                r.contact_email, r.status, r.created_at
         FROM reports r JOIN associations a ON a.id = r.association_id
         ORDER BY (r.status = 'open') DESC, r.created_at DESC LIMIT 500",
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(Report {
                id: row.id,
                association_id: row.association_id,
                association_name: row.association_name,
                kind: row.kind.parse()?,
                message: row.message,
                contact_email: row.contact_email,
                status: row.status.parse()?,
                created_at: row.created_at,
            })
        })
        .collect()
}

pub async fn resolve(conn: &mut PgConnection, id: Uuid) -> DbResult<()> {
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE reports SET status = 'resolved', resolved_at = COALESCE(resolved_at, now())
         WHERE id = $1 RETURNING id",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    Ok(())
}
