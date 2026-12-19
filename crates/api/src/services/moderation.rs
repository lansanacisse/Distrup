//! Contributions des visiteurs : réception et décisions.

use crate::error::{AppError, AppResult};
use distrup_database::{
    DbError, PgPool,
    repositories::{admins::Admin, associations, audit, cities, reports, suggestions},
};
use distrup_domain::SuggestionStatus;
use distrup_shared::{AssociationInput, ReportInput, ReviewInput, Suggestion, SuggestionInput};
use uuid::Uuid;

pub(crate) async fn submit_suggestion(pool: &PgPool, input: &SuggestionInput) -> AppResult<()> {
    if input.nickname.is_some() {
        // Robot : réponse normale, pour ne pas lui signaler le piège.
        tracing::info!("suggestion ignorée (champ piège)");
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    let city_id = cities::find_id_by_name(&mut tx, &input.city).await?;
    let id = suggestions::insert(&mut tx, input, city_id).await?;
    suggestions::add_event(&mut tx, id, None, "submitted", None).await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn submit_report(pool: &PgPool, input: &ReportInput) -> AppResult<()> {
    if input.nickname.is_some() {
        tracing::info!("signalement ignoré (champ piège)");
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    let association = match associations::published_id(&mut tx, &input.association).await {
        Err(DbError::NotFound) => {
            return Err(AppError::field(
                "association",
                "Choisissez une association de l'annuaire.",
            ));
        }
        other => other?,
    };
    reports::insert(&mut tx, association, input).await?;
    tx.commit().await?;
    Ok(())
}

fn check_comment(review: &ReviewInput) -> AppResult<Option<&str>> {
    let comment = review.comment.as_deref().map(str::trim);
    if comment.is_some_and(|c| c.chars().count() > 1000) {
        return Err(AppError::field("comment", "1000 caractères au maximum."));
    }
    Ok(comment.filter(|c| !c.is_empty()))
}

fn check_transition(suggestion: &Suggestion, next: SuggestionStatus) -> AppResult<()> {
    if suggestion.status.can_transition_to(next) {
        Ok(())
    } else {
        Err(AppError::Conflict(
            "Cette suggestion a déjà été traitée.".into(),
        ))
    }
}

/// Accepte une suggestion et prépare un brouillon. Rien n'est publié : un
/// administrateur doit compléter, vérifier puis publier la fiche.
pub(crate) async fn approve(
    pool: &PgPool,
    admin: &Admin,
    id: Uuid,
    review: &ReviewInput,
) -> AppResult<Uuid> {
    let comment = check_comment(review)?;
    let mut tx = pool.begin().await?;
    let suggestion = suggestions::lock(&mut tx, id).await?;
    check_transition(&suggestion, SuggestionStatus::Approved)?;
    let Some(city_id) = review.city_id.or(suggestion.city_id) else {
        return Err(AppError::field(
            "city_id",
            "Cette ville n'est pas dans l'annuaire : ajoutez-la ou choisissez-en une.",
        ));
    };
    let draft = AssociationInput::from_suggestion(&suggestion, city_id);
    let association = associations::insert(&mut tx, &draft).await?;
    suggestions::set_reviewed(&mut tx, id, SuggestionStatus::Approved, Some(association)).await?;
    suggestions::add_event(&mut tx, id, Some(admin.id), "approved", comment).await?;
    audit::record(&mut tx, Some(admin.id), "approve", "suggestion", Some(id)).await?;
    audit::record(
        &mut tx,
        Some(admin.id),
        "create",
        "association",
        Some(association),
    )
    .await?;
    tx.commit().await?;
    Ok(association)
}

pub(crate) async fn reject(
    pool: &PgPool,
    admin: &Admin,
    id: Uuid,
    review: &ReviewInput,
) -> AppResult<()> {
    let comment = check_comment(review)?;
    let mut tx = pool.begin().await?;
    let suggestion = suggestions::lock(&mut tx, id).await?;
    check_transition(&suggestion, SuggestionStatus::Rejected)?;
    suggestions::set_reviewed(&mut tx, id, SuggestionStatus::Rejected, None).await?;
    suggestions::add_event(&mut tx, id, Some(admin.id), "rejected", comment).await?;
    audit::record(&mut tx, Some(admin.id), "reject", "suggestion", Some(id)).await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn resolve_report(pool: &PgPool, admin: &Admin, id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    reports::resolve(&mut tx, id).await?;
    audit::record(&mut tx, Some(admin.id), "resolve", "report", Some(id)).await?;
    tx.commit().await?;
    Ok(())
}
