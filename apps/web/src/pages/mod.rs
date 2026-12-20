pub mod about;
pub mod admin;
pub mod association_detail;
pub mod associations;
pub mod configuration;
pub mod favorites;
pub mod home;
pub mod registrations;
pub mod reports;
pub mod settings;
pub mod suggestions;
pub mod support;

use crate::components::{PageTitle, Sticker, StickerImage, url};
use crate::i18n::t;
use leptos::prelude::*;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <PageTitle text=t("Page introuvable") />
        <div class="wrap py-12 text-center md:py-20">
            <StickerImage sticker=Sticker::Missing />
            <h1 class="mb-8 text-4xl">{t("Cette page n'existe pas")}</h1>
            <a class="btn-primary" href=url("/associations")>
                {t("Voir l'annuaire")}
            </a>
        </div>
    }
}

/// En-tête commun aux pages intérieures.
#[component]
pub fn PageHeader(
    #[prop(into)] title: String,
    #[prop(optional, into)] text: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="wrap pt-6 pb-5 md:pt-14 md:pb-8">
            <h1 class="text-4xl leading-none md:text-7xl">{title}</h1>
            {text.map(|text| view! { <p class="mt-2 max-w-2xl text-lg md:mt-5 md:text-xl text-muted">{text}</p> })}
            {children.map(|children| children())}
        </div>
    }
}
