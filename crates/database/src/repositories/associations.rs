use crate::{DbResult, PgConnection, PgPool};
use chrono::{DateTime, NaiveTime, Utc};
use distrup_domain::{
    AssociationStatus,
    text::{search_key, slugify},
};
use distrup_shared::{
    Association, AssociationInput, AssociationQuery, Category, CityRef, CollectionPoint,
    CollectionPointEntry, Distribution, DistributionEntry, OpeningHour, Page,
};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct AssociationRow {
    id: Uuid,
    name: String,
    slug: String,
    city_id: Uuid,
    city_name: String,
    city_slug: String,
    description: Option<String>,
    address: Option<String>,
    postal_code: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    phone: Option<String>,
    email: Option<String>,
    website: Option<String>,
    logo_url: Option<String>,
    status: String,
    is_demo: bool,
    verified_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct DistributionRow {
    association_id: Uuid,
    id: Uuid,
    title: String,
    kind: String,
    frequency: Option<String>,
    description: Option<String>,
    schedule: Option<String>,
    access_conditions: Option<String>,
    registration_url: Option<String>,
    products: Vec<String>,
}

impl DistributionRow {
    fn parse(self) -> DbResult<Distribution> {
        Ok(Distribution {
            id: self.id,
            title: self.title,
            kind: self.kind.parse()?,
            frequency: self.frequency.map(|f| f.parse()).transpose()?,
            description: self.description,
            schedule: self.schedule,
            access_conditions: self.access_conditions,
            registration_url: self.registration_url,
            products: self.products,
        })
    }
}

#[derive(sqlx::FromRow)]
struct PointRow {
    association_id: Uuid,
    id: Uuid,
    name: String,
    address: String,
    latitude: Option<f64>,
    longitude: Option<f64>,
    schedule: Option<String>,
    description: Option<String>,
}

impl From<PointRow> for CollectionPoint {
    fn from(row: PointRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            address: row.address,
            latitude: row.latitude,
            longitude: row.longitude,
            schedule: row.schedule,
            description: row.description,
        }
    }
}

/// Association à laquelle se rattache une distribution ou un point de collecte.
#[derive(sqlx::FromRow)]
struct OwnerRow {
    association_name: String,
    association_slug: String,
    is_demo: bool,
    city_id: Uuid,
    city_name: String,
    city_slug: String,
}

impl OwnerRow {
    fn city(&self) -> CityRef {
        CityRef {
            id: self.city_id,
            name: self.city_name.clone(),
            slug: self.city_slug.clone(),
        }
    }
}

/// Recherche paginée. `status` vaut `None` pour l'administration, qui voit
/// tout ; l'API publique passe toujours [`AssociationStatus::Published`].
pub async fn search(
    pool: &PgPool,
    query: &AssociationQuery,
    status: Option<AssociationStatus>,
) -> DbResult<Page<Association>> {
    // Le filtre est écrit deux fois car SQLx n'accepte que du SQL statique,
    // ce qui exclut toute injection.
    macro_rules! filtered {
        ($head:literal, $tail:literal) => {
            sqlx::query_as(concat!(
                $head,
                " FROM associations a JOIN cities c ON c.id = a.city_id
                 WHERE ($1::text IS NULL OR a.status = $1)
                   AND ($2::text IS NULL OR strpos(a.search_text, $2) > 0)
                   AND ($3::text IS NULL OR c.slug = $3)
                   AND ($4::text IS NULL OR EXISTS (
                        SELECT 1 FROM association_category_links l
                        JOIN association_categories k ON k.id = l.category_id
                        WHERE l.association_id = a.id AND k.slug = $4))
                   AND ($5::text IS NULL OR EXISTS (
                        SELECT 1 FROM distributions d
                        WHERE d.association_id = a.id AND d.kind = $5))
                   AND ($6::text IS NULL OR EXISTS (
                        SELECT 1 FROM distributions d
                        WHERE d.association_id = a.id AND d.frequency = $6))
                   AND ($7::uuid[] IS NULL OR a.id = ANY($7)) ",
                $tail
            ))
            .bind(status.map(AssociationStatus::as_str))
            .bind(query.search())
            .bind(query.city.as_deref())
            .bind(query.category.as_deref())
            .bind(query.kind.map(|k| k.as_str()))
            .bind(query.frequency.map(|f| f.as_str()))
            .bind(query.id_list())
        };
    }

    let (total,): (i64,) = filtered!("SELECT count(*)", "").fetch_one(pool).await?;
    let rows: Vec<AssociationRow> = filtered!(
        "SELECT a.id, a.name, a.slug, a.city_id, c.name AS city_name, c.slug AS city_slug,
                a.description, a.address, a.postal_code, a.latitude, a.longitude, a.phone,
                a.email, a.website, a.logo_url, a.status, a.is_demo, a.verified_at, a.updated_at",
        "ORDER BY a.search_text COLLATE \"C\", a.id LIMIT $8 OFFSET $9"
    )
    .bind(i64::from(query.per_page()))
    .bind(i64::from(query.offset()))
    .fetch_all(pool)
    .await?;

    Ok(Page {
        items: with_children(pool, rows).await?,
        total,
        page: query.page(),
        per_page: query.per_page(),
    })
}

