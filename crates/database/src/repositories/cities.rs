use crate::{DbResult, PgConnection, PgPool};
use distrup_domain::text::slugify;
use distrup_shared::{Category, City, CityInput};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct CityRow {
    id: Uuid,
    name: String,
    slug: String,
    postal_codes: Vec<String>,
    region: Option<String>,
    association_count: i64,
}

impl From<CityRow> for City {
    fn from(row: CityRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            slug: row.slug,
            postal_codes: row.postal_codes,
            region: row.region,
            association_count: row.association_count,
        }
    }
}

pub async fn list(pool: &PgPool) -> DbResult<Vec<City>> {
    let rows: Vec<CityRow> = sqlx::query_as(
        "SELECT c.id, c.name, c.slug, c.postal_codes, c.region,
                count(a.id) AS association_count
         FROM cities c
         LEFT JOIN associations a ON a.city_id = c.id AND a.status = 'published'
         GROUP BY c.id ORDER BY c.slug",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_by_slug(pool: &PgPool, slug: &str) -> DbResult<City> {
    let row: CityRow = sqlx::query_as(
        "SELECT c.id, c.name, c.slug, c.postal_codes, c.region,
                (SELECT count(*) FROM associations a
                 WHERE a.city_id = c.id AND a.status = 'published') AS association_count
         FROM cities c WHERE c.slug = $1",
    )
    .bind(slug)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

/// Ville de l'annuaire portant ce nom, sans tenir compte des accents.
pub async fn find_id_by_name(conn: &mut PgConnection, name: &str) -> DbResult<Option<Uuid>> {
    find_id_by_slug(conn, &slugify(name)).await
}

pub async fn find_id_by_slug(conn: &mut PgConnection, slug: &str) -> DbResult<Option<Uuid>> {
    Ok(sqlx::query_scalar("SELECT id FROM cities WHERE slug = $1")
        .bind(slug)
        .fetch_optional(conn)
        .await?)
}

pub async fn insert(conn: &mut PgConnection, city: &CityInput) -> DbResult<Uuid> {
    Ok(sqlx::query_scalar(
        "INSERT INTO cities (name, slug, postal_codes, region) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&city.name)
    .bind(&city.slug)
    .bind(&city.postal_codes)
    .bind(&city.region)
    .fetch_one(conn)
    .await?)
}

pub async fn update(conn: &mut PgConnection, id: Uuid, city: &CityInput) -> DbResult<()> {
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE cities SET name = $2, slug = $3, postal_codes = $4, region = $5
         WHERE id = $1 RETURNING id",
    )
    .bind(id)
    .bind(&city.name)
    .bind(&city.slug)
    .bind(&city.postal_codes)
    .bind(&city.region)
    .fetch_one(conn)
    .await?;
    Ok(())
}

pub async fn categories(pool: &PgPool) -> DbResult<Vec<Category>> {
    let rows: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT id, name, slug FROM association_categories ORDER BY name")
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, slug)| Category { id, name, slug })
        .collect())
}
