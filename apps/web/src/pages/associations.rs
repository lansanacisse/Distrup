use super::PageHeader;
use crate::i18n::{data, t};
use crate::{
    components::{AssociationList, EmptyState, Icon, PageTitle, Pager, Sticker, loaded, url},
    services::directory::{associations, categories, cities, query_string},
};
use distrup_domain::{DistributionKind, Frequency};
use distrup_shared::{AssociationQuery, Page, search_cities};
use leptos::{leptos_dom::helpers::TimeoutHandle, prelude::*};
use leptos_router::{
    NavigateOptions,
    hooks::{use_location, use_navigate},
};
use std::time::Duration;

/// Les filtres vivent dans l'adresse : une recherche se partage et le bouton
/// Retour fonctionne.
#[component]
pub fn Associations() -> impl IntoView {
    let location = use_location();
    let query = Memo::new(move |_| {
        location.search.with(|search| {
            let search = search.trim_start_matches('?');
            serde_urlencoded::from_str::<AssociationQuery>(search).unwrap_or_default()
        })
    });
    let navigate = use_navigate();
    let go = Callback::new(move |(next, replace): (AssociationQuery, bool)| {
        let target = format!("/associations?{}", query_string(&next));
        navigate(
            target.trim_end_matches('?'),
            NavigateOptions {
                replace,
                scroll: !replace,
                ..Default::default()
            },
        );
    });
    let results = LocalResource::new(move || associations(query.get()));

    view! {
        <PageTitle text=t("Annuaire des associations") />
        <PageHeader title=t("Annuaire") />
        <div class="wrap">
            <Filters query go />
            {loaded(results, move |page| view! { <Results page query go /> })}
        </div>
    }
}

#[component]
fn Filters(query: Memo<AssociationQuery>, go: Callback<(AssociationQuery, bool)>) -> impl IntoView {
    let all_cities = LocalResource::new(cities);
    let all_categories = LocalResource::new(categories);
    let text = RwSignal::new(query.with_untracked(|q| q.q.clone().unwrap_or_default()));

    // Suit les changements venus d'ailleurs (bouton Retour, « Effacer »).
    Effect::new(move || {
        let current = query.with(|q| q.q.clone().unwrap_or_default());
        if text.get_untracked().trim() != current {
            text.set(current);
        }
    });

    let change = move |edit: &dyn Fn(&mut AssociationQuery)| {
        let mut next = query.get_untracked();
        edit(&mut next);
        next.page = None;
        go.run((next, true));
    };
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let cancel = move || {
        if let Some(Some(handle)) = timer.try_update_value(Option::take) {
            handle.clear();
        }
    };
    let search = move || {
        let value = text.get_untracked().trim().to_owned();
        // Un code postal complet choisit la ville.
        if value.len() == 5
            && let Some(Ok(list)) = all_cities.get_untracked()
            && value.bytes().all(|b| b.is_ascii_digit())
            && let Some(city) = search_cities(&list, &value).first()
        {
            text.set(String::new());
            change(&|q| {
                q.q = None;
                q.city = Some(city.slug.clone());
            });
            return;
        }
        change(&|q| q.q = Some(value.clone()).filter(|v| !v.is_empty()));
    };
    on_cleanup(cancel);

    let set_city = move |value: Option<String>| change(&|q| q.city = value.clone());
    let set_category = move |value: Option<String>| change(&|q| q.category = value.clone());
    let set_kind = move |value: Option<String>| {
        change(&|q| q.kind = value.as_ref().and_then(|v| v.parse().ok()));
    };
    let set_frequency = move |value: Option<String>| {
        change(&|q| q.frequency = value.as_ref().and_then(|v| v.parse().ok()));
    };

    let city_options = move || match all_cities.get() {
        // Une ville encore vide n'est proposée que si l'adresse la demande.
        Some(Ok(list)) => list
            .into_iter()
            .filter(|c| {
                c.association_count != 0 || query.with(|q| q.city.as_ref() == Some(&c.slug))
            })
            .map(|c| (c.slug, c.name))
            .collect(),
        _ => vec![],
    };
    let category_options = move || match all_categories.get() {
        Some(Ok(list)) => list.into_iter().map(|c| (c.slug, data(&c.name))).collect(),
        _ => vec![],
    };
    let kind_options = || {
        DistributionKind::ALL
            .iter()
            .map(|kind| (kind.to_string(), t(kind.label()).to_owned()))
            .collect()
    };
    let frequency_options = || {
        Frequency::ALL
            .iter()
            .map(|frequency| (frequency.to_string(), t(frequency.label()).to_owned()))
            .collect()
    };

    view! {
        <form
            role="search"
            aria-label=t("Filtrer l'annuaire")
            class="mb-4 grid grid-cols-2 gap-3 md:card md:mb-6 md:grid-cols-4 md:gap-4 md:p-4 lg:grid-cols-[1.5fr_1fr_1fr_1fr_1fr]"
            on:submit=move |ev| {
                ev.prevent_default();
                cancel();
                search();
            }
        >
            <div class="max-lg:col-span-full">
                <label for="nom" class="mb-1.5 block text-sm font-semibold max-md:sr-only">
                    {t("Nom ou mot-clé")}
                </label>
                <div class="relative">
                    <span class="absolute inset-y-0 start-3 grid place-items-center text-muted">
                        <Icon name="search" />
                    </span>
                    <input
                        id="nom"
                        type="search"
                        placeholder=t("Nom ou code postal")
                        class="input ps-10"
                        prop:value=move || text.get()
                        on:input:target=move |ev| {
                            text.set(ev.target().value());
                            cancel();
                            timer
                                .set_value(
                                    set_timeout_with_handle(search, Duration::from_millis(250)).ok(),
                                );
                        }
                    />
                </div>
            </div>
            <Filter
                id="ville"
                label="Ville"
                all="Toutes"
                options=Signal::derive(city_options)
                value=Signal::derive(move || query.with(|q| q.city.clone()))
                on_change=set_city
            />
            <Filter
                id="aide"
                label="Type d'aide"
                all="Tous"
                options=Signal::derive(kind_options)
                value=Signal::derive(move || query.with(|q| q.kind.map(|k| k.to_string())))
                on_change=set_kind
            />
            <Filter
                id="frequence"
                label="Fréquence"
                all="Toutes"
                options=Signal::derive(frequency_options)
                value=Signal::derive(move || query.with(|q| q.frequency.map(|f| f.to_string())))
                on_change=set_frequency
            />
            <Filter
                id="categorie"
                label="Catégorie"
                all="Toutes"
                options=Signal::derive(category_options)
                value=Signal::derive(move || query.with(|q| q.category.clone()))
                on_change=set_category
            />
        </form>
    }
}

