//! Reprise des données de foodCampus (Firestore) dans PostgreSQL.
//!
//! Un import se fait en une seule transaction, peut être rejoué sans créer de
//! doublon, et ne modifie jamais une fiche déjà présente. Rien n'est jamais
//! écrit dans Firebase.

pub mod convert;

use convert::{Export, LegacyCity};
use distrup_database::{
    DbResult, PgConnection, PgPool,
    repositories::{associations, cities, legacy, suggestions},
};
use distrup_shared::CityInput;
use serde::Serialize;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Fait tout, vérifie tout, puis annule.
    pub dry_run: bool,
    /// Publie directement les fiches marquées `is_verified`.
    pub publish_verified: bool,
}

/// Bilan d'un import, identifiants de documents Firestore à l'appui.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Summary {
    pub dry_run: bool,
    pub created_cities: Vec<String>,
    pub created: Vec<String>,
    /// Déjà repris lors d'un import précédent.
    pub already_imported: Vec<String>,
    /// Même nom dans la même ville : à fusionner à la main.
    pub duplicates: Vec<String>,
    pub rejected: BTreeMap<String, Vec<String>>,
    pub warnings: BTreeMap<String, Vec<String>>,
}

impl Summary {
    fn handled(&self) -> usize {
        self.created.len()
            + self.already_imported.len()
            + self.duplicates.len()
            + self.rejected.len()
    }
}

async fn ensure_city(
    conn: &mut PgConnection,
    city: &LegacyCity,
    summary: &mut Summary,
) -> DbResult<Uuid> {
    if let Some(id) = cities::find_id_by_slug(conn, &city.slug).await? {
        return Ok(id);
    }
    let input = CityInput {
        name: city.name.clone(),
        slug: city.slug.clone(),
        ..Default::default()
    };
    let id = cities::insert(conn, &input).await?;
    summary.created_cities.push(city.slug.clone());
    Ok(id)
}

pub async fn run(pool: &PgPool, export: &Export, options: Options) -> anyhow::Result<Summary> {
    let mut summary = Summary {
        dry_run: options.dry_run,
        ..Default::default()
    };
    let mut tx = pool.begin().await?;
    import_cities(&mut tx, export, &mut summary).await?;
    import_associations(&mut tx, export, options, &mut summary).await?;
    import_suggestions(&mut tx, export, &mut summary).await?;

    // Contrôles de cohérence avant de valider la transaction.
    let expected = export.associations.len() + export.suggestions.len();
    anyhow::ensure!(
        summary.handled() == expected,
        "{expected} documents lus mais {} traités",
        summary.handled()
    );
    let dangling = legacy::count_dangling(&mut tx).await?;
    anyhow::ensure!(dangling == 0, "{dangling} référence(s) sans fiche associée");

    if options.dry_run {
        tx.rollback().await?;
    } else {
        tx.commit().await?;
    }
    Ok(summary)
}

async fn import_cities(
    conn: &mut PgConnection,
    export: &Export,
    summary: &mut Summary,
) -> anyhow::Result<()> {
    let listed = export
        .cities
        .iter()
        .map(|(id, doc)| (Some(id.as_str()), doc));
    let single = export.city.iter().map(|doc| (None, doc));
    for (id, doc) in listed.chain(single) {
        match convert::city(id, doc) {
            Ok(city) => {
                ensure_city(conn, &city, summary).await?;
            }
            Err(errors) => {
                let key = format!("cities/{}", id.unwrap_or("?"));
                summary.warnings.insert(key, errors);
            }
        }
    }
    Ok(())
}

async fn import_associations(
    conn: &mut PgConnection,
    export: &Export,
    options: Options,
    summary: &mut Summary,
) -> anyhow::Result<()> {
    for (id, doc) in &export.associations {
        let key = format!("associations/{id}");
        if legacy::find(conn, "associations", id).await?.is_some() {
            summary.already_imported.push(key);
            continue;
        }
        let Some(city) = convert::city_of(doc) else {
            let reason = vec!["city_slug ou city_name manquant ou invalide".into()];
            summary.rejected.insert(key, reason);
            continue;
        };
        // Converti avant toute écriture : un refus ne crée pas de ville.
        let mut converted = match convert::association(doc, Uuid::nil(), options.publish_verified) {
            Ok(converted) => converted,
            Err(errors) => {
                summary.rejected.insert(key, errors);
                continue;
            }
        };
        let city_id = ensure_city(conn, &city, summary).await?;
        converted.value.city_id = city_id;
        let known = associations::find_duplicate(conn, city_id, &converted.value.name).await?;
        if known.is_some() {
            summary.duplicates.push(key);
            continue;
        }
        let entity = associations::insert(conn, &converted.value).await?;
        legacy::remember(conn, "associations", id, entity).await?;
        if !converted.warnings.is_empty() {
            summary.warnings.insert(key.clone(), converted.warnings);
        }
        summary.created.push(key);
    }
    Ok(())
}

async fn import_suggestions(
    conn: &mut PgConnection,
    export: &Export,
    summary: &mut Summary,
) -> anyhow::Result<()> {
    for (id, doc) in &export.suggestions {
        let key = format!("suggestions/{id}");
        if legacy::find(conn, "suggestions", id).await?.is_some() {
            summary.already_imported.push(key);
            continue;
        }
        let found = match convert::suggestion(doc) {
            Ok(found) => found,
            Err(errors) => {
                summary.rejected.insert(key, errors);
                continue;
            }
        };
        let city_id = cities::find_id_by_name(conn, &found.input.city).await?;
        let entity = suggestions::insert(conn, &found.input, city_id).await?;
        legacy::restore_suggestion(conn, entity, found.status, found.created_at).await?;
        suggestions::add_event(conn, entity, None, "imported", None).await?;
        legacy::remember(conn, "suggestions", id, entity).await?;
        summary.created.push(key);
    }
    Ok(())
}
