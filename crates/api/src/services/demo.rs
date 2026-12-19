//! Remplit une base de développement avec les fiches fictives.

use distrup_database::{
    DbResult, PgPool,
    repositories::{associations, cities},
};
use distrup_shared::{AssociationInput, Fixtures};

/// Ajoute les fiches fictives absentes. Rejouable sans créer de doublon.
pub async fn seed(pool: &PgPool) -> DbResult<usize> {
    let known_cities = cities::list(pool).await?;
    let known_categories = cities::categories(pool).await?;
    let mut added = 0;
    let mut tx = pool.begin().await?;
    for association in Fixtures::demo().associations {
        // Les identifiants des fixtures ne sont pas ceux de la base.
        let Some(city) = known_cities
            .iter()
            .find(|c| c.slug == association.city.slug)
        else {
            continue;
        };
        let known = associations::find_duplicate(&mut tx, city.id, &association.name).await?;
        if known.is_some() {
            continue;
        }
        let mut input = AssociationInput::from(&association);
        input.city_id = city.id;
        input.category_ids = known_categories
            .iter()
            .filter(|k| association.categories.iter().any(|c| c.slug == k.slug))
            .map(|k| k.id)
            .collect();
        associations::insert(&mut tx, &input).await?;
        added += 1;
    }
    tx.commit().await?;
    Ok(added)
}
