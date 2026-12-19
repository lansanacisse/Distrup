//! Lecture de l'annuaire et envoi des contributions.

use super::{API_URL, Reply, http, local, not_found, time};
use distrup_domain::{ReportStatus, SuggestionStatus};
use distrup_shared::{
    ApiError, Association, AssociationQuery, Category, City, Fixtures, MAX_PER_PAGE, Page, Report,
    ReportInput, Suggestion, SuggestionInput,
};
use gloo_net::http::Method;
use std::sync::LazyLock;
use uuid::Uuid;

pub(super) static DIRECTORY: LazyLock<Fixtures> = LazyLock::new(Fixtures::directory);

/// Écarte ce qui a été gardé sur l'appareil pour une fiche disparue. Avec
/// l'API, seul le serveur le sait.
pub fn may_exist(id: Uuid) -> bool {
    API_URL.is_some() || DIRECTORY.associations.iter().any(|a| a.id == id)
}

pub fn query_string(query: &AssociationQuery) -> String {
    serde_urlencoded::to_string(query).unwrap_or_default()
}

pub async fn cities() -> Reply<Vec<City>> {
    match API_URL {
        Some(api) => http::get(api, "/cities").await,
        None => Ok(DIRECTORY.cities.clone()),
    }
}

pub async fn city(slug: String) -> Reply<City> {
    match API_URL {
        Some(api) => http::get(api, &format!("/cities/{slug}")).await,
        None => DIRECTORY
            .cities
            .iter()
            .find(|city| city.slug == slug)
            .cloned()
            .ok_or_else(not_found),
    }
}

pub async fn categories() -> Reply<Vec<Category>> {
    match API_URL {
        Some(api) => http::get(api, "/categories").await,
        None => Ok(DIRECTORY.categories.clone()),
    }
}

pub async fn associations(query: AssociationQuery) -> Reply<Page<Association>> {
    match API_URL {
        Some(api) => http::get(api, &format!("/associations?{}", query_string(&query))).await,
        None => Ok(query.apply(&DIRECTORY.associations)),
    }
}

/// Toutes les fiches publiées, page après page.
pub async fn all_associations(mut query: AssociationQuery) -> Reply<Vec<Association>> {
    let mut all = Vec::new();
    query.per_page = Some(MAX_PER_PAGE);
    for number in 1.. {
        query.page = Some(number);
        let page = associations(query.clone()).await?;
        let last = number >= page.page_count();
        all.extend(page.items);
        if last {
            break;
        }
    }
    Ok(all)
}

pub async fn association(slug: String) -> Reply<Association> {
    match API_URL {
        Some(api) => http::get(api, &format!("/associations/{slug}")).await,
        None => DIRECTORY
            .associations
            .iter()
            .find(|a| a.slug == slug && a.status.is_public())
            .cloned()
            .ok_or_else(not_found),
    }
}

fn storage_refused() -> ApiError {
    ApiError::new(
        "storage",
        "Votre navigateur refuse l'enregistrement local (navigation privée ?).",
    )
}

/// `input` doit déjà être validé.
pub async fn suggest(input: SuggestionInput) -> Reply<()> {
    if let Some(api) = API_URL {
        return http::submit(api, Method::POST, "/suggestions", &input).await;
    }
    let mut list = local::suggestions();
    let city = distrup_domain::text::slugify(&input.city);
    list.insert(
        0,
        Suggestion {
            id: Uuid::new_v4(),
            city_id: DIRECTORY
                .cities
                .iter()
                .find(|c| c.slug == city)
                .map(|c| c.id),
            name: input.name,
            city_name: input.city,
            address: input.address,
            schedule: input.schedule,
            description: input.description,
            website: input.website,
            contact_email: input.contact_email,
            source_url: Some(input.source_url),
            status: SuggestionStatus::Pending,
            association_id: None,
            created_at: time::now(),
            reviewed_at: None,
        },
    );
    local::save_suggestions(&list)
        .then_some(())
        .ok_or_else(storage_refused)
}

/// `input` doit déjà être validé.
pub async fn report(input: ReportInput) -> Reply<()> {
    if let Some(api) = API_URL {
        return http::submit(api, Method::POST, "/reports", &input).await;
    }
    let target = association(input.association).await?;
    let mut list = local::reports();
    list.insert(
        0,
        Report {
            id: Uuid::new_v4(),
            association_id: target.id,
            association_name: target.name,
            kind: input.kind,
            message: input.message,
            contact_email: input.contact_email,
            status: ReportStatus::Open,
            created_at: time::now(),
        },
    );
    local::save_reports(&list)
        .then_some(())
        .ok_or_else(storage_refused)
}
