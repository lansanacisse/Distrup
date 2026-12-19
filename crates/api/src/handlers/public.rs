use crate::{
    error::AppResult,
    extract::{Params, Segment, Valid},
    services::moderation,
    state::AppState,
};
use axum::{Json, extract::State, http::StatusCode};
use distrup_database::repositories::{associations, cities};
use distrup_domain::AssociationStatus;
use distrup_shared::{
    Association, AssociationQuery, Category, City, CollectionPointEntry, DistributionEntry, Page,
    ReportInput, SuggestionInput,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CityFilter {
    city: Option<String>,
}

pub async fn health(State(state): State<AppState>) -> AppResult<&'static str> {
    distrup_database::sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await?;
    Ok("ok")
}

pub async fn cities(State(state): State<AppState>) -> AppResult<Json<Vec<City>>> {
    Ok(Json(cities::list(&state.pool).await?))
}

pub async fn city(
    State(state): State<AppState>,
    Segment(slug): Segment<String>,
) -> AppResult<Json<City>> {
    Ok(Json(cities::find_by_slug(&state.pool, &slug).await?))
}

pub async fn categories(State(state): State<AppState>) -> AppResult<Json<Vec<Category>>> {
    Ok(Json(cities::categories(&state.pool).await?))
}

pub async fn associations(
    State(state): State<AppState>,
    Params(query): Params<AssociationQuery>,
) -> AppResult<Json<Page<Association>>> {
    let published = Some(AssociationStatus::Published);
    Ok(Json(
        associations::search(&state.pool, &query, published).await?,
    ))
}

pub async fn association(
    State(state): State<AppState>,
    Segment(slug): Segment<String>,
) -> AppResult<Json<Association>> {
    Ok(Json(
        associations::find_published(&state.pool, &slug).await?,
    ))
}

pub async fn distributions(
    State(state): State<AppState>,
    Params(filter): Params<CityFilter>,
) -> AppResult<Json<Vec<DistributionEntry>>> {
    let city = filter.city.as_deref();
    Ok(Json(associations::distributions(&state.pool, city).await?))
}

pub async fn collections(
    State(state): State<AppState>,
    Params(filter): Params<CityFilter>,
) -> AppResult<Json<Vec<CollectionPointEntry>>> {
    let city = filter.city.as_deref();
    Ok(Json(
        associations::collection_points(&state.pool, city).await?,
    ))
}

pub async fn suggest(
    State(state): State<AppState>,
    Valid(input): Valid<SuggestionInput>,
) -> AppResult<StatusCode> {
    moderation::submit_suggestion(&state.pool, &input).await?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn report(
    State(state): State<AppState>,
    Valid(input): Valid<ReportInput>,
) -> AppResult<StatusCode> {
    moderation::submit_report(&state.pool, &input).await?;
    Ok(StatusCode::ACCEPTED)
}
