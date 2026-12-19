use crate::{
    components::{Icon, url},
    services::{
        directory::{all_associations, cities},
        local, time,
    },
};
use distrup_domain::Frequency;
use distrup_shared::{Association, AssociationQuery, OpeningHour, search_cities, weekday_label};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_navigate;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <Title text="Distrup, l'aide alimentaire étudiante" />
        <section class="wrap pt-6 pb-8 md:pt-20 md:pb-12">
            <h1 class="max-w-4xl text-4xl leading-none md:text-7xl lg:text-8xl">
                "Un repas, un colis, tout près de votre campus"
            </h1>
            <div class="mt-5 grid gap-x-12 md:mt-8 lg:grid-cols-[1fr_1.2fr]">
                <p class="max-w-md text-xl text-muted max-md:hidden">
                    "Distrup rassemble les distributions alimentaires, repas et épiceries solidaires pour étudiants. Gratuit, sans compte."
                </p>
                <div>
                    <SearchBox />
                </div>
            </div>
        </section>
        <section class="md:wrap">
            <Today />
        </section>

        <p class="wrap pt-6 text-muted md:hidden">
            "Besoin d'aide aujourd'hui ? Contactez le service social de votre Crous."
        </p>

        // Sur téléphone, ces étapes sont dans la page Aide.
        <section class="wrap pt-20 max-md:hidden">
            <h2 class="text-5xl">"Comment ça marche"</h2>
            <ol class="mt-8 grid grid-cols-3 gap-8">
                {[
                    ("Cherchez votre ville", "Par son nom ou votre code postal. Rien à installer, rien à créer."),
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

#[component]
fn SearchBox() -> impl IntoView {
    let all = LocalResource::new(cities);
    let text = RwSignal::new(String::new());
    let matches = Memo::new(move |_| {
        let query = text.get();
        if query.trim().is_empty() {
            return vec![];
        }
        match all.get() {
            Some(Ok(cities)) => search_cities(&cities, &query)
                .into_iter()
                .take(5)
                .cloned()
                .collect(),
            _ => vec![],
        }
    });
    let navigate = use_navigate();
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let query = text.get_untracked();
        let target = match matches.get_untracked().first() {
            Some(city) => format!("/villes/{}", city.slug),
            None if query.trim().is_empty() => "/villes".to_owned(),
            // Ni ville ni code postal connu : on cherche un nom d'association.
            None => {
                let query = AssociationQuery {
                    q: Some(query.trim().to_owned()),
                    ..Default::default()
                };
                let query = crate::services::directory::query_string(&query);
                format!("/associations?{query}")
            }
        };
        navigate(&target, Default::default());
    };

    view! {
        <form role="search" class="relative md:max-lg:mt-8" on:submit=submit>
            <label for="recherche" class="mb-2 block font-semibold">
                "Votre ville ou votre code postal"
            </label>
            <div class="flex items-center gap-2 rounded-full border-2 border-plum bg-white p-1.5 pl-3 focus-within:outline-3 focus-within:outline-plum/25">
                <Icon name="search" class="ml-2 size-5 text-plum" />
                <input
                    id="recherche"
                    type="search"
                    autocomplete="off"
                    placeholder="Nancy, 75013…"
                    class="min-h-12 w-full min-w-0 bg-transparent px-1 text-lg outline-none placeholder:text-muted"
                    aria-describedby="recherche-resultats"
                    bind:value=text
                />
                <button type="submit" class="btn-primary min-h-12">
                    "Chercher"
                </button>
            </div>
            <div id="recherche-resultats" aria-live="polite">
                <Show when=move || !matches.get().is_empty()>
                    <ul class="absolute inset-x-0 z-20 mt-2 overflow-hidden rounded-xl border border-line bg-white shadow-lg">
                        {move || {
                            matches
                                .get()
                                .into_iter()
                                .map(|city| {
                                    view! {
                                        <li>
                                            <a
                                                href=url(&format!("/villes/{}", city.slug))
                                                class="flex items-center justify-between gap-4 px-4 py-3 hover:bg-mist"
                                            >
                                                <span class="font-semibold">{city.name}</span>
                                                <span class="text-muted">
                                                    {count_label(city.association_count)}
                                                </span>
                                            </a>
                                        </li>
                                    }
                                })
                                .collect_view()
                        }}
                    </ul>
                </Show>
            </div>
        </form>
        {local::last_city()
            .map(|(slug, name)| {
                view! {
                    <p class="mt-4 text-muted">
                        "Dernière ville consultée : "
                        <a class="link" href=url(&format!("/villes/{slug}"))>
                            {name}
                        </a>
                    </p>
                }
            })}
    }
}

pub fn count_label(count: i64) -> String {
    match count {
        0 => "Aucune association".into(),
        1 => "1 association".into(),
        n => format!("{n} associations"),
    }
}

/// Associations ouvertes ce jour de la semaine, par heure d'ouverture. Celles
/// qui n'ouvrent pas chaque semaine sont écartées, faute de date certaine.
fn open_on(associations: &[Association], weekday: i16) -> Vec<(Association, OpeningHour)> {
    let mut open: Vec<_> = associations
        .iter()
        .filter(|a| {
            a.distributions
                .iter()
                .any(|d| matches!(d.frequency, Some(Frequency::Daily | Frequency::Weekly)))
        })
        .flat_map(|a| {
            a.opening_hours
                .iter()
                .filter(|hour| hour.weekday == weekday)
                .map(|hour| (a.clone(), hour.clone()))
        })
        .collect();
    open.sort_by_key(|(_, hour)| hour.opening_time);
    open
}

#[component]
fn Today() -> impl IntoView {
    let all = LocalResource::new(|| all_associations(AssociationQuery::default()));
    let weekday = RwSignal::new(time::today());
    view! {
        <section aria-labelledby="jour" class="bg-mirabelle px-4 py-6 sm:px-6 md:rounded-3xl md:p-10">
            <h2 id="jour" class="text-3xl md:text-5xl">
                {move || format!("Ouvert le {}", weekday_label(weekday.get()).to_lowercase())}
            </h2>
            <div class="mt-6 grid grid-cols-7 gap-1 sm:max-w-xl" role="group" aria-label="Jour de la semaine">
                {(1..=7)
                    .map(|day| {
                        let name = weekday_label(day);
                        view! {
                            <button
                                type="button"
                                aria-label=name
                                aria-pressed=move || (weekday.get() == day).to_string()
                                class="min-h-11 rounded-full font-medium hover:bg-white/50 aria-pressed:bg-plum aria-pressed:text-white"
                                on:click=move |_| weekday.set(day)
                            >
                                {name.chars().take(3).collect::<String>()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="mt-3 min-h-40" aria-live="polite">
                {move || match all.get() {
                    Some(Ok(associations)) => {
                        let open = open_on(&associations, weekday.get());
                        if open.is_empty() {
                            view! {
                                <p class="py-6">"Aucune distribution habituelle ce jour-là."</p>
                            }
                                .into_any()
                        } else {
                            open.into_iter()
                                .take(4)
                                .map(|(association, hour)| view! { <TodayRow association hour /> })
                                .collect_view()
                                .into_any()
                        }
                    }
                    Some(Err(_)) => {
                        view! { <p class="py-6">"Horaires indisponibles pour le moment."</p> }
                            .into_any()
                    }
                    None => view! { <p class="py-6">"Chargement…"</p> }.into_any(),
                }}
            </div>
            <p class="mt-3 text-sm">
                "D'après les horaires habituels. Vérifiez la fiche avant de partir."
            </p>
        </section>
    }
}

#[component]
fn TodayRow(association: Association, hour: OpeningHour) -> impl IntoView {
    view! {
        <a
            href=url(&format!("/associations/{}", association.slug))
            class="group flex items-baseline gap-4 border-b border-plum/20 py-4 last:border-0 sm:gap-10"
        >
            <span class="w-28 shrink-0 text-lg font-medium whitespace-nowrap tabular-nums sm:w-40 sm:text-2xl">
                {hour.range_label()}
            </span>
            <span class="min-w-0">
                <span class="block text-lg font-medium underline-offset-4 group-hover:underline sm:text-2xl">
                    {association.name}
                </span>
                <span>{association.city.name}</span>
            </span>
        </a>
    }
}
