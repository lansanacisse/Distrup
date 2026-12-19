//! Migrations, contraintes et dépôts, sur une vraie base PostgreSQL.
//! Chaque test reçoit sa propre base, créée puis supprimée par SQLx.

#![allow(clippy::unwrap_used)]

use distrup_database::{
    DbError, MIGRATOR, PgPool,
    repositories::{admins, associations, audit, cities, reports, suggestions},
};
use distrup_domain::{AdminRole, AssociationStatus, DistributionKind, Frequency, SuggestionStatus};
use distrup_shared::{
    AssociationInput, AssociationQuery, CityInput, CollectionPointInput, DistributionInput,
    OpeningHour, SuggestionInput,
};

async fn sample(pool: &PgPool) -> AssociationInput {
    let city = cities::find_by_slug(pool, "nancy").await.unwrap();
    let mut input = AssociationInput::empty(city.id);
    input.name = "Épicerie d'essai".into();
    input.description = Some("Produits frais".into());
    input.status = AssociationStatus::Published;
    input.category_ids = vec![cities::categories(pool).await.unwrap()[0].id];
    input.distributions = vec![DistributionInput {
        title: "Colis".into(),
        kind: DistributionKind::Parcel,
        frequency: Some(Frequency::Weekly),
        description: None,
        schedule: Some("Jeudi, 18h".into()),
        access_conditions: None,
        registration_url: Some("https://example.org/inscription".into()),
        products: vec!["Pâtes".into()],
    }];
    input.opening_hours = vec![OpeningHour {
        weekday: 4,
        opening_time: "18:00:00".parse().unwrap(),
        closing_time: "20:00:00".parse().unwrap(),
    }];
    input.collection_points = vec![CollectionPointInput {
        name: "Bac".into(),
        address: "1 rue de l'Exemple".into(),
        latitude: Some(48.69),
        longitude: Some(6.18),
        ..Default::default()
    }];
    input
}

