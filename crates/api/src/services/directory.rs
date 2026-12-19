//! Modification de l'annuaire. Chaque opération est journalisée dans la même
//! transaction : il n'existe pas de changement sans trace.

use crate::error::AppResult;
use distrup_database::{
    PgPool,
    repositories::{admins::Admin, associations, audit, cities},
};
use distrup_shared::{AssociationInput, CityInput};
use uuid::Uuid;

pub(crate) async fn create_association(
    pool: &PgPool,
    admin: &Admin,
    input: &AssociationInput,
) -> AppResult<Uuid> {
    let mut tx = pool.begin().await?;
    let id = associations::insert(&mut tx, input).await?;
    audit::record(&mut tx, Some(admin.id), "create", "association", Some(id)).await?;
    tx.commit().await?;
    Ok(id)
}

pub(crate) async fn update_association(
    pool: &PgPool,
    admin: &Admin,
    id: Uuid,
    input: &AssociationInput,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    associations::update(&mut tx, id, input).await?;
    audit::record(&mut tx, Some(admin.id), "update", "association", Some(id)).await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn archive_association(pool: &PgPool, admin: &Admin, id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    associations::archive(&mut tx, id).await?;
    audit::record(&mut tx, Some(admin.id), "archive", "association", Some(id)).await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn create_city(
    pool: &PgPool,
    admin: &Admin,
    input: &CityInput,
) -> AppResult<Uuid> {
    let mut tx = pool.begin().await?;
    let id = cities::insert(&mut tx, input).await?;
    audit::record(&mut tx, Some(admin.id), "create", "city", Some(id)).await?;
    tx.commit().await?;
    Ok(id)
}

pub(crate) async fn update_city(
    pool: &PgPool,
    admin: &Admin,
    id: Uuid,
    input: &CityInput,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    cities::update(&mut tx, id, input).await?;
    audit::record(&mut tx, Some(admin.id), "update", "city", Some(id)).await?;
    tx.commit().await?;
    Ok(())
}