/// Fiche publiée portant ce slug.
pub async fn find_published(pool: &PgPool, slug: &str) -> DbResult<Association> {
    let row: AssociationRow = sqlx::query_as(
        "SELECT a.id, a.name, a.slug, a.city_id, c.name AS city_name, c.slug AS city_slug,
                a.description, a.address, a.postal_code, a.latitude, a.longitude, a.phone,
                a.email, a.website, a.logo_url, a.status, a.is_demo, a.verified_at, a.updated_at
         FROM associations a JOIN cities c ON c.id = a.city_id
         WHERE a.slug = $1 AND a.status = 'published'",
    )
    .bind(slug)
    .fetch_one(pool)
    .await?;
    let mut found = with_children(pool, vec![row]).await?;
    found.pop().ok_or(crate::DbError::NotFound)
}

async fn with_children(pool: &PgPool, rows: Vec<AssociationRow>) -> DbResult<Vec<Association>> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    if ids.is_empty() {
        return Ok(vec![]);
    }

    let mut distributions: HashMap<Uuid, Vec<Distribution>> = HashMap::new();
    let found: Vec<DistributionRow> = sqlx::query_as(
        "SELECT association_id, id, title, kind, frequency, description, schedule,
                access_conditions, registration_url, products
         FROM distributions WHERE association_id = ANY($1) ORDER BY association_id, position",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    for row in found {
        let owner = row.association_id;
        distributions.entry(owner).or_default().push(row.parse()?);
    }

    let mut points: HashMap<Uuid, Vec<CollectionPoint>> = HashMap::new();
    let found: Vec<PointRow> = sqlx::query_as(
        "SELECT association_id, id, name, address, latitude, longitude, schedule, description
         FROM collection_points WHERE association_id = ANY($1) ORDER BY association_id, position",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    for row in found {
        points
            .entry(row.association_id)
            .or_default()
            .push(row.into());
    }

    let mut hours: HashMap<Uuid, Vec<OpeningHour>> = HashMap::new();
    let found: Vec<(Uuid, i16, NaiveTime, NaiveTime)> = sqlx::query_as(
        "SELECT association_id, weekday, opening_time, closing_time
         FROM association_opening_hours WHERE association_id = ANY($1)
         ORDER BY weekday, opening_time",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    for (owner, weekday, opening_time, closing_time) in found {
        hours.entry(owner).or_default().push(OpeningHour {
            weekday,
            opening_time,
            closing_time,
        });
    }

    let mut categories: HashMap<Uuid, Vec<Category>> = HashMap::new();
    let found: Vec<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT l.association_id, k.id, k.name, k.slug
         FROM association_category_links l
         JOIN association_categories k ON k.id = l.category_id
         WHERE l.association_id = ANY($1) ORDER BY k.name",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    for (owner, id, name, slug) in found {
        categories
            .entry(owner)
            .or_default()
            .push(Category { id, name, slug });
    }

    rows.into_iter()
        .map(|row| {
            Ok(Association {
                status: row.status.parse()?,
                categories: categories.remove(&row.id).unwrap_or_default(),
                distributions: distributions.remove(&row.id).unwrap_or_default(),
                opening_hours: hours.remove(&row.id).unwrap_or_default(),
                collection_points: points.remove(&row.id).unwrap_or_default(),
                id: row.id,
                name: row.name,
                slug: row.slug,
                city: CityRef {
                    id: row.city_id,
                    name: row.city_name,
                    slug: row.city_slug,
                },
                description: row.description,
                address: row.address,
                postal_code: row.postal_code,
                latitude: row.latitude,
                longitude: row.longitude,
                phone: row.phone,
                email: row.email,
                website: row.website,
                logo_url: row.logo_url,
                is_demo: row.is_demo,
                verified_at: row.verified_at,
                updated_at: row.updated_at,
            })
        })
        .collect()
}

#[derive(sqlx::FromRow)]
struct Owned<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow>> {
    #[sqlx(flatten)]
    item: T,
    #[sqlx(flatten)]
    owner: OwnerRow,
}

