use crate::{DbError, DbResult, PgConnection, PgPool};
use chrono::{DateTime, Utc};
use distrup_domain::SuggestionStatus;
use distrup_shared::{Suggestion, SuggestionInput};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct SuggestionRow {
    id: Uuid,
    proposed_name: String,
    proposed_city: String,
    city_id: Option<Uuid>,
    address: Option<String>,
    schedule: Option<String>,
    description: Option<String>,
    website: Option<String>,
    contact_email: Option<String>,
    source_url: Option<String>,
    status: String,
    association_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    reviewed_at: Option<DateTime<Utc>>,
}

impl SuggestionRow {
    fn parse(self) -> DbResult<Suggestion> {
        Ok(Suggestion {
            status: self.status.parse()?,
            id: self.id,
            name: self.proposed_name,
            city_name: self.proposed_city,
            city_id: self.city_id,
            address: self.address,
            schedule: self.schedule,
            description: self.description,
            website: self.website,
            contact_email: self.contact_email,
            source_url: self.source_url,
            association_id: self.association_id,
            created_at: self.created_at,
            reviewed_at: self.reviewed_at,
        })
    }
}

/// Enregistre une proposition, toujours en attente de modération.
pub async fn insert(
    conn: &mut PgConnection,
    input: &SuggestionInput,
    city_id: Option<Uuid>,
) -> DbResult<Uuid> {
    let id = sqlx::query_scalar(
        "INSERT INTO suggestions (proposed_name, proposed_city, city_id, address, schedule,
            description, website, contact_email, source_url)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    )
    .bind(&input.name)
    .bind(&input.city)
    .bind(city_id)
    .bind(&input.address)
    .bind(&input.schedule)
    .bind(&input.description)
    .bind(&input.website)
    .bind(&input.contact_email)
    .bind(Some(&input.source_url).filter(|url| !url.is_empty()))
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

pub async fn list(pool: &PgPool, status: Option<SuggestionStatus>) -> DbResult<Vec<Suggestion>> {
    let rows: Vec<SuggestionRow> = sqlx::query_as(
        "SELECT id, proposed_name, proposed_city, city_id, address, schedule, description,
                website, contact_email, source_url, status, association_id, created_at, reviewed_at
         FROM suggestions WHERE ($1::text IS NULL OR status = $1)
         ORDER BY (status = 'pending') DESC, created_at DESC LIMIT 500",
    )
    .bind(status.map(SuggestionStatus::as_str))
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(SuggestionRow::parse).collect()
}

/// Lit et verrouille une suggestion jusqu'à la fin de la transaction, pour que
/// deux modérateurs ne puissent pas la traiter en même temps.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> DbResult<Suggestion> {
    sqlx::query_as::<_, SuggestionRow>(
        "SELECT id, proposed_name, proposed_city, city_id, address, schedule, description,
                website, contact_email, source_url, status, association_id, created_at, reviewed_at
         FROM suggestions WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_one(conn)
    .await?
    .parse()
}

pub async fn set_reviewed(
    conn: &mut PgConnection,
    id: Uuid,
    status: SuggestionStatus,
    association_id: Option<Uuid>,
) -> DbResult<()> {
    let changed = sqlx::query(
        "UPDATE suggestions SET status = $2, association_id = $3, reviewed_at = now()
         WHERE id = $1 AND status = 'pending'",
    )
    .bind(id)
    .bind(status.as_str())
    .bind(association_id)
    .execute(conn)
    .await?
    .rows_affected();
    if changed == 0 {
        return Err(DbError::Conflict("suggestion déjà traitée".into()));
    }
    Ok(())
}

pub async fn add_event(
    conn: &mut PgConnection,
    suggestion_id: Uuid,
    admin_id: Option<Uuid>,
    action: &str,
    comment: Option<&str>,
) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO suggestion_events (suggestion_id, admin_id, action, comment)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(suggestion_id)
    .bind(admin_id)
    .bind(action)
    .bind(comment)
    .execute(conn)
    .await?;
    Ok(())
}

/// Efface les e-mails des suggestions et signalements traités depuis plus de
/// `days` jours (minimisation des données personnelles).
pub async fn purge_contact_emails(pool: &PgPool, days: i32) -> DbResult<u64> {
    let suggestions = sqlx::query(
        "UPDATE suggestions SET contact_email = NULL
         WHERE contact_email IS NOT NULL AND reviewed_at < now() - make_interval(days => $1)",
    )
    .bind(days)
    .execute(pool)
    .await?;
    let reports = sqlx::query(
        "UPDATE reports SET contact_email = NULL
         WHERE contact_email IS NOT NULL AND resolved_at < now() - make_interval(days => $1)",
    )
    .bind(days)
    .execute(pool)
    .await?;
    Ok(suggestions.rows_affected() + reports.rows_affected())
}
