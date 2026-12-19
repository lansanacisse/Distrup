use super::{Heading, Status, run};
use crate::{
    components::{Errors, FormError, loaded, url},
    services::{admin, time},
};
use distrup_domain::{SuggestionStatus, validation::is_web_url};
use distrup_shared::{City, Suggestion};
use leptos::prelude::*;

#[component]
pub fn Suggestions() -> impl IntoView {
    let data =
        LocalResource::new(|| async { Ok((admin::suggestions().await?, admin::cities().await?)) });
    let reload = Callback::new(move |()| data.refetch());
    view! {
        <Heading title="Suggestions" />
        <p class="mb-6 max-w-2xl text-muted">
            "Valider crée une fiche en attente, à vérifier et à compléter avant de la publier."
        </p>
        {loaded(
            data,
            move |(suggestions, cities)| {
                if suggestions.is_empty() {
                    return view! { <p class="text-muted">"Aucune suggestion."</p> }.into_any();
                }
                suggestions
                    .into_iter()
                    .map(|suggestion| {
                        view! { <Card suggestion cities=cities.clone() reload /> }
                    })
                    .collect_view()
                    .into_any()
            },
        )}
    }
}

#[component]
fn Card(suggestion: Suggestion, cities: Vec<City>, reload: Callback<()>) -> impl IntoView {
    let s = suggestion;
    let id = s.id;
    let pending = s.status == SuggestionStatus::Pending;
    let tone = match s.status {
        SuggestionStatus::Pending => "wait",
        SuggestionStatus::Approved => "good",
        SuggestionStatus::Rejected => "off",
    };
    let errors: Errors = RwSignal::default();
    let refresh = expect_context();
    let city = RwSignal::new(s.city_id);
    let comment = RwSignal::new(String::new());
    let link = |label: &'static str, href: Option<String>| {
        href.filter(|href| is_web_url(href)).map(|href| {
            let shown = href.clone();
            view! {
                <dt class="font-semibold">{label}</dt>
                <dd class="min-w-0">
                    <a
                        class="link break-all"
                        href=href
                        target="_blank"
                        rel="noopener noreferrer nofollow"
                    >
                        {shown}
                    </a>
                </dd>
            }
        })
    };
    let text = |label: &'static str, value: Option<String>| {
        value.map(|value| {
            view! {
                <dt class="font-semibold">{label}</dt>
                <dd class="whitespace-pre-line">{value}</dd>
            }
        })
    };

    view! {
        <article class="card mb-4 p-5">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class="text-xl">{s.name} ", " {s.city_name}</h2>
                <Status label=s.status.label() tone />
            </div>
            <p class="text-sm text-muted">"Reçue le " {time::date_label(s.created_at)}</p>
            <dl class="mt-4 grid gap-x-5 gap-y-1 sm:grid-cols-[auto_1fr]">
                {link("Source", s.source_url)} {text("Adresse", s.address)}
                {text("Horaires", s.schedule)} {text("Description", s.description)}
                {link("Site", s.website)} {text("Contact", s.contact_email)}
            </dl>
            <div class="mt-4">
                <FormError errors />
            </div>
            {pending
                .then(|| {
                    view! {
                        <div class="mt-4 grid items-start gap-3 border-t border-line pt-4 sm:grid-cols-2">
                            <label class="font-semibold">
                                "Ville de la fiche"
                                <select
                                    class="input mt-1.5 font-normal"
                                    on:change:target=move |ev| {
                                        city.set(ev.target().value().parse().ok())
                                    }
                                >
                                    <option value="">"Choisir…"</option>
                                    {cities
                                        .into_iter()
                                        .map(|c| {
                                            view! {
                                                <option
                                                    value=c.id.to_string()
                                                    selected=Some(c.id) == s.city_id
                                                >
                                                    {c.name}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                                <span class="text-sm font-medium text-plum">
                                    {move || errors.with(|errors| errors.get("city_id").cloned())}
                                </span>
                            </label>
                            <button
                                type="button"
                                class="btn-primary sm:mt-7.5"
                                on:click=move |_| {
                                    run(
                                        errors,
                                        refresh,
                                        admin::approve(id, city.get_untracked()),
                                        move |_| reload.run(()),
                                    )
                                }
                            >
                                "Valider et créer la fiche"
                            </button>
                            <label class="font-semibold">
                                "Motif du refus "
                                <span class="font-normal text-muted">"(facultatif)"</span>
                                <input
                                    class="input mt-1.5 font-normal"
                                    maxlength="500"
                                    bind:value=comment
                                />
                            </label>
                            <button
                                type="button"
                                class="btn-danger sm:mt-7.5"
                                on:click=move |_| {
                                    run(
                                        errors,
                                        refresh,
                                        admin::reject(id, crate::components::text_opt(comment)),
                                        move |()| reload.run(()),
                                    )
                                }
                            >
                                "Refuser"
                            </button>
                        </div>
                    }
                })}
            {s
                .association_id
                .map(|id| {
                    view! {
                        <a class="btn-quiet mt-4" href=url(&format!("/admin/associations/{id}"))>
                            "Compléter la fiche"
                        </a>
                    }
                })}
        </article>
    }
}