async fn insert(pool: &PgPool, input: &AssociationInput) -> Result<uuid::Uuid, DbError> {
    let mut tx = pool.begin().await?;
    let id = associations::insert(&mut tx, input).await?;
    tx.commit().await?;
    Ok(id)
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn migrations_are_repeatable(pool: PgPool) {
    MIGRATOR.run(&pool).await.unwrap();
    assert_eq!(cities::list(&pool).await.unwrap().len(), 15);
    assert_eq!(cities::categories(&pool).await.unwrap().len(), 4);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn association_round_trip(pool: PgPool) {
    let input = sample(&pool).await;
    insert(&pool, &input).await.unwrap();
    let found = associations::find_published(&pool, "epicerie-d-essai")
        .await
        .unwrap();
    assert!(found.verified_at.is_some());
    assert_eq!(
        found.distributions[0].registration_url,
        input.distributions[0].registration_url
    );
    // Relue puis convertie, la fiche est identique à la saisie.
    let expected = AssociationInput {
        slug: Some("epicerie-d-essai".into()),
        ..input
    };
    assert_eq!(AssociationInput::from(&found), expected);
    let city = cities::find_by_slug(&pool, "nancy").await.unwrap();
    assert_eq!(city.association_count, 1);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn search_filters_and_hides_drafts(pool: PgPool) {
    let mut input = sample(&pool).await;
    let published = insert(&pool, &input).await.unwrap();
    input.name = "Brouillon".into();
    input.status = AssociationStatus::Pending;
    let draft = insert(&pool, &input).await.unwrap();

    let public = Some(AssociationStatus::Published);
    let ids = async |query: AssociationQuery, status| {
        let page = associations::search(&pool, &query, status).await.unwrap();
        assert_eq!(page.total as usize, page.items.len());
        page.items.iter().map(|a| a.id).collect::<Vec<_>>()
    };
    let q = AssociationQuery::default;

    assert_eq!(ids(q(), public).await, [published]);
    assert_eq!(ids(q(), None).await.len(), 2);
    assert!(
        associations::find_published(&pool, "brouillon")
            .await
            .is_err()
    );
    for (query, expected) in [
        (
            AssociationQuery {
                q: Some("EPICERIE".into()),
                ..q()
            },
            1,
        ),
        (
            AssociationQuery {
                q: Some("frais".into()),
                ..q()
            },
            1,
        ),
        // Les caractères spéciaux de SQL et de LIKE n'ont aucun effet.
        (
            AssociationQuery {
                q: Some("%".into()),
                ..q()
            },
            1,
        ),
        (
            AssociationQuery {
                city: Some("' OR 1=1 --".into()),
                ..q()
            },
            0,
        ),
        (
            AssociationQuery {
                city: Some("nancy".into()),
                ..q()
            },
            1,
        ),
        (
            AssociationQuery {
                city: Some("paris".into()),
                ..q()
            },
            0,
        ),
        (
            AssociationQuery {
                category: Some("inconnue".into()),
                ..q()
            },
            0,
        ),
        (
            AssociationQuery {
                kind: Some(DistributionKind::Parcel),
                ..q()
            },
            1,
        ),
        (
            AssociationQuery {
                kind: Some(DistributionKind::Meal),
                ..q()
            },
            0,
        ),
        (
            AssociationQuery {
                frequency: Some(Frequency::Weekly),
                ..q()
            },
            1,
        ),
        (
            AssociationQuery {
                frequency: Some(Frequency::Monthly),
                ..q()
            },
            0,
        ),
        (
            AssociationQuery {
                ids: Some(draft.to_string()),
                ..q()
            },
            0,
        ),
        (
            AssociationQuery {
                ids: Some(published.to_string()),
                ..q()
            },
            1,
        ),
    ] {
        assert_eq!(
            ids(query.clone(), public).await.len(),
            expected,
            "{query:?}"
        );
    }
    assert_eq!(
        associations::collection_points(&pool, None)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        associations::distributions(&pool, Some("nancy"))
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(
        associations::distributions(&pool, Some("paris"))
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn slugs_stay_unique(pool: PgPool) {
    let mut input = sample(&pool).await;
    for _ in 0..3 {
        insert(&pool, &input).await.unwrap();
    }
    for slug in [
        "epicerie-d-essai",
        "epicerie-d-essai-nancy",
        "epicerie-d-essai-nancy-2",
    ] {
        associations::find_published(&pool, slug).await.unwrap();
    }
    input.slug = Some("epicerie-d-essai".into());
    assert!(matches!(
        insert(&pool, &input).await,
        Err(DbError::Conflict(_))
    ));
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn update_replaces_children_and_archive_keeps_them(pool: PgPool) {
    let mut input = sample(&pool).await;
    let id = insert(&pool, &input).await.unwrap();
    input.distributions.clear();
    let mut tx = pool.begin().await.unwrap();
    associations::update(&mut tx, id, &input).await.unwrap();
    associations::archive(&mut tx, id).await.unwrap();
    tx.commit().await.unwrap();

    let page = associations::search(&pool, &AssociationQuery::default(), None)
        .await
        .unwrap();
    assert_eq!(page.items[0].status, AssociationStatus::Archived);
    assert!(page.items[0].distributions.is_empty());
    assert_eq!(page.items[0].collection_points.len(), 1);
    assert!(matches!(
        associations::archive(&mut pool.acquire().await.unwrap(), uuid::Uuid::nil()).await,
        Err(DbError::NotFound)
    ));
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn failed_insert_leaves_nothing(pool: PgPool) {
    let mut input = sample(&pool).await;
    input.category_ids = vec![uuid::Uuid::nil()];
    assert!(matches!(
        insert(&pool, &input).await,
        Err(DbError::Rejected(_))
    ));
    let page = associations::search(&pool, &AssociationQuery::default(), None)
        .await
        .unwrap();
    assert_eq!(page.total, 0);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn database_refuses_inconsistent_data(pool: PgPool) {
    let id = insert(&pool, &sample(&pool).await).await.unwrap();
    for sql in [
        // Publication sans date de vérification.
        "UPDATE associations SET verified_at = NULL WHERE id = $1",
        "UPDATE associations SET status = 'inconnu' WHERE id = $1",
        "UPDATE associations SET latitude = 91, longitude = 0 WHERE id = $1",
        "UPDATE associations SET latitude = 1, longitude = NULL WHERE id = $1",
        "UPDATE associations SET website = 'javascript:alert(1)' WHERE id = $1",
        "UPDATE association_opening_hours SET closing_time = '01:00' WHERE association_id = $1",
        "UPDATE association_opening_hours SET weekday = 8 WHERE association_id = $1",
        // Une ville qui a des associations ne peut pas disparaître.
        "DELETE FROM cities WHERE id = (SELECT city_id FROM associations WHERE id = $1)",
    ] {
        assert!(
            sqlx::query(sql).bind(id).execute(&pool).await.is_err(),
            "{sql}"
        );
    }
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn cities_can_be_managed(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let mut metz = CityInput {
        name: "Metz".into(),
        slug: "metz".into(),
        postal_codes: vec!["57000".into()],
        region: None,
    };
    let id = cities::insert(&mut conn, &metz).await.unwrap();
    metz.region = Some("Grand Est".into());
    cities::update(&mut conn, id, &metz).await.unwrap();
    assert_eq!(
        cities::find_by_slug(&pool, "metz")
            .await
            .unwrap()
            .region
            .as_deref(),
        Some("Grand Est")
    );
    assert!(matches!(
        cities::insert(&mut conn, &metz).await,
        Err(DbError::Conflict(_))
    ));
    assert_eq!(
        cities::find_id_by_name(&mut conn, " METZ ").await.unwrap(),
        Some(id)
    );
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn suggestions_are_reviewed_once(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let input = SuggestionInput {
        name: "Nouvelle".into(),
        city: "Metz".into(),
        contact_email: Some("a@example.org".into()),
        source_url: "https://example.org".into(),
        ..Default::default()
    };
    let id = suggestions::insert(&mut conn, &input, None).await.unwrap();
    assert_eq!(
        suggestions::lock(&mut conn, id).await.unwrap().status,
        SuggestionStatus::Pending
    );
    suggestions::set_reviewed(&mut conn, id, SuggestionStatus::Rejected, None)
        .await
        .unwrap();
    let again = suggestions::set_reviewed(&mut conn, id, SuggestionStatus::Approved, None).await;
    assert!(matches!(again, Err(DbError::Conflict(_))));

    // L'e-mail n'est effacé qu'une fois le délai écoulé.
    assert_eq!(
        suggestions::purge_contact_emails(&pool, 90).await.unwrap(),
        0
    );
    sqlx::query("UPDATE suggestions SET reviewed_at = now() - interval '91 days'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        suggestions::purge_contact_emails(&pool, 90).await.unwrap(),
        1
    );
    let left = suggestions::list(&pool, None).await.unwrap();
    assert_eq!(left[0].contact_email, None);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn expired_sessions_are_ignored(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let hash = "$argon2id$v=19$essai";
    let admin = admins::insert(&mut conn, " Admin@Example.org ", hash, AdminRole::Admin)
        .await
        .unwrap();
    admins::open_session(&mut conn, admin, &[1; 32], 8)
        .await
        .unwrap();
    admins::open_session(&mut conn, admin, &[2; 32], 0)
        .await
        .unwrap();
    let live = admins::find_by_session(&pool, &[1; 32])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(live.email, "admin@example.org");
    assert!(
        admins::find_by_session(&pool, &[2; 32])
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(admins::purge_expired_sessions(&pool).await.unwrap(), 1);
    // Un mot de passe en clair ne peut pas être enregistré.
    assert!(
        admins::insert(&mut conn, "b@example.org", "secret", AdminRole::Admin)
            .await
            .is_err()
    );

    audit::record(&mut conn, Some(admin), "test", "city", None)
        .await
        .unwrap();
    assert_eq!(
        audit::list(&pool).await.unwrap()[0].admin_email.as_deref(),
        Some("admin@example.org")
    );
    assert!(reports::list(&pool).await.unwrap().is_empty());
}
