use super::PageHeader;
use crate::components::{PageTitle, SolidIcon, url};
use crate::i18n::t;
use leptos::prelude::*;

const ROW: &str = "group flex min-h-16 w-full items-center gap-6 text-start text-lg hover:text-ink";

/// Réglages et pages secondaires, en liste simple.
#[component]
pub fn Settings() -> impl IntoView {
    let links = [
        ("/aide", "help", "Aide et FAQ"),
        ("/signaler", "flag", "Signaler une erreur"),
        ("/confidentialite", "shield", "Confidentialité"),
        ("/mentions-legales", "file", "Mentions légales"),
        ("/soutenir", "heart", "Soutien et dons"),
        ("/a-propos", "info", "À propos"),
        ("/admin", "key", "Administration"),
    ];
    view! {
        <PageTitle text=t("Réglages") />
        <PageHeader title=t("Réglages") />
        <div class="wrap">
            <div class="max-w-3xl">
                <a href=url("/configuration") class=ROW>
                    <RowContent icon="sliders" label="Configurer l'application" />
                </a>
                <h2 class="mt-6 mb-2 text-xl">{t("Liens")}</h2>
                <ul>
                    {links
                        .map(|(path, icon, label)| {
                            view! {
                                <li>
                                    <a href=url(path) class=ROW>
                                        <RowContent icon label />
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <p class="py-8 text-center text-muted">
                    {concat!("Version ", env!("CARGO_PKG_VERSION"))}
                </p>
            </div>
        </div>
    }
}

#[component]
fn RowContent(icon: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <SolidIcon name=icon class="size-6 text-muted group-hover:text-ink" />
        <span class="grow">{t(label)}</span>
        <SolidIcon name="next" class="size-5 text-muted rtl:-scale-x-100" />
    }
}
