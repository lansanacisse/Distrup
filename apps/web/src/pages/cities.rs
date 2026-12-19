use super::{PageHeader, home::count_label};
use crate::{
    components::{AssociationList, EmptyState, PageTitle, loaded, url},
    services::directory::{all_associations, cities, city},
};
use distrup_shared::{AssociationQuery, City};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
pub fn Cities() -> impl IntoView {
    let all = LocalResource::new(cities);
    view! {
        <PageTitle text="Villes" />
        <PageHeader title="Villes" text="Choisissez la vôtre pour voir les associations qui y distribuent." />
        <div class="wrap">
            {loaded(all, |cities| view! { <CityList cities /> })}
        </div>
    }
}

#[component]
fn CityList(cities: Vec<City>) -> impl IntoView {
    view! {
        <ul class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {cities
                .into_iter()
                .map(|city| {
                    let tone = if city.association_count > 0 {
                        "font-semibold text-plum"
                    } else {
                        "text-muted"
                    };
                    view! {
                        <li>
                            <a
                                href=url(&format!("/villes/{}", city.slug))
                                class="card flex items-baseline justify-between gap-4 px-5 py-4 hover:border-plum"
                            >
                                <span>
                                    <span class="block text-xl font-bold">{city.name}</span>
                                    <span class="text-sm text-muted">{city.region}</span>
                                </span>
                                <span class=tone>{count_label(city.association_count)}</span>
                            </a>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
pub fn CityDetail() -> impl IntoView {
    let params = use_params_map();
    let slug = Memo::new(move |_| params.with(|p| p.get("slug").unwrap_or_default()));
    let found = LocalResource::new(move || {
        let slug = slug.get();
        async move {
            let city = city(slug.clone()).await?;
            let query = AssociationQuery {
                city: Some(slug),
                ..Default::default()
            };
            Ok((city, all_associations(query).await?))
        }
    });
    loaded(found, |(city, associations)| {
        let title = format!("Aide alimentaire à {}", city.name);
        let text = match associations.len() {
            0 => "Aucune association publiée pour le moment.".to_owned(),
            1 => "Une association publiée.".to_owned(),
            n => format!("{n} associations publiées."),
        };
        view! {
            <PageTitle text=title.clone() />
            <PageHeader title text />
            <div class="wrap">
                {if associations.is_empty() {
                    view! {
                        <EmptyState
                            title=format!("Nous n'avons encore rien à {}", city.name)
                            text="Le service social de votre Crous peut vous orienter. Et si vous connaissez une distribution, proposez-la."
                        >
                            <a class="btn-primary" href=url("/proposer")>
                                "Proposer une association"
                            </a>
                            <a class="btn-quiet" href=url("/villes")>
                                "Voir les autres villes"
                            </a>
                        </EmptyState>
                    }
                        .into_any()
                } else {
                    view! { <AssociationList associations /> }.into_any()
                }}
            </div>
        }
    })
}
