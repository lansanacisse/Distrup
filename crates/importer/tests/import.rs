//! Import complet dans une vraie base PostgreSQL.

#![allow(clippy::unwrap_used)]

use distrup_database::{
    MIGRATOR, PgPool,
    repositories::{associations, cities, suggestions},
};
use distrup_domain::{AssociationStatus, SuggestionStatus};
use distrup_importer::{Options, convert::Export, run};
use distrup_shared::AssociationQuery;
use serde_json::json;

fn nancy() -> Export {
    let raw = include_str!("../../../legacy/foodcampus/firebase/data/nancy.json");
    serde_json::from_str(raw).unwrap()
}

async fn count(pool: &PgPool, status: Option<AssociationStatus>) -> i64 {
    associations::search(pool, &AssociationQuery::default(), status)
        .await
        .unwrap()
        .total
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn nancy_file_is_imported_once(pool: PgPool) {
    let dry = Options {
        dry_run: true,
        ..Default::default()
    };
    let preview = run(&pool, &nancy(), dry).await.unwrap();
    assert_eq!(preview.created.len(), 7);
    assert_eq!(count(&pool, None).await, 0);

    let first = run(&pool, &nancy(), Options::default()).await.unwrap();
    assert_eq!(first.created, preview.created);
    assert!(first.rejected.is_empty() && first.created_cities.is_empty());
    // Rien n'est public tant qu'un administrateur n'a pas vérifié.
    assert_eq!(count(&pool, Some(AssociationStatus::Pending)).await, 7);

    let second = run(&pool, &nancy(), Options::default()).await.unwrap();
    assert!(second.created.is_empty());
    assert_eq!(second.already_imported.len(), 7);
    assert_eq!(count(&pool, None).await, 7);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn verified_flag_can_be_trusted(pool: PgPool) {
    let options = Options {
        publish_verified: true,
        ..Default::default()
    };
    run(&pool, &nancy(), options).await.unwrap();
    assert_eq!(count(&pool, Some(AssociationStatus::Published)).await, 5);
    assert_eq!(count(&pool, Some(AssociationStatus::Pending)).await, 2);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn duplicates_and_errors_are_reported(pool: PgPool) {
    let export: Export = serde_json::from_value(json!({
        "cities": {"metz": {"name": "Metz", "slug": "metz"}, "x": {"name": "Y", "slug": "y"}},
        "associations": {
            "a": {"name": "Épicerie", "city_slug": "metz", "city_name": "Metz"},
            "b": {"name": "epicerie ", "city_slug": "metz", "city_name": "Metz"},
            "c": {"name": "Sans ville"},
            "d": {"name": "", "city_slug": "ailleurs", "city_name": "Ailleurs"}
        },
        "suggestions": {
            "s": {"name": "S", "city": "metz", "frequency": "weekly", "uid": "secret",
                  "status": "rejected", "submitted_at": "2026-11-20T10:00:00Z"}
        }
    }))
    .unwrap();
    let summary = run(&pool, &export, Options::default()).await.unwrap();
    assert_eq!(summary.created, ["associations/a", "suggestions/s"]);
    assert_eq!(summary.duplicates, ["associations/b"]);
    assert_eq!(summary.created_cities, ["metz"]);
    let rejected: Vec<_> = summary.rejected.keys().collect();
    assert_eq!(rejected, ["associations/c", "associations/d"]);
    assert!(summary.warnings.contains_key("cities/x"));

    let metz = cities::find_by_slug(&pool, "metz").await.unwrap();
    let found = suggestions::list(&pool, None).await.unwrap();
    assert_eq!(found[0].status, SuggestionStatus::Rejected);
    assert_eq!(found[0].city_id, Some(metz.id));
    assert_eq!(
        found[0].created_at.to_rfc3339(),
        "2026-11-20T10:00:00+00:00"
    );
}