/// Points de collecte des associations publiées, éventuellement d'une ville.
pub async fn collection_points(
    pool: &PgPool,
    city: Option<&str>,
) -> DbResult<Vec<CollectionPointEntry>> {
    let rows: Vec<Owned<PointRow>> = sqlx::query_as(
        "SELECT p.association_id, p.id, p.name, p.address, p.latitude, p.longitude, p.schedule,
                p.description, a.name AS association_name, a.slug AS association_slug, a.is_demo,
                c.id AS city_id, c.name AS city_name, c.slug AS city_slug
         FROM collection_points p
         JOIN associations a ON a.id = p.association_id AND a.status = 'published'
         JOIN cities c ON c.id = a.city_id
         WHERE ($1::text IS NULL OR c.slug = $1)
         ORDER BY c.slug, p.name LIMIT 500",
    )
    .bind(city)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| CollectionPointEntry {
            city: row.owner.city(),
            point: row.item.into(),
            association_name: row.owner.association_name,
            association_slug: row.owner.association_slug,
            is_demo: row.owner.is_demo,
        })
        .collect())
}

/// Distributions des associations publiées, éventuellement d'une ville.
pub async fn distributions(pool: &PgPool, city: Option<&str>) -> DbResult<Vec<DistributionEntry>> {
    let rows: Vec<Owned<DistributionRow>> = sqlx::query_as(
        "SELECT d.association_id, d.id, d.title, d.kind, d.frequency, d.description, d.schedule,
                d.access_conditions, d.registration_url, d.products, a.name AS association_name,
                a.slug AS association_slug, a.is_demo,
                c.id AS city_id, c.name AS city_name, c.slug AS city_slug
         FROM distributions d
         JOIN associations a ON a.id = d.association_id AND a.status = 'published'
         JOIN cities c ON c.id = a.city_id
         WHERE ($1::text IS NULL OR c.slug = $1)
         ORDER BY c.slug, a.search_text, d.position LIMIT 500",
    )
    .bind(city)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(DistributionEntry {
                city: row.owner.city(),
                distribution: row.item.parse()?,
                association_name: row.owner.association_name,
                association_slug: row.owner.association_slug,
            })
        })
        .collect()
}

/// Identifiant de la fiche publiée portant ce slug.
pub async fn published_id(conn: &mut PgConnection, slug: &str) -> DbResult<Uuid> {
    Ok(
        sqlx::query_scalar("SELECT id FROM associations WHERE slug = $1 AND status = 'published'")
            .bind(slug)
            .fetch_one(conn)
            .await?,
    )
}

/// Fiche de même nom dans la même ville, pour détecter les doublons.
pub async fn find_duplicate(
    conn: &mut PgConnection,
    city_id: Uuid,
    name: &str,
) -> DbResult<Option<Uuid>> {
    let names: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, name FROM associations WHERE city_id = $1 ORDER BY created_at")
            .bind(city_id)
            .fetch_all(conn)
            .await?;
    let key = search_key(name);
    Ok(names
        .into_iter()
        .find(|(_, other)| search_key(other) == key)
        .map(|(id, _)| id))
}

/// Premier slug libre parmi `nom`, `nom-ville`, `nom-ville-2`...
async fn free_slug(
    conn: &mut PgConnection,
    name: &str,
    city_id: Uuid,
    own_id: Option<Uuid>,
) -> DbResult<String> {
    let city: String = sqlx::query_scalar("SELECT slug FROM cities WHERE id = $1")
        .bind(city_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| crate::DbError::Rejected("ville inconnue".into()))?;
    let mut base = slugify(name);
    base.truncate(60);
    let base = match base.trim_matches('-') {
        "" => "association".to_owned(),
        base => base.to_owned(),
    };
    let candidates = std::iter::once(base.clone())
        .chain(std::iter::once(format!("{base}-{city}")))
        .chain((2..100).map(|n| format!("{base}-{city}-{n}")));
    for candidate in candidates {
        let taken: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM associations WHERE slug = $1 AND id IS DISTINCT FROM $2)",
        )
        .bind(&candidate)
        .bind(own_id)
        .fetch_one(&mut *conn)
        .await?;
        if !taken {
            return Ok(candidate);
        }
    }
    Err(crate::DbError::Conflict("associations_slug_key".into()))
}

fn search_text(input: &AssociationInput) -> String {
    search_key(&format!(
        "{} {}",
        input.name,
        input.description.as_deref().unwrap_or_default()
    ))
}

