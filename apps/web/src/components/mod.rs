mod association_image;
mod card;
mod distribution;
mod form;
mod icon;
mod map;

pub use association_image::AssociationImage;
pub use card::{AssociationList, FavoriteButton};
pub use distribution::{DistributionRow, DistributionSummary, Register, when_label};
pub use form::{
    Area, Errors, FormError, Honeypot, Select, TextField, clear_on_change, set_error, set_errors,
    text_opt,
};
pub use icon::{Icon, SolidIcon};
pub use map::MapView;

use crate::i18n::{data, fill, t};
use crate::services::Reply;
use distrup_shared::ApiError;
use leptos::prelude::*;
use leptos_meta::Title;
use std::sync::LazyLock;

/// Chemin sous lequel le site est publié (`/Distrup` sur GitHub Pages), sans
/// barre finale. Lu dans `<base href>`, que Trunk renseigne.
pub fn base_path() -> &'static str {
    static BASE: LazyLock<String> = LazyLock::new(|| {
        document()
            .base_uri()
            .ok()
            .flatten()
            .and_then(|uri| web_sys_path(&uri))
            .unwrap_or_default()
    });
    &BASE
}

fn web_sys_path(uri: &str) -> Option<String> {
    let after_scheme = uri.split_once("://")?.1;
    let path = after_scheme.find('/').map(|at| &after_scheme[at..])?;
    let path = path.split(['?', '#']).next()?;
    Some(path.trim_end_matches('/').to_owned())
}

/// Lien interne : `url("/aide")` devient `/Distrup/aide` si besoin. Pour
/// `href` uniquement : `use_navigate` ajoute déjà ce préfixe.
pub fn url(path: &str) -> String {
    format!("{}{path}", base_path())
}

#[component]
pub fn PageTitle(#[prop(into)] text: Signal<String>) -> impl IntoView {
    view! { <Title text=move || format!("{} | Distrup", text.get()) /> }
}

/// Affiche une ressource : chargement, erreur avec nouvel essai, ou contenu.
pub fn loaded<T, V>(
    resource: LocalResource<Reply<T>>,
    render: impl Fn(T) -> V + Send + Sync + 'static,
) -> impl IntoView
where
    T: Clone + 'static,
    V: IntoView + 'static,
{
    move || match resource.get() {
        None => view! {
            <p role="status" class="py-12 text-center text-muted">
                {t("Chargement…")}
            </p>
        }
        .into_any(),
        Some(Err(error)) => view! {
            <ErrorState error on_retry=move || resource.refetch() />
        }
        .into_any(),
        Some(Ok(value)) => render(value).into_any(),
    }
}

#[component]
pub fn ErrorState(error: ApiError, on_retry: impl Fn() + 'static) -> impl IntoView {
    let missing = error.code == "not_found";
    let title = if missing {
        t("Page introuvable")
    } else {
        t("Le chargement a échoué")
    };
    view! {
        <div role="alert" class="mx-auto max-w-md py-16 text-center">
            <h1 class="text-2xl">{title}</h1>
            <p class="mt-2 mb-6 text-muted">{data(&error.message)}</p>
            {if missing {
                view! {
                    <a class="btn-primary" href=url("/associations")>
                        {t("Voir l'annuaire")}
                    </a>
                }
                    .into_any()
            } else {
                view! {
                    <button class="btn-primary" on:click=move |_| on_retry()>
                        {t("Réessayer")}
                    </button>
                }
                    .into_any()
            }}
        </div>
    }
}

/// Mirabelle dessinée en autocollant, purement décorative.
#[derive(Clone, Copy)]
pub enum Sticker {
    Favorites,
    Registrations,
    Search,
    Missing,
}

#[component]
pub fn StickerImage(sticker: Sticker) -> impl IntoView {
    let svg = match sticker {
        Sticker::Favorites => include_str!("../../stickers/favoris.svg"),
        Sticker::Registrations => include_str!("../../stickers/inscriptions.svg"),
        Sticker::Search => include_str!("../../stickers/recherche.svg"),
        Sticker::Missing => include_str!("../../stickers/introuvable.svg"),
    };
    view! { <div class="mx-auto mb-5 w-52" aria-hidden="true" data-sticker inner_html=svg></div> }
}

#[component]
pub fn EmptyState(
    sticker: Sticker,
    #[prop(into)] title: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="py-8 text-center">
            <StickerImage sticker />
            <h2 class="mb-6 text-xl">{title}</h2>
            <div class="flex flex-wrap justify-center gap-3">{children()}</div>
        </div>
    }
}

/// Pagination, absente s'il n'y a qu'une page.
#[component]
pub fn Pager(number: u32, pages: u32, #[prop(into)] on_change: Callback<u32>) -> impl IntoView {
    // Calculé hors de `view!`, qui lirait « > » comme une fin de balise.
    let (first, last) = (number <= 1, number >= pages);
    (pages > 1).then(|| {
        view! {
            <nav aria-label=t("Pages") class="mt-8 flex items-center justify-center gap-4">
                <button
                    type="button"
                    class="btn-quiet"
                    disabled=first
                    on:click=move |_| on_change.run(number - 1)
                >
                    {t("Précédent")}
                </button>
                <span class="text-muted">{fill("Page {} sur {}", &[&number.to_string(), &pages.to_string()])}</span>
                <button
                    type="button"
                    class="btn-quiet"
                    disabled=last
                    on:click=move |_| on_change.run(number + 1)
                >
                    {t("Suivant")}
                </button>
            </nav>
        }
    })
}

/// Rappelle qu'une fiche est inventée.
#[component]
pub fn DemoBadge() -> impl IntoView {
    view! {
        <span class="inline-flex rounded-full border border-line px-3 py-0.5 text-sm text-muted">
            {t("Fiche fictive")}
        </span>
    }
}

#[component]
pub fn Logo(#[prop(optional)] inverted: bool) -> impl IntoView {
    let text = if inverted { "text-white" } else { "text-ink" };
    let part = if inverted { "fill-white" } else { "fill-ink" };
    view! {
        <span class="inline-flex items-center gap-2">
            // Un disque dont une part est partagée.
            <svg viewBox="0 0 32 32" class="size-7" aria-hidden="true">
                <path d="M15 4v13h13A13 13 0 1 1 15 4Z" class="fill-mirabelle" />
                <path d="M19 2a11 11 0 0 1 11 11H19Z" class=part />
            </svg>
            <span class=format!("text-2xl font-medium tracking-[-0.05em] {text}")>
                "distrup"
            </span>
        </span>
    }
}
