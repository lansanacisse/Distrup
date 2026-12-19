use super::PageHeader;
use crate::{
    components::{AssociationList, EmptyState, PageTitle, loaded, url},
    services::{directory::all_associations, favorites::Favorites},
};
use distrup_shared::{AssociationQuery, MAX_IDS};
use leptos::prelude::*;

#[component]
pub fn FavoritesPage() -> impl IntoView {
    let favorites = Favorites::expect();
    let found = LocalResource::new(move || {
        let ids: Vec<String> = favorites
            .ids()
            .iter()
            .take(MAX_IDS)
            .map(ToString::to_string)
            .collect();
        async move {
            if ids.is_empty() {
                return Ok(vec![]);
            }
            all_associations(AssociationQuery {
                ids: Some(ids.join(",")),
                ..Default::default()
            })
            .await
        }
    });
    view! {
        <PageTitle text="Favoris" />
        <PageHeader
            title="Favoris"
            text="Vos associations, enregistrées dans ce navigateur uniquement. Aucun compte nécessaire."
        />
        <div class="wrap">
            {loaded(
                found,
                |associations| {
                    if associations.is_empty() {
                        view! {
                            <EmptyState
                                title="Pas encore de favori"
                                text="Touchez le cœur d'une association pour la retrouver ici."
                            >
                                <a class="btn-primary" href=url("/associations")>
                                    "Parcourir l'annuaire"
                                </a>
                            </EmptyState>
                        }
                            .into_any()
                    } else {
                        view! { <AssociationList associations /> }.into_any()
                    }
                },
            )}
        </div>
    }
}