/// Crée une fiche et tout son contenu. À appeler dans une transaction.
pub async fn insert(conn: &mut PgConnection, input: &AssociationInput) -> DbResult<Uuid> {
    let slug = match &input.slug {
        Some(slug) => slug.clone(),
        None => free_slug(conn, &input.name, input.city_id, None).await?,
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO associations (city_id, name, slug, description, address, postal_code,
            latitude, longitude, phone, email, website, logo_url, status, is_demo, search_text,
            verified_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15,
            CASE WHEN $13 = 'published' OR $16 THEN now() END)
         RETURNING id",
    )
    .bind(input.city_id)
    .bind(&input.name)
    .bind(slug)
    .bind(&input.description)
    .bind(&input.address)
    .bind(&input.postal_code)
    .bind(input.latitude)
    .bind(input.longitude)
    .bind(&input.phone)
    .bind(&input.email)
    .bind(&input.website)
    .bind(&input.logo_url)
    .bind(input.status.as_str())
    .bind(input.is_demo)
    .bind(search_text(input))
    .bind(input.mark_verified)
    .fetch_one(&mut *conn)
    .await?;
    insert_children(conn, id, input).await?;
    Ok(id)
}

/// Remplace une fiche et tout son contenu. À appeler dans une transaction.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &AssociationInput) -> DbResult<()> {
    // Verrouille la ligne avant de choisir un slug ou de remplacer le contenu.
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM associations WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    let slug = match &input.slug {
        Some(slug) => slug.clone(),
        None => free_slug(conn, &input.name, input.city_id, Some(id)).await?,
    };
    sqlx::query(
        "UPDATE associations SET city_id = $2, name = $3, slug = $4, description = $5,
            address = $6, postal_code = $7, latitude = $8, longitude = $9, phone = $10,
            email = $11, website = $12, logo_url = $13, is_demo = $15, search_text = $16,
            -- La première publication vaut vérification ; ensuite, seule une
            -- confirmation explicite renouvelle la date.
            verified_at = CASE
                WHEN $17 OR ($14 = 'published' AND status <> 'published') THEN now()
                ELSE verified_at END,
            status = $14
         WHERE id = $1",
    )
    .bind(id)
    .bind(input.city_id)
    .bind(&input.name)
    .bind(slug)
    .bind(&input.description)
    .bind(&input.address)
    .bind(&input.postal_code)
    .bind(input.latitude)
    .bind(input.longitude)
    .bind(&input.phone)
    .bind(&input.email)
    .bind(&input.website)
    .bind(&input.logo_url)
    .bind(input.status.as_str())
    .bind(input.is_demo)
    .bind(search_text(input))
    .bind(input.mark_verified)
    .execute(&mut *conn)
    .await?;

    for delete in [
        "DELETE FROM association_category_links WHERE association_id = $1",
        "DELETE FROM distributions WHERE association_id = $1",
        "DELETE FROM association_opening_hours WHERE association_id = $1",
        "DELETE FROM collection_points WHERE association_id = $1",
    ] {
        sqlx::query(delete).bind(id).execute(&mut *conn).await?;
    }
    insert_children(conn, id, input).await
}

async fn insert_children(
    conn: &mut PgConnection,
    id: Uuid,
    input: &AssociationInput,
) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO association_category_links (association_id, category_id)
         SELECT DISTINCT $1, unnest($2::uuid[])",
    )
    .bind(id)
    .bind(&input.category_ids)
    .execute(&mut *conn)
    .await?;

    for (position, d) in (0i16..).zip(&input.distributions) {
        sqlx::query(
            "INSERT INTO distributions (association_id, position, title, kind, frequency,
                description, schedule, access_conditions, registration_url, products)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(id)
        .bind(position)
        .bind(&d.title)
        .bind(d.kind.as_str())
        .bind(d.frequency.map(|f| f.as_str()))
        .bind(&d.description)
        .bind(&d.schedule)
        .bind(&d.access_conditions)
        .bind(&d.registration_url)
        .bind(&d.products)
        .execute(&mut *conn)
        .await?;
    }

    for hour in &input.opening_hours {
        sqlx::query(
            "INSERT INTO association_opening_hours
                (association_id, weekday, opening_time, closing_time)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(hour.weekday)
        .bind(hour.opening_time)
        .bind(hour.closing_time)
        .execute(&mut *conn)
        .await?;
    }

    for (position, p) in (0i16..).zip(&input.collection_points) {
        sqlx::query(
            "INSERT INTO collection_points (association_id, position, name, address, latitude,
                longitude, schedule, description)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(position)
        .bind(&p.name)
        .bind(&p.address)
        .bind(p.latitude)
        .bind(p.longitude)
        .bind(&p.schedule)
        .bind(&p.description)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Retire une fiche du site sans rien effacer.
pub async fn archive(conn: &mut PgConnection, id: Uuid) -> DbResult<()> {
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE associations SET status = 'archived' WHERE id = $1 RETURNING id",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    Ok(())
}
