use super::PageHeader;
use crate::i18n::t;
use crate::{
    components::{PageTitle, SolidIcon, url},
    services::device::{self, Shared},
};
use leptos::{prelude::*, task::spawn_local};

/// Page de dons du projet.
const DONATE: &str = "https://ko-fi.com/tandian";

#[component]
pub fn Support() -> impl IntoView {
    let status = RwSignal::new("");
    let share = move |_| {
        spawn_local(async move {
            status.set(match device::share(&url("/")).await {
                Shared::Done => "",
                Shared::Copied => t("Lien copié."),
                Shared::Failed => t("Partage impossible sur cet appareil."),
            });
        });
    };
    view! {
        <PageTitle text=t("Soutenir Distrup") />
        <PageHeader
            title=t("Soutenir Distrup")
            text=t("Distrup est développé bénévolement. S'il vous est utile, vous pouvez l'aider de plusieurs façons.")
        />
        <div class="wrap">
            <div class="max-w-3xl">
                <Way icon="heart" title="Faire un don" text="Le montant est libre.">
                    <a class="btn-primary" href=DONATE target="_blank" rel="noopener noreferrer">
                        {t("Donner sur Ko-fi")}
                    </a>
                </Way>
                <h2 class="mt-12 mb-6 text-2xl">{t("Sans dépenser d'argent")}</h2>
                <div class="space-y-8">
                    <Way
                        icon="share"
                        title="Partager Distrup"
                        text="Parlez-en aux étudiants autour de vous."
                    >
                        <button type="button" class="btn-quiet" on:click=share>
                            {t("Partager")}
                        </button>
                        <span role="status" class="self-center">
                            {status}
                        </span>
                    </Way>
                    <Way
                        icon="plus"
                        title="Proposer une association"
                        text="Faites connaître une distribution gratuite de votre ville."
                    >
                        <a class="btn-quiet" href=url("/proposer")>
                            {t("Proposer")}
                        </a>
                    </Way>
                    <Way
                        icon="flag"
                        title="Signaler une erreur"
                        text="Un horaire a changé ? Votre message évite un déplacement inutile."
                    >
                        <a class="btn-quiet" href=url("/signaler")>
                            {t("Signaler")}
                        </a>
                    </Way>
                </div>
                <p class="mt-12 text-lg">{t("Merci. Chaque geste compte, même petit.")}</p>
            </div>
        </div>
    }
}

#[component]
fn Way(
    icon: &'static str,
    title: &'static str,
    text: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="flex gap-5">
            <SolidIcon name=icon class="mt-1 size-6 text-muted" />
            <div>
                <h3 class="text-xl">{t(title)}</h3>
                <p class="mt-1 mb-4 text-muted">{t(text)}</p>
                <div class="flex flex-wrap gap-3">{children()}</div>
            </div>
        </section>
    }
}
