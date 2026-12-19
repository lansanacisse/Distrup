use super::{Heading, Status};
use crate::{
    components::{Pager, loaded, url},
    services::admin,
};
use distrup_domain::AssociationStatus;
use distrup_shared::{Association, AssociationQuery};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

#[component]
pub fn List() -> impl IntoView {
    let initial = use_query_map()
        .with_untracked(|query| query.get("status"))
        .and_then(|status| status.parse::<AssociationStatus>().ok());
    let status = RwSignal::new(initial);
    let text = RwSignal::new(String::new());
    let page = RwSignal::new(1_u32);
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
                "Ajouter une association"
            </a>
        </Heading>
        <div class="mb-6 grid gap-4 sm:grid-cols-[2fr_1fr]">
            <label class="font-semibold">
                "Rechercher"
                <input
                    type="search"
                    class="input mt-1.5 font-normal"
                    on:change:target=move |ev| {
                        page.set(1);
                        text.set(ev.target().value());
                    }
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
                    <ul class="divide-y divide-line border-y border-line">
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
                class="flex items-center justify-between gap-4 px-2 py-3 hover:bg-white"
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
