use super::PageHeader;
use crate::i18n::t;
use crate::{
    components::{DistributionRow, EmptyState, PageTitle, Sticker, loaded, url},
    services::{directory::all_associations, registrations::Registrations, time},
};
use distrup_shared::{Association, AssociationQuery, MAX_IDS};
use leptos::prelude::*;
use std::collections::BTreeSet;

#[component]
pub fn RegistrationsPage() -> impl IntoView {
    let registrations = Registrations::expect();
    let found = LocalResource::new(move || {
        let ids: BTreeSet<String> = registrations
            .list()
            .iter()
            .map(|r| r.association.to_string())
            .collect();
        async move {
            let ids: Vec<_> = ids.into_iter().collect();
            let mut all = vec![];
            for ids in ids.chunks(MAX_IDS) {
                all.extend(
                    all_associations(AssociationQuery {
                        ids: Some(ids.join(",")),
                        ..Default::default()
                    })
                    .await?,
                );
            }
            Ok(all)
        }
    });
    view! {
        <PageTitle text=t("Mes inscriptions") />
        <PageHeader title=t("Mes inscriptions") />
        <div class="wrap">
            {loaded(found, move |associations| view! { <List associations /> })}
        </div>
    }
}

#[component]
fn List(associations: Vec<Association>) -> impl IntoView {
    let now = time::local_now();
    let mut rows: Vec<_> = Registrations::expect()
        .list()
        .into_iter()
        .filter_map(|r| {
            let association = associations.iter().find(|a| a.id == r.association)?;
            let distribution = association
                .distributions
                .iter()
                .find(|d| d.title == r.distribution)?;
            let slot = association.next_slot(distribution, now);
            Some((association.clone(), distribution.clone(), slot))
        })
        .collect();
    // Les distributions sans date certaine viennent en dernier.
    rows.sort_by_key(|(_, _, slot)| (slot.is_none(), slot.as_ref().map(|s| s.date)));
    if rows.is_empty() {
        return view! {
            <EmptyState
                sticker=Sticker::Registrations title=t("Aucune inscription")
            >
                <a class="btn-primary" href=url("/")>
                    {t("Voir les distributions")}
                </a>
            </EmptyState>
        }
        .into_any();
    }
    view! {
        <ul class="border-y border-line">
            {rows
                .into_iter()
                .map(|(association, distribution, slot)| {
                    view! { <DistributionRow association distribution next=slot /> }
                })
                .collect_view()}
        </ul>
    }
    .into_any()
}
