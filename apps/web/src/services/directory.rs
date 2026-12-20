//! Lecture de l'annuaire et envoi des contributions.

use super::{API_URL, Reply, http, local, not_found, supabase, time};
use distrup_domain::{ReportStatus, SuggestionStatus};
use distrup_shared::{
    ApiError, Association, AssociationQuery, Category, City, Fixtures, MAX_PER_PAGE, Page, Report,
    ReportInput, Suggestion, SuggestionInput,
};
use gloo_net::http::Method;
use std::sync::OnceLock;
use uuid::Uuid;

/// Annuaire lu dans Supabase au démarrage.
static LIVE: OnceLock<Fixtures> = OnceLock::new();
/// Copie contenue dans le site, si Supabase est en pause ou injoignable.
static BUNDLED: OnceLock<Fixtures> = OnceLock::new();

/// À attendre avant d'afficher le site.
pub async fn load() {
    if API_URL.is_some() {
        return;
    }
    match supabase::directory().await {
        Ok(directory) => {
            let _ = LIVE.set(directory);
        }
        Err(error) => leptos::logging::warn!("copie de l'annuaire : {}", error.message),
    }
}

fn directory() -> &'static Fixtures {
    LIVE.get()
        .unwrap_or_else(|| BUNDLED.get_or_init(Fixtures::directory))
}

/// Écarte ce qui a été gardé sur l'appareil pour une fiche disparue. Seul
/// l'annuaire à jour permet de le savoir.
pub fn may_exist(id: Uuid) -> bool {
    LIVE.get()
        .is_none_or(|live| live.associations.iter().any(|a| a.id == id))
}

pub fn query_string(query: &AssociationQuery) -> String {
    serde_urlencoded::to_string(query).unwrap_or_default()
}

pub async fn cities() -> Reply<Vec<City>> {
    match API_URL {
        Some(api) => http::get(api, "/cities").await,
        None => Ok(directory().cities.clone()),
    }
}

pub async fn categories() -> Reply<Vec<Category>> {
    match API_URL {
        Some(api) => http::get(api, "/categories").await,
        None => Ok(directory().categories.clone()),
    }
}

pub async fn associations(query: AssociationQuery) -> Reply<Page<Association>> {
    match API_URL {
        Some(api) => http::get(api, &format!("/associations?{}", query_string(&query))).await,
        None => Ok(query.apply(&directory().associations)),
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
        None => directory()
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
            city_id: directory()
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
