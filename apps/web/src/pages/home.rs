use crate::i18n::{fill, t};
use crate::{
    components::{DistributionSummary, when_label},
    services::{
        directory::{all_associations, cities},
        local, time,
    },
};
use distrup_shared::{Association, AssociationQuery, City};
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn Home() -> impl IntoView {
    // Ville de la personne, gardée sur son appareil.
    let city = RwSignal::new(local::last_city());
    view! {
        <Title text=t("Distrup, l'aide alimentaire étudiante") />
        <section class="wrap pt-6 pb-8 md:pt-20 md:pb-12">
            <h1 class="max-w-4xl text-4xl leading-none md:text-7xl lg:text-8xl">
                {t("Un repas, un colis, tout près de votre campus")}
            </h1>
        </section>
        <section class="md:wrap">
            <CityDistributions city />
        </section>

    }
}

/// Retient la ville choisie sur l'appareil.
fn choose(city: RwSignal<Option<(String, String)>>, chosen: &City) {
    local::remember_city(&chosen.slug, &chosen.name);
    city.set(Some((chosen.slug.clone(), chosen.name.clone())));
}

pub fn count_label(count: i64) -> String {
    match count {
        0 => t("Aucune association").into(),
        1 => t("1 association").into(),
        n => fill("{} associations", &[&n.to_string()]),
    }
}

#[component]
fn CityDistributions(city: RwSignal<Option<(String, String)>>) -> impl IntoView {
    let slug = Memo::new(move |_| city.with(|city| city.as_ref().map(|(slug, _)| slug.clone())));
    let found = LocalResource::new(move || {
        let slug = slug.get();
        async move {
            match slug {
                Some(slug) => {
                    all_associations(AssociationQuery {
                        city: Some(slug),
                        ..Default::default()
                    })
                    .await
                }
                None => Ok(vec![]),
            }
        }
    });
    view! {
        <section
            aria-labelledby="distributions"
            aria-live="polite"
            class="bg-panel px-4 py-6 sm:px-6 md:rounded-3xl md:p-10"
        >
            <h2 id="distributions" class="text-3xl md:text-5xl">
                {move || match city.get() {
                    Some((_, name)) => fill("Prochaines distributions à {}", &[&name]),
                    None => t("Où êtes-vous ?").to_owned(),
                }}
            </h2>
            {move || {
                if slug.get().is_none() {
                    return view! { <CityChoice city /> }.into_any();
                }
                match found.get() {
                    None => view! { <p class="py-6">{t("Chargement…")}</p> }.into_any(),
                    Some(Err(_)) => {
                        view! { <p class="py-6">{t("Distributions indisponibles.")}</p> }
                            .into_any()
                    }
                    Some(Ok(associations)) => view! { <Upcoming associations /> }.into_any(),
                }
            }}
        </section>
    }
}

#[component]
fn CityChoice(city: RwSignal<Option<(String, String)>>) -> impl IntoView {
    let all = LocalResource::new(cities);
    view! {
        <div class="mt-5 flex flex-wrap gap-2">
            {move || {
                all.get()
                    .and_then(Result::ok)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|c| c.association_count != 0)
                    .map(|c| {
                        let name = c.name.clone();
                        view! {
                            <button
                                type="button"
                                class="btn bg-paper hover:bg-mist"
                                on:click=move |_| choose(city, &c)
                            >
                                {name}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}

#[component]
fn Upcoming(associations: Vec<Association>) -> impl IntoView {
    if associations.iter().all(|a| a.distributions.is_empty()) {
        return view! {
            <p class="py-6 text-lg">{t("Aucune distribution annoncée.")}</p>
        }
        .into_any();
    }
    let clock = time::clock();
    // La liste n'est redessinée que si une date ou l'ordre change.
    let rows = Memo::new(move |_| {
        let now = clock.get();
        let mut rows: Vec<_> = associations
            .iter()
            .flat_map(|a| {
                a.distributions
                    .iter()
                    .map(move |d| (a, d, a.next_slot(d, now)))
            })
            .collect();
        // Les distributions sans date certaine viennent en dernier.
        rows.sort_by_key(|(_, _, slot)| {
            (
                slot.is_none(),
                slot.as_ref().map(|s| (s.date, s.hour.opening_time)),
            )
        });
        rows.into_iter()
            .map(|(a, d, slot)| {
                let when = when_label(a, d, slot.as_ref(), now);
                (a.clone(), d.clone(), when)
            })
            .collect::<Vec<_>>()
    });
    view! {
        <ul class="mt-3">
            {move || {
                rows.get()
                    .into_iter()
                    .map(|(association, distribution, when)| {
                        view! { <DistributionSummary association distribution when /> }
                    })
                    .collect_view()
            }}
        </ul>
        <p class="mt-2 text-sm">
            {t("Contactez l'association ou inscrivez-vous avant de vous déplacer.")}
        </p>
    }
    .into_any()
}
