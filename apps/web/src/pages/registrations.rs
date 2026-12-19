use super::PageHeader;
use crate::{
    components::{DistributionRow, EmptyState, PageTitle, loaded, url},
    services::{directory::all_associations, registrations::Registrations},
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
        <PageTitle text="Mes inscriptions" />
        <PageHeader
            title="Mes inscriptions"
            text="Notées sur cet appareil. L'association n'est pas prévenue : si elle demande une réservation, contactez-la aussi."
        />
        <div class="wrap">
            {loaded(found, move |associations| view! { <List associations /> })}
        </div>
    }
}

#[component]
fn List(associations: Vec<Association>) -> impl IntoView {
    let mut list = Registrations::expect().list();
    // Les distributions sans date certaine viennent en dernier.
    list.sort_by_key(|r| (r.date.is_none(), r.date));
    let rows: Vec<_> = list
        .into_iter()
        .filter_map(|r| {
            let association = associations.iter().find(|a| a.id == r.association)?;
            let distribution = association
                .distributions
                .iter()
                .find(|d| d.title == r.distribution)?;
            Some((association.clone(), distribution.clone(), r.date))
        })
        .collect();
    if rows.is_empty() {
        return view! {
            <EmptyState
                title="Aucune inscription"
                text="Choisissez une distribution de votre ville et touchez « M'inscrire » pour la retrouver ici."
            >
                <a class="btn-primary" href=url("/")>
                    "Voir les distributions"
                </a>
            </EmptyState>
        }
        .into_any();
    }
    view! {
        <ul class="border-y border-line">
            {rows
                .into_iter()
                .map(|(association, distribution, date)| {
                    view! { <DistributionRow association distribution date /> }
                })
                .collect_view()}
        </ul>
    }
    .into_any()
}
