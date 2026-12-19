use crate::{
    components::{DemoBadge, FavoriteButton, Icon, MapView, PageTitle, loaded, url},
    services::{directory::association, map::Marker, time},
};
use distrup_shared::{Association, Distribution, OpeningHour, weekday_label};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
pub fn AssociationDetail() -> impl IntoView {
    let params = use_params_map();
    let slug = Memo::new(move |_| params.with(|p| p.get("slug").unwrap_or_default()));
    let found = LocalResource::new(move || association(slug.get()));
    view! {
        <div class="wrap pt-4 md:pt-8">
            <a class="link" href=url("/associations")>
                "Retour à l'annuaire"
            </a>
            {loaded(found, |association| view! { <Sheet association /> })}
        </div>
    }
}

#[component]
fn Sheet(association: Association) -> impl IntoView {
    let a = association;
    let address = a.full_address();
    let directions = format!(
        "https://www.openstreetmap.org/search?query={}",
        String::from(js_sys::encode_uri_component(&address))
    );
    let marker = a
        .latitude
        .zip(a.longitude)
        .map(|(latitude, longitude)| Marker {
            latitude,
            longitude,
            title: a.name.clone(),
            text: address.clone(),
            href: directions.clone(),
        });
    let encoded = marker.map(|marker| StoredValue::new_local(marker));
    let report = url(&format!("/signaler?association={}", a.slug));
    let verified = a.verified_at.map(time::date_label);

    view! {
        <PageTitle text=a.name.clone() />
        <header class="mt-6 flex flex-wrap items-start justify-between gap-6">
            <div class="flex items-start gap-5">
                {a
                    .logo_url
                    .clone()
                    .map(|src| {
                        view! {
                            <img
                                src=src
                                alt=""
                                loading="lazy"
                                referrerpolicy="no-referrer"
                                class="size-20 rounded-card border border-line bg-white object-contain"
                            />
                        }
                    })}
                <div>
                    <h1 class="text-4xl leading-none md:text-7xl">{a.name.clone()}</h1>
                    <div class="mt-3 flex flex-wrap items-center gap-2">
                        {a
                            .kinds()
                            .into_iter()
                            .map(|kind| view! { <span class="tag">{kind.label()}</span> })
                            .collect_view()} {a.is_demo.then(|| view! { <DemoBadge /> })}
                        <span class="text-muted">
                            {a
                                .categories
                                .iter()
                                .map(|c| c.name.clone())
                                .collect::<Vec<_>>()
                                .join(", ")}
                        </span>
                    </div>
                </div>
            </div>
            <FavoriteButton id=a.id name=a.name.clone() labelled=true />
        </header>

        <div class="mt-8 grid gap-10 lg:grid-cols-[1.6fr_1fr]">
            <div class="space-y-10">
                {a.description.clone().map(|text| view! { <p class="prose-text whitespace-pre-line">{text}</p> })}
                <section aria-labelledby="distributions">
                    <h2 id="distributions" class="text-2xl">
                        "Ce que vous y trouverez"
                    </h2>
                    {if a.distributions.is_empty() {
                        view! {
                            <p class="mt-3 text-muted">
                                "Les distributions ne sont pas encore détaillées. Contactez l'association avant de vous déplacer."
                            </p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <div class="mt-4 space-y-4">
                                {a
                                    .distributions
                                    .iter()
                                    .cloned()
                                    .map(|distribution| view! { <DistributionCard distribution /> })
                                    .collect_view()}
                            </div>
                        }
                            .into_any()
                    }}
                </section>
                {(!a.collection_points.is_empty())
                    .then(|| {
                        view! {
                            <section aria-labelledby="dons">
                                <h2 id="dons" class="text-2xl">
                                    "Où donner"
                                </h2>
                                <ul class="mt-4 space-y-3">
                                    {a
                                        .collection_points
                                        .iter()
                                        .cloned()
                                        .map(|point| {
                                            view! {
                                                <li class="card p-5">
                                                    <h3 class="text-lg">{point.name}</h3>
                                                    <p class="text-muted">{point.address}</p>
                                                    <p>{point.schedule}</p>
                                                    <p class="mt-1 text-muted">{point.description}</p>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            </section>
                        }
                    })}
            </div>

            <aside class="space-y-5">
                <div class="card space-y-5 p-5">
                    <div>
                        <h2 class="flex items-center gap-2 text-lg">
                            <Icon name="pin" class="size-5 text-plum" />
                            "Adresse"
                        </h2>
                        <p class="mt-1">{address}</p>
                        <a class="link" href=directions target="_blank" rel="noopener noreferrer">
                            "Ouvrir dans OpenStreetMap"
                        </a>
                    </div>
                    <Hours hours=a.opening_hours.clone() />
                    <Contact association=a.clone() />
                </div>
                {encoded
                    .map(|marker| {
                        view! {
                            <MapView
                                size="h-64"
                                markers=Signal::derive_local(move || {
                                    marker.with_value(|marker| vec![marker.clone()])
                                })
                            />
                        }
                    })}
                <div class="text-muted">
                    {verified.map(|date| view! { <p>"Informations vérifiées le " {date} "."</p> })}
                    <a class="link mt-1 inline-flex min-h-11 items-center gap-2" href=report>
                        <Icon name="flag" class="size-4" />
                        "Signaler une erreur"
                    </a>
                </div>
            </aside>
        </div>
    }
}

#[component]
fn DistributionCard(distribution: Distribution) -> impl IntoView {
    let d = distribution;
    view! {
        <article class="card p-5">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="text-xl">{d.title}</h3>
                <span class="tag">{d.kind.label()}</span>
            </div>
            {d.description.map(|text| view! { <p class="mt-2 text-muted">{text}</p> })}
            <dl class="mt-4 grid gap-x-6 gap-y-3 sm:grid-cols-[auto_1fr]">
                {[
                    ("Quand", d.schedule.or_else(|| d.frequency.map(|f| f.label().to_owned()))),
                    ("Conditions d'accès", d.access_conditions),
                    (
                        "En général",
                        Some(d.products.join(", ")).filter(|products| !products.is_empty()),
                    ),
                ]
                    .into_iter()
                    .filter_map(|(label, value)| Some((label, value?)))
                    .map(|(label, value)| {
                        view! {
                            <dt class="font-semibold">{label}</dt>
                            <dd class="max-sm:-mt-3">{value}</dd>
                        }
                    })
                    .collect_view()}
            </dl>
        </article>
    }
}

#[component]
fn Hours(hours: Vec<OpeningHour>) -> impl IntoView {
    let today = time::today();
    view! {
        <div>
            <h2 class="flex items-center gap-2 text-lg">
                <Icon name="clock" class="size-5 text-plum" />
                "Horaires"
            </h2>
            {if hours.is_empty() {
                view! { <p class="mt-1 text-muted">"À confirmer auprès de l'association."</p> }
                    .into_any()
            } else {
                view! {
                    <ul class="mt-1">
                        {hours
                            .into_iter()
                            .map(|hour| {
                                let is_today = hour.weekday == today;
                                view! {
                                    <li
                                        class="flex justify-between gap-4 rounded-md py-1"
                                        class=("font-bold", is_today)
                                        class=("text-plum", is_today)
                                    >
                                        <span>
                                            {weekday_label(hour.weekday)}
                                            {is_today.then_some(" (aujourd'hui)")}
                                        </span>
                                        <span class="tabular-nums">{hour.range_label()}</span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            }}
        </div>
    }
}

#[component]
fn Contact(association: Association) -> impl IntoView {
    let a = association;
    let rows = [
        a.phone.map(|phone| {
            let dial: String = phone
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '+')
                .collect();
            ("phone", format!("tel:{dial}"), phone)
        }),
        a.email
            .map(|email| ("mail", format!("mailto:{email}"), email)),
        a.website
            .filter(|url| distrup_domain::validation::is_web_url(url))
            .map(|site| ("globe", site, "Site de l'association".to_owned())),
    ];
    if rows.iter().all(Option::is_none) {
        return ().into_any();
    }
    view! {
        <div>
            <h2 class="text-lg">"Contact"</h2>
            <ul class="mt-1">
                {rows
                    .into_iter()
                    .flatten()
                    .map(|(icon, href, text)| {
                        view! {
                            <li>
                                <a
                                    class="link inline-flex min-h-10 items-center gap-2 break-all"
                                    href=href
                                    rel="noopener noreferrer nofollow"
                                >
                                    <Icon name=icon class="size-4" />
                                    {text}
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
    .into_any()
}
