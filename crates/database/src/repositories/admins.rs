use crate::{DbResult, PgConnection, PgPool};
use distrup_domain::AdminRole;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Admin {
    pub id: Uuid,
    pub email: String,
    pub role: AdminRole,
}

/// Compte et empreinte de son mot de passe.
pub async fn find_credentials(pool: &PgPool, email: &str) -> DbResult<Option<(Admin, String)>> {
    let row: Option<(Uuid, String, String, String)> =
        sqlx::query_as("SELECT id, email, role, password_hash FROM admin_users WHERE email = $1")
            .bind(email.trim().to_lowercase())
            .fetch_optional(pool)
            .await?;
    row.map(|(id, email, role, hash)| {
        Ok((
            Admin {
                id,
                email,
                role: role.parse()?,
            },
            hash,
        ))
    })
    .transpose()
}

pub async fn insert(
    conn: &mut PgConnection,
    email: &str,
    password_hash: &str,
    role: AdminRole,
) -> DbResult<Uuid> {
    Ok(sqlx::query_scalar(
        "INSERT INTO admin_users (email, password_hash, role) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(email.trim().to_lowercase())
    .bind(password_hash)
    .bind(role.as_str())
    .fetch_one(conn)
    .await?)
}

pub async fn open_session(
    conn: &mut PgConnection,
    admin_id: Uuid,
    token_hash: &[u8],
    hours: i32,
) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO admin_sessions (admin_id, session_token_hash, expires_at)
         VALUES ($1, $2, now() + make_interval(hours => $3))",
    )
    .bind(admin_id)
    .bind(token_hash)
    .bind(hours)
    .execute(conn)
    .await?;
    Ok(())
}

/// Compte associé à une session encore valable.
pub async fn find_by_session(pool: &PgPool, token_hash: &[u8]) -> DbResult<Option<Admin>> {
    let row: Option<(Uuid, String, String)> = sqlx::query_as(
        "SELECT u.id, u.email, u.role FROM admin_sessions s
         JOIN admin_users u ON u.id = s.admin_id
         WHERE s.session_token_hash = $1 AND s.expires_at > now()",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await?;
    row.map(|(id, email, role)| {
        Ok(Admin {
            id,
            email,
            role: role.parse()?,
        })
    })
    .transpose()
}

pub async fn close_session(conn: &mut PgConnection, token_hash: &[u8]) -> DbResult<()> {
    sqlx::query("DELETE FROM admin_sessions WHERE session_token_hash = $1")
        .bind(token_hash)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn purge_expired_sessions(pool: &PgPool) -> DbResult<u64> {
    Ok(
        sqlx::query("DELETE FROM admin_sessions WHERE expires_at <= now()")
            .execute(pool)
            .await?
            .rows_affected(),
    )
}
