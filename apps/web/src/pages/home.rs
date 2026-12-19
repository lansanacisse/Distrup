use crate::{
    components::{CardGrid, Icon, loaded, url},
    services::{
        directory::{all_associations, associations, cities},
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
    let featured = LocalResource::new(|| {
        associations(AssociationQuery {
            per_page: Some(3),
            ..Default::default()
        })
    });
    view! {
        <Title text="Distrup, l'aide alimentaire étudiante" />
        <section class="wrap grid items-center gap-10 pt-12 pb-16 sm:pt-16 lg:grid-cols-[1.25fr_1fr] lg:gap-16">
            <div>
                <h1 class="text-5xl leading-[1.05] font-extrabold sm:text-6xl">
                    "Un repas, un colis, tout près de votre campus"
                </h1>
                <p class="mt-5 max-w-xl text-xl text-muted">
                    "Distrup rassemble les distributions alimentaires, repas et épiceries solidaires pour étudiants. Gratuit, sans compte."
                </p>
                <SearchBox />
            </div>
            <Today />
        </section>

        <section class="bg-sand py-16">
            <div class="wrap">
                <div class="mb-6 flex flex-wrap items-end justify-between gap-3">
                    <h2 class="text-3xl">"Dans l'annuaire"</h2>
                    <a class="link" href=url("/associations")>
                        "Voir toutes les associations"
                    </a>
                </div>
                {loaded(featured, |page| view! { <CardGrid associations=page.items /> })}
            </div>
        </section>

        <section class="wrap py-16">
            <h2 class="text-3xl">"Comment ça marche"</h2>
            <ol class="mt-8 grid gap-8 md:grid-cols-3">
                {[
                    ("Cherchez votre ville", "Par son nom ou votre code postal. Rien à installer, rien à créer."),
                    ("Lisez les conditions", "Horaires, inscription, carte étudiante : tout est indiqué avant de vous déplacer."),
                    ("Allez-y", "Gardez l'adresse dans vos favoris pour la retrouver la semaine suivante."),
                ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (title, text))| {
                        view! {
                            <li class="border-t-2 border-leaf pt-4">
                                <span class="font-display text-lg font-bold text-leaf" aria-hidden="true">
                                    {index + 1}
                                </span>
                                <h3 class="mt-1 text-xl">{title}</h3>
                                <p class="mt-2 text-muted">{text}</p>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>

        <section class="wrap grid gap-4 md:grid-cols-2">
            <div class="rounded-card bg-leaf p-8 text-white">
                <h2 class="text-2xl">"Il manque une association ?"</h2>
                <p class="mt-2 mb-6 max-w-md text-white/85">
                    "Envoyez-nous son nom et un lien pour la vérifier. Nous contrôlons chaque fiche avant de la publier."
                </p>
                <a class="btn bg-white text-leaf-dark hover:bg-leaf-soft" href=url("/proposer")>
                    "Proposer une association"
                </a>
            </div>
            <div class="card p-8">
                <h2 class="text-2xl">"Vous avez de quoi donner ?"</h2>
                <p class="mt-2 mb-6 max-w-md text-muted">
                    "Conserves, pâtes, produits d'hygiène : trouvez où les déposer et à quels horaires."
                </p>
                <a class="btn-quiet" href=url("/collectes")>
                    "Voir les points de collecte"
                </a>
            </div>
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
        <form role="search" class="relative mt-8 max-w-xl" on:submit=submit>
            <label for="recherche" class="mb-2 block font-semibold">
                "Votre ville ou votre code postal"
            </label>
            <div class="flex items-center gap-2 rounded-xl border-2 border-leaf bg-white p-1.5 focus-within:outline-3 focus-within:outline-leaf/25">
                <Icon name="search" class="ml-2 size-5 text-leaf" />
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
                                                class="flex items-center justify-between gap-4 px-4 py-3 hover:bg-leaf-soft"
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
        <p class="mt-4 text-muted">
            {match local::last_city() {
                Some((slug, name)) => {
                    view! {
                        "Dernière ville consultée : "
                        <a class="link" href=url(&format!("/villes/{slug}"))>
                            {name}
                        </a>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        "Ou parcourez "
                        <a class="link" href=url("/associations")>
                            "tout l'annuaire"
                        </a>
                    }
                        .into_any()
                }
            }}
        </p>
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
        <section aria-labelledby="jour" class="rounded-2xl bg-leaf-dark p-5 text-white sm:p-7">
            <h2 id="jour" class="text-2xl">
                {move || format!("Ouvert le {}", weekday_label(weekday.get()).to_lowercase())}
            </h2>
            <div class="mt-4 grid grid-cols-7 gap-1" role="group" aria-label="Jour de la semaine">
                {(1..=7)
                    .map(|day| {
                        let name = weekday_label(day);
                        view! {
                            <button
                                type="button"
                                aria-label=name
                                aria-pressed=move || (weekday.get() == day).to_string()
                                class="min-h-11 rounded-lg text-sm font-semibold text-white/75 hover:bg-white/10 focus-visible:outline-white aria-pressed:bg-sprout aria-pressed:text-leaf-dark"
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
                                <p class="py-6 text-white/75">"Aucune distribution habituelle ce jour-là."</p>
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
                        view! { <p class="py-6 text-white/75">"Horaires indisponibles pour le moment."</p> }
                            .into_any()
                    }
                    None => view! { <p class="py-6 text-white/75">"Chargement…"</p> }.into_any(),
                }}
            </div>
            <p class="mt-3 text-sm text-white/70">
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
            class="group flex items-center gap-4 border-b border-white/15 py-3 last:border-0 focus-visible:outline-white"
        >
            <span class="w-28 shrink-0 font-semibold whitespace-nowrap text-sprout tabular-nums">
                {hour.range_label()}
            </span>
            <span class="min-w-0">
                <span class="block truncate font-semibold group-hover:underline">
                    {association.name}
                </span>
                <span class="text-sm text-white/75">{association.city.name}</span>
            </span>
        </a>
    }
}
