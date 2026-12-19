use super::PageHeader;
use crate::{
    components::{DemoBadge, EmptyState, Icon, MapView, PageTitle, loaded, url},
    services::{directory::collection_points, map::Marker},
};
use distrup_shared::CollectionPointEntry;
use leptos::prelude::*;

#[component]
pub fn Collections() -> impl IntoView {
    let points = LocalResource::new(collection_points);
    view! {
        <PageTitle text="Points de collecte" />
        <PageHeader
            title="Points de collecte"
            text="Vous voulez donner ? Voici où déposer denrées et produits d'hygiène, et à quels horaires."
        />
        <div class="wrap">
            {loaded(
                points,
                |points| {
                    if points.is_empty() {
                        view! {
                            <EmptyState
                                title="Aucun point de collecte"
                                text="Les associations de l'annuaire n'en ont pas encore indiqué."
                            >
                                <a class="btn-primary" href=url("/associations")>
                                    "Voir l'annuaire"
                                </a>
                            </EmptyState>
                        }
                            .into_any()
                    } else {
                        view! { <Points points /> }.into_any()
                    }
                },
            )}
        </div>
    }
}

#[component]
fn Points(points: Vec<CollectionPointEntry>) -> impl IntoView {
    let mut cities: Vec<(String, String)> = points
        .iter()
        .map(|p| (p.city.slug.clone(), p.city.name.clone()))
        .collect();
    cities.sort();
    cities.dedup();
    let city = RwSignal::new(String::new());
    let points = StoredValue::new(points);
    let visible = Memo::new(move |_| {
        let city = city.get();
        points.with_value(|points| {
            points
                .iter()
                .filter(|p| city.is_empty() || p.city.slug == city)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let markers = Signal::derive_local(move || {
        visible.with(|points| {
            points
                .iter()
                .filter_map(|p| {
                    Some(Marker {
                        latitude: p.point.latitude?,
                        longitude: p.point.longitude?,
                        title: p.point.name.clone(),
                        text: p.point.address.clone(),
                        href: url(&format!("/associations/{}", p.association_slug)),
                    })
                })
                .collect()
        })
    });

    view! {
        <div class="mb-5 max-w-xs">
            <label for="ville-collecte" class="mb-1.5 block font-semibold">
                "Ville"
            </label>
            <select
                id="ville-collecte"
                class="input"
                on:change:target=move |ev| city.set(ev.target().value())
            >
                <option value="">"Toutes les villes"</option>
                {cities
                    .into_iter()
                    .map(|(slug, name)| view! { <option value=slug>{name}</option> })
                    .collect_view()}
            </select>
        </div>
        <div class="grid gap-6 lg:grid-cols-2">
            <div class="lg:order-2 lg:sticky lg:top-6 lg:self-start">
                <MapView markers />
            </div>
            <ul class="space-y-3" aria-label="Liste des points de collecte">
                <For each=move || visible.get() key=|p| p.point.id let:entry>
                    <PointCard entry />
                </For>
            </ul>
        </div>
    }
}

#[component]
fn PointCard(entry: CollectionPointEntry) -> impl IntoView {
    let p = entry.point;
    view! {
        <li class="card p-5">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class="text-xl">{p.name}</h2>
                {entry.is_demo.then(|| view! { <DemoBadge /> })}
            </div>
            <p class="mt-2 flex items-start gap-2">
                <Icon name="pin" class="mt-1 size-4 text-leaf" />
                {p.address}
            </p>
            {p
                .schedule
                .map(|text| {
                    view! {
                        <p class="mt-1 flex items-start gap-2">
                            <Icon name="clock" class="mt-1 size-4 text-leaf" />
                            {text}
                        </p>
                    }
                })}
            {p.description.map(|text| view! { <p class="mt-2 text-muted">{text}</p> })}
            <p class="mt-3">
                "Géré par "
                <a class="link" href=url(&format!("/associations/{}", entry.association_slug))>
                    {entry.association_name}
                </a>
            </p>
        </li>
    }
}
