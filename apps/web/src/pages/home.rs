use crate::{
    components::{DistributionRow, url},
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
        <Title text="Distrup, l'aide alimentaire étudiante" />
        <section class="wrap pt-6 pb-8 md:pt-20 md:pb-12">
            <h1 class="max-w-4xl text-4xl leading-none md:text-7xl lg:text-8xl">
                "Un repas, un colis, tout près de votre campus"
            </h1>
            <p class="mt-8 max-w-xl text-xl text-muted max-md:hidden">
                "Distrup rassemble les distributions alimentaires, repas et épiceries gratuites pour étudiants. Gratuit, sans compte."
            </p>
        </section>
        <section class="md:wrap">
            <CityDistributions city />
        </section>

        <p class="wrap pt-6 text-muted">
            "Besoin d'aide aujourd'hui ? Contactez le service social de votre Crous."
        </p>

        // Sur téléphone, ces étapes sont dans la page Aide.
        <section class="wrap pt-20 max-md:hidden">
            <h2 class="text-5xl">"Comment ça marche"</h2>
            <ol class="mt-8 grid grid-cols-3 gap-8">
                {[
                    ("Choisissez votre ville", "Elle est retenue sur votre appareil. Rien à installer, rien à créer."),
                    ("Lisez les conditions", "Horaires, inscription, carte étudiante : tout est indiqué avant de vous déplacer."),
                    ("Allez-y", "Gardez l'adresse dans vos favoris pour la retrouver la semaine suivante."),
                ]
                    .into_iter()
                    .map(|(title, text)| {
                        view! {
                            <li>
                                <h3 class="text-2xl">{title}</h3>
                                <p class="mt-2 text-muted">{text}</p>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>
    }
}

/// Retient la ville choisie, ici et dans les réglages.
fn choose(city: RwSignal<Option<(String, String)>>, chosen: &City) {
    local::remember_city(&chosen.slug, &chosen.name);
    city.set(Some((chosen.slug.clone(), chosen.name.clone())));
}

pub fn count_label(count: i64) -> String {
    match count {
        0 => "Aucune association".into(),
        1 => "1 association".into(),
        n => format!("{n} associations"),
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
            class="bg-mirabelle px-4 py-6 sm:px-6 md:rounded-3xl md:p-10"
        >
            <h2 id="distributions" class="text-3xl md:text-5xl">
                {move || match city.get() {
                    Some((_, name)) => format!("Prochaines distributions à {name}"),
                    None => "Où êtes-vous ?".to_owned(),
                }}
            </h2>
            // Sur téléphone, l'onglet Réglages suffit.
            <Show when=move || slug.get().is_some()>
                <a class="link mt-3 inline-block max-md:hidden" href=url("/reglages")>
                    "Changer de ville"
                </a>
            </Show>
            {move || {
                if slug.get().is_none() {
                    return view! { <CityChoice city /> }.into_any();
                }
                match found.get() {
                    None => view! { <p class="py-6">"Chargement…"</p> }.into_any(),
                    Some(Err(_)) => {
                        view! { <p class="py-6">"Distributions indisponibles pour le moment."</p> }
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
        <p class="mt-2 text-lg">"Choisissez votre ville pour voir les distributions encore ouvertes."</p>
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
                                class="btn bg-white hover:bg-mist"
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
    let now = time::local_now();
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
    if rows.is_empty() {
        return view! {
            <p class="py-6 text-lg">"Aucune distribution annoncée dans cette ville pour le moment."</p>
        }
        .into_any();
    }
    view! {
        <ul class="mt-3">
            {rows
                .into_iter()
                .map(|(association, distribution, slot)| {
                    let open_now = slot.as_ref().is_some_and(|slot| slot.is_open(now));
                    view! {
                        <DistributionRow
                            association=association.clone()
                            distribution=distribution.clone()
                            date=slot.map(|slot| slot.date)
                            open_now
                        />
                    }
                })
                .collect_view()}
        </ul>
        <p class="mt-2 text-sm">
            "D'après les horaires habituels, hors jours fériés : appelez avant de vous déplacer. Votre inscription est notée sur cet appareil : si l'association demande une réservation, contactez-la aussi."
        </p>
    }
    .into_any()
}
