use super::{DemoBadge, Icon, url};
use crate::services::favorites::Favorites;
use distrup_shared::Association;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn FavoriteButton(
    id: Uuid,
    #[prop(into)] name: String,
    /// Affiche un libellé visible à côté du cœur.
    #[prop(optional)]
    labelled: bool,
) -> impl IntoView {
    let favorites = Favorites::expect();
    let active = move || favorites.contains(id);
    let label = format!("Ajouter {name} aux favoris");
    view! {
        <button
            type="button"
            class=move || {
                let shape = if labelled { "btn-quiet" } else { "grid size-11 place-items-center rounded-full hover:bg-clay-soft" };
                let color = if active() { "text-clay [&_svg]:fill-current" } else { "text-muted" };
                format!("{shape} {color}")
            }
            aria-label=(!labelled).then_some(label)
            aria-pressed=move || active().to_string()
            on:click=move |_| favorites.toggle(id)
        >
            <Icon name="heart" />
            {labelled
                .then_some(
                    move || if active() { "Dans vos favoris" } else { "Ajouter aux favoris" },
                )}
        </button>
    }
}

#[component]
pub fn AssociationCard(association: Association) -> impl IntoView {
    let a = association;
    let href = url(&format!("/associations/{}", a.slug));
    let schedule = a.schedule_summary();
    let conditions = a
        .distributions
        .first()
        .and_then(|d| d.access_conditions.clone());
    let kinds = a.kinds();
    view! {
        <article class="card relative flex flex-col p-5 transition-colors hover:border-leaf">
            <div class="flex items-start justify-between gap-2">
                <h3 class="pt-1.5 text-xl leading-snug">
                    // Le lien couvre la carte ; le bouton favori reste au-dessus.
                    <a class="after:absolute after:inset-0 after:rounded-card" href=href>
                        {a.name.clone()}
                    </a>
                </h3>
                <div class="relative z-10 -mt-1 -mr-2">
                    <FavoriteButton id=a.id name=a.name.clone() />
                </div>
            </div>
            <p class="mt-1 flex items-center gap-1.5 text-muted">
                <Icon name="pin" class="size-4" />
                {a.city.name.clone()}
            </p>
            {schedule
                .map(|text| {
                    view! {
                        <p class="mt-1 flex items-start gap-1.5 text-ink">
                            <Icon name="clock" class="mt-1 size-4 text-leaf" />
                            {text}
                        </p>
                    }
                })}
            {conditions
                .map(|text| view! { <p class="mt-3 line-clamp-2 text-sm text-muted">{text}</p> })}
            <div class="mt-auto flex flex-wrap gap-1.5 pt-4">
                {kinds
                    .into_iter()
                    .map(|kind| view! { <span class="tag">{kind.label()}</span> })
                    .collect_view()} {a.is_demo.then(|| view! { <DemoBadge /> })}
            </div>
        </article>
    }
}

#[component]
pub fn CardGrid(associations: Vec<Association>) -> impl IntoView {
    view! {
        <ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {associations
                .into_iter()
                .map(|association| {
                    view! {
                        <li class="grid">
                            <AssociationCard association />
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
