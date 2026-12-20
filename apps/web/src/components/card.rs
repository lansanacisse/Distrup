use super::{AssociationImage, DemoBadge, Icon, url};
use crate::i18n::{data, fill, t};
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
    let label = fill("Ajouter {} aux favoris", &[&name]);
    view! {
        <button
            type="button"
            class=move || {
                let shape = if labelled { "btn-quiet" } else { "grid size-11 place-items-center rounded-full hover:bg-mirabelle hover:text-plum" };
                let color = if active() { "text-ink [&_svg]:fill-current" } else { "text-muted" };
                format!("{shape} {color}")
            }
            aria-label=(!labelled).then_some(label)
            aria-pressed=move || active().to_string()
            on:click=move |_| favorites.toggle(id)
        >
            <Icon name="heart" />
            {labelled
                .then_some(
                    move || if active() { t("Dans vos favoris") } else { t("Ajouter aux favoris") },
                )}
        </button>
    }
}

/// Ligne de l'annuaire. Le lien couvre toute la ligne ; le bouton favori reste
/// au-dessus.
#[component]
fn AssociationRow(association: Association) -> impl IntoView {
    let a = association;
    let href = url(&format!("/associations/{}", a.slug));
    let schedule = a.schedule_summary();
    let conditions = a
        .distributions
        .first()
        .and_then(|d| d.access_conditions.clone());
    let kinds = a.kinds();
    view! {
        <article class="group relative flex items-start gap-4 py-6 pe-12 md:items-center md:gap-8">
            <AssociationImage association=a.clone() class="w-20 md:w-28" />
            <div class="grid min-w-0 flex-1 gap-x-8 gap-y-2 md:grid-cols-[1.2fr_1fr]">
            <div>
                <h3 class="text-2xl leading-tight sm:text-3xl">
                    <a
                        class="decoration-mirabelle decoration-4 underline-offset-4 group-hover:underline after:absolute after:inset-0"
                        href=href
                    >
                        {a.name.clone()}
                    </a>
                </h3>
                <p class="mt-1 text-lg text-muted">{a.city.name.clone()}</p>
            </div>
            <div>
                {schedule.map(|text| view! { <p class="text-lg font-medium">{data(&text)}</p> })}
                {conditions.map(|text| view! { <p class="line-clamp-2 text-muted">{data(&text)}</p> })}
                <div class="mt-3 flex flex-wrap gap-1.5">
                    {kinds
                        .into_iter()
                        .map(|kind| view! { <span class="tag">{t(kind.label())}</span> })
                        .collect_view()} {a.is_demo.then(|| view! { <DemoBadge /> })}
                </div>
            </div>
            </div>
            <div class="absolute top-4 -end-2 z-10">
                <FavoriteButton id=a.id name=a.name.clone() />
            </div>
        </article>
    }
}

#[component]
pub fn AssociationList(associations: Vec<Association>) -> impl IntoView {
    view! {
        <ul class="divide-y divide-line border-y border-line">
            {associations
                .into_iter()
                .map(|association| {
                    view! {
                        <li>
                            <AssociationRow association />
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
