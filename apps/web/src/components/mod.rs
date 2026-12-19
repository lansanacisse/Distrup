mod card;
mod form;
mod icon;
mod map;

pub use card::{CardGrid, FavoriteButton};
pub use form::{
    Area, Errors, FormError, Honeypot, Select, TextField, set_error, set_errors, text_opt,
};
pub use icon::Icon;
pub use map::MapView;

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

/// Lien interne : `url("/villes")` devient `/Distrup/villes` si besoin. Pour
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
                "Chargement…"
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
        "Page introuvable"
    } else {
        "Le chargement a échoué"
    };
    view! {
        <div role="alert" class="mx-auto max-w-md py-16 text-center">
            <h1 class="text-2xl">{title}</h1>
            <p class="mt-2 mb-6 text-muted">{error.message}</p>
            {if missing {
                view! {
                    <a class="btn-primary" href=url("/associations")>
                        "Voir l'annuaire"
                    </a>
                }
                    .into_any()
            } else {
                view! {
                    <button class="btn-primary" on:click=move |_| on_retry()>
                        "Réessayer"
                    </button>
                }
                    .into_any()
            }}
        </div>
    }
}

#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    #[prop(into)] text: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="rounded-card border border-dashed border-line bg-sand/50 px-6 py-12 text-center">
            <h2 class="text-xl">{title}</h2>
            <p class="mx-auto mt-2 mb-6 max-w-md text-muted">{text}</p>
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
            <nav aria-label="Pages" class="mt-8 flex items-center justify-center gap-4">
                <button
                    type="button"
                    class="btn-quiet"
                    disabled=first
                    on:click=move |_| on_change.run(number - 1)
                >
                    "Précédent"
                </button>
                <span class="text-muted">{format!("Page {number} sur {pages}")}</span>
                <button
                    type="button"
                    class="btn-quiet"
                    disabled=last
                    on:click=move |_| on_change.run(number + 1)
                >
                    "Suivant"
                </button>
            </nav>
        }
    })
}

/// Rappelle qu'une fiche est inventée.
#[component]
pub fn DemoBadge() -> impl IntoView {
    view! {
        <span class="inline-flex rounded-md bg-sun-soft px-2 py-0.5 text-sm font-medium text-sun-ink">
            "Fiche fictive"
        </span>
    }
}

#[component]
pub fn Logo(#[prop(optional)] inverted: bool) -> impl IntoView {
    let text = if inverted {
        "text-white"
    } else {
        "text-leaf-dark"
    };
    view! {
        <span class="inline-flex items-center gap-2.5">
            <svg viewBox="0 0 32 32" class="size-8" aria-hidden="true">
                <rect width="32" height="32" rx="9" class="fill-leaf" />
                <path d="M6.5 16h19a9.5 9.5 0 0 1-19 0Z" class="fill-cream" />
                <path d="M16 13.5c0-3.6 2.2-6 6-6.5 0 4-2.2 6.5-6 6.5Z" class="fill-sprout" />
            </svg>
            <span class=format!("font-display text-2xl font-extrabold tracking-tight {text}")>
                "distrup"
            </span>
        </span>
    }
}