#[component]
fn Filter(
    id: &'static str,
    label: &'static str,
    all: &'static str,
    options: Signal<Vec<(String, String)>>,
    value: Signal<Option<String>>,
    on_change: impl Fn(Option<String>) + 'static,
) -> impl IntoView {
    view! {
        <div class="min-w-0">
            <label for=id class="mb-1 block text-sm font-semibold">
                {t(label)}
            </label>
            <select
                id=id
                class="input"
                on:change:target=move |ev| {
                    on_change(Some(ev.target().value()).filter(|v| !v.is_empty()));
                }
            >
                <option value="" selected=move || value.get().is_none()>
                    {t(all)}
                </option>
                {move || {
                    options
                        .get()
                        .into_iter()
                        .map(|(option, text)| {
                            let this = option.clone();
                            view! {
                                <option
                                    value=option
                                    selected=move || value.get().as_deref() == Some(&this)
                                >
                                    {text}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
        </div>
    }
}

#[component]
fn Results(
    page: Page<distrup_shared::Association>,
    query: Memo<AssociationQuery>,
    go: Callback<(AssociationQuery, bool)>,
) -> impl IntoView {
    let (number, pages, total) = (page.page, page.page_count(), page.total);
    let filtered = query.with_untracked(|q| {
        AssociationQuery {
            page: None,
            ..q.clone()
        } != AssociationQuery::default()
    });
    let clear = move |_| go.run((AssociationQuery::default(), false));

    if page.items.is_empty() {
        return view! {
            <div aria-live="polite">
                <EmptyState
                    sticker=Sticker::Search title=t("Aucun résultat")
                >
                    <button type="button" class="btn-primary" on:click=clear>
                        {t("Effacer les filtres")}
                    </button>
                    <a class="btn-quiet" href=url("/proposer")>
                        {t("Proposer une association")}
                    </a>
                </EmptyState>
            </div>
        }
        .into_any();
    }

    let to_page = move |number: u32| {
        let next = AssociationQuery {
            page: Some(number).filter(|n| *n > 1),
            ..query.get_untracked()
        };
        go.run((next, false));
    };
    view! {
        <div class="mb-4 flex min-h-11 flex-wrap items-center justify-between gap-2">
            <p class="text-muted" role="status">
                {super::home::count_label(total)}
            </p>
            {filtered
                .then(|| {
                    view! {
                        <button type="button" class="link min-h-11" on:click=clear>
                            {t("Effacer les filtres")}
                        </button>
                    }
                })}
        </div>
        <AssociationList associations=page.items />
        <Pager number pages on_change=to_page />
    }
    .into_any()
}
