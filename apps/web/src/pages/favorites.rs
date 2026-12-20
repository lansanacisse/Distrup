use super::PageHeader;
use crate::i18n::t;
use crate::{
    components::{AssociationList, EmptyState, PageTitle, Sticker, loaded, url},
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
        <PageTitle text=t("Favoris") />
        <PageHeader title=t("Favoris") />
        <div class="wrap">
            {loaded(
                found,
                |associations| {
                    if associations.is_empty() {
                        view! {
                            <EmptyState
                                sticker=Sticker::Favorites title=t("Aucun favori")
                            >
                                <a class="btn-primary" href=url("/associations")>
                                    {t("Parcourir l'annuaire")}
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
