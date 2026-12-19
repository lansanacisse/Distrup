use crate::{
    error::{AppError, AppResult},
    extract::{Body, Params, Segment, Valid},
    middleware::auth::{Editor, Session},
    services::{directory, moderation},
    state::AppState,
};
use axum::{Json, extract::State, http::StatusCode};
use distrup_database::repositories::{associations, audit, reports, suggestions};
use distrup_domain::{AssociationStatus, SuggestionStatus};
use distrup_shared::{
    Association, AssociationInput, AssociationQuery, AuditEntry, CityInput, Created, Dashboard,
    Page, Report, ReviewInput, Suggestion,
};
use serde::Deserialize;
use uuid::Uuid;

type CreatedResponse = (StatusCode, Json<Created>);

fn created(id: Uuid) -> CreatedResponse {
    (StatusCode::CREATED, Json(Created { id }))
}

#[derive(Deserialize)]
pub struct StatusFilter<T> {
    status: Option<T>,
}

pub async fn dashboard(State(state): State<AppState>) -> AppResult<Json<Dashboard>> {
    Ok(Json(audit::dashboard(&state.pool).await?))
}

pub async fn audit_logs(
    State(state): State<AppState>,
    Editor(_): Editor,
) -> AppResult<Json<Vec<AuditEntry>>> {
    Ok(Json(audit::list(&state.pool).await?))
}

// Modération : ouverte aux deux rôles.

pub async fn suggestions(
    State(state): State<AppState>,
    Params(filter): Params<StatusFilter<SuggestionStatus>>,
) -> AppResult<Json<Vec<Suggestion>>> {
    Ok(Json(suggestions::list(&state.pool, filter.status).await?))
}

pub async fn approve(
    State(state): State<AppState>,
    session: Session,
    Segment(id): Segment<Uuid>,
    Body(review): Body<ReviewInput>,
) -> AppResult<CreatedResponse> {
    let draft = moderation::approve(&state.pool, &session.admin, id, &review).await?;
    Ok(created(draft))
}

pub async fn reject(
    State(state): State<AppState>,
    session: Session,
    Segment(id): Segment<Uuid>,
    Body(review): Body<ReviewInput>,
) -> AppResult<StatusCode> {
    moderation::reject(&state.pool, &session.admin, id, &review).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reports(State(state): State<AppState>) -> AppResult<Json<Vec<Report>>> {
    Ok(Json(reports::list(&state.pool).await?))
}

pub async fn resolve_report(
    State(state): State<AppState>,
    session: Session,
    Segment(id): Segment<Uuid>,
) -> AppResult<StatusCode> {
    moderation::resolve_report(&state.pool, &session.admin, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Toutes les fiches, brouillons et archives compris.
pub async fn associations(
    State(state): State<AppState>,
    Params(query): Params<AssociationQuery>,
    Params(filter): Params<StatusFilter<AssociationStatus>>,
) -> AppResult<Json<Page<Association>>> {
    Ok(Json(
        associations::search(&state.pool, &query, filter.status).await?,
    ))
}

pub async fn association(
    State(state): State<AppState>,
    Segment(id): Segment<Uuid>,
) -> AppResult<Json<Association>> {
    let query = AssociationQuery {
        ids: Some(id.to_string()),
        ..Default::default()
    };
    let mut page = associations::search(&state.pool, &query, None).await?;
    page.items.pop().map(Json).ok_or(AppError::NotFound)
}

// Annuaire : réservé aux administrateurs (extracteur `Editor`).

pub async fn create_association(
    State(state): State<AppState>,
    Editor(admin): Editor,
    Valid(input): Valid<AssociationInput>,
) -> AppResult<CreatedResponse> {
    let id = directory::create_association(&state.pool, &admin, &input).await?;
    Ok(created(id))
}

pub async fn update_association(
    State(state): State<AppState>,
    Editor(admin): Editor,
    Segment(id): Segment<Uuid>,
    Valid(input): Valid<AssociationInput>,
) -> AppResult<StatusCode> {
    directory::update_association(&state.pool, &admin, id, &input).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE` archive la fiche : aucune donnée n'est effacée.
pub async fn archive_association(
    State(state): State<AppState>,
    Editor(admin): Editor,
    Segment(id): Segment<Uuid>,
) -> AppResult<StatusCode> {
    directory::archive_association(&state.pool, &admin, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_city(
    State(state): State<AppState>,
    Editor(admin): Editor,
    Valid(input): Valid<CityInput>,
) -> AppResult<CreatedResponse> {
    let id = directory::create_city(&state.pool, &admin, &input).await?;
    Ok(created(id))
}

pub async fn update_city(
    State(state): State<AppState>,
    Editor(admin): Editor,
    Segment(id): Segment<Uuid>,
    Valid(input): Valid<CityInput>,
) -> AppResult<StatusCode> {
    directory::update_city(&state.pool, &admin, id, &input).await?;
    Ok(StatusCode::NO_CONTENT)
}
