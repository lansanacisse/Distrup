use super::{Heading, Status};
use crate::{
    components::{Pager, loaded, url},
    services::{admin, directory::query_string},
};
use distrup_domain::AssociationStatus;
use distrup_shared::{Association, AssociationQuery};
use leptos::{leptos_dom::helpers::debounce, prelude::*};
use leptos_router::{
    NavigateOptions,
    hooks::{use_navigate, use_query_map},
};
use std::time::Duration;

#[component]
pub fn List() -> impl IntoView {
    let query = use_query_map();
    let initial = query
        .with_untracked(|query| query.get("status"))
        .and_then(|status| status.parse::<AssociationStatus>().ok());
    let status = RwSignal::new(initial);
    let text = RwSignal::new(
        query
            .with_untracked(|query| query.get("q"))
            .unwrap_or_default(),
    );
    // Les filtres suivent dans l'adresse : recharger ou revenir les garde.
    let navigate = use_navigate();
    Effect::new(move |seen: Option<()>| {
        let filters = AssociationQuery {
            q: Some(text.get()).filter(|text| !text.trim().is_empty()),
            ..Default::default()
        };
        let mut target = format!("/admin/associations?{}", query_string(&filters));
        if let Some(status) = status.get() {
            let separator = if target.ends_with('?') { "" } else { "&" };
            target.push_str(&format!("{separator}status={status}"));
        }
        if seen.is_some() {
            let options = NavigateOptions {
                replace: true,
                scroll: false,
                ..Default::default()
            };
            navigate(target.trim_end_matches('?'), options);
        }
    });
    let page = RwSignal::new(1_u32);
    // Une requête quand la saisie s'arrête, pas à chaque lettre.
    let mut search = debounce(Duration::from_millis(300), move |value: String| {
        page.set(1);
        text.set(value);
    });
    let list = LocalResource::new(move || {
        let query = AssociationQuery {
            q: Some(text.get()).filter(|text| !text.trim().is_empty()),
            page: Some(page.get()),
            per_page: Some(20),
            ..Default::default()
        };
        admin::associations(query, status.get())
    });
    view! {
        <Heading title="Associations">
            <a class="btn-primary" href=url("/admin/associations/nouvelle")>
                <span>
                    "Ajouter" <span class="max-sm:sr-only">" une association"</span>
                </span>
            </a>
        </Heading>
        <div class="mb-4 grid grid-cols-[3fr_2fr] gap-3 sm:mb-6 sm:grid-cols-[2fr_1fr] sm:gap-4">
            <label class="font-semibold">
                "Rechercher"
                <input
                    type="search"
                    value=text.get_untracked()
                    class="input mt-1.5 font-normal"
                    on:input:target=move |ev| search(ev.target().value())
                />
            </label>
            <label class="font-semibold">
                "État"
                <select
                    class="input mt-1.5 font-normal"
                    on:change:target=move |ev| {
                        page.set(1);
                        status.set(ev.target().value().parse().ok());
                    }
                >
                    <option value="">"Tous"</option>
                    {AssociationStatus::ALL
                        .iter()
                        .map(|option| {
                            view! {
                                <option value=option.as_str() selected=initial == Some(*option)>
                                    {option.label()}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </label>
        </div>
        {loaded(
            list,
            move |found| {
                if found.items.is_empty() {
                    return view! { <p class="text-muted">"Aucune fiche ne correspond."</p> }
                        .into_any();
                }
                let (number, pages) = (found.page, found.page_count());
                view! {
                    <ul>
                        {found
                            .items
                            .into_iter()
                            .map(|association| view! { <Row association /> })
                            .collect_view()}
                    </ul>
                    <Pager number pages on_change=move |next| page.set(next) />
                }
                    .into_any()
            },
        )}
    }
}

#[component]
fn Row(association: Association) -> impl IntoView {
    let tone = match association.status {
        AssociationStatus::Published => "good",
        AssociationStatus::Pending => "wait",
        AssociationStatus::Archived => "off",
    };
    view! {
        <li>
            <a
                href=url(&format!("/admin/associations/{}", association.id))
                class="flex items-center justify-between gap-4 px-2 py-3 hover:bg-paper"
            >
                <span class="min-w-0">
                    <span class="block truncate font-semibold">{association.name}</span>
                    <span class="text-muted">{association.city.name}</span>
                </span>
                <Status label=association.status.label() tone />
            </a>
        </li>
    }
}
