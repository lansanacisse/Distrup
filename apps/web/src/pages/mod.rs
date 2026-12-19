pub mod about;
pub mod admin;
pub mod association_detail;
pub mod associations;
pub mod cities;
pub mod favorites;
pub mod home;
pub mod registrations;
pub mod reports;
pub mod suggestions;

use crate::components::{PageTitle, url};
use leptos::prelude::*;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <PageTitle text="Page introuvable" />
        <div class="wrap py-24 text-center">
            <h1 class="text-4xl">"Cette page n'existe pas"</h1>
            <p class="mt-3 mb-8 text-lg text-muted">
                "L'adresse a peut-être changé, ou l'association a été retirée de l'annuaire."
            </p>
            <a class="btn-primary" href=url("/associations")>
                "Voir l'annuaire"
            </a>
        </div>
    }
}

/// En-tête commun aux pages intérieures.
#[component]
pub fn PageHeader(
    #[prop(into)] title: String,
    #[prop(into)] text: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="wrap pt-6 pb-5 md:pt-14 md:pb-8">
            <h1 class="text-4xl leading-none md:text-7xl">{title}</h1>
            <p class="mt-2 max-w-2xl text-lg md:mt-5 md:text-xl text-muted">{text}</p>
            {children.map(|children| children())}
        </div>
    }
}
