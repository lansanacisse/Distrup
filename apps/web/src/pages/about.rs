use super::PageHeader;
use crate::{
    components::{Icon, PageTitle, url},
    services::{directory::cities, is_demo, local},
};
use leptos::prelude::*;

/// Adresse et page de dons reprises de l'application foodCampus.
pub const CONTACT: &str = "foodcampus.dev@gmail.com";
const DONATE: &str = "https://paypal.me/tandian7?locale.x=fr_FR&country.x=FR";

#[component]
fn Section(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="prose-text">
            <h2 class="text-2xl text-plum">{title}</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn About() -> impl IntoView {
    view! {
        <PageTitle text="À propos" />
        <PageHeader
            title="Rendre l'aide visible"
            text="Distrup recense les distributions alimentaires gratuites ouvertes aux étudiants : où, quand, à quelles conditions."
        />
        <div class="wrap space-y-12">
            <Section title="Soutenir le projet">
                <p>
                    "Les dons servent au développement et à l'hébergement."
                </p>
                <p>
                    <a class="link" href=DONATE target="_blank" rel="noopener noreferrer">
                        "Faire un don avec PayPal"
                    </a>
                </p>
            </Section>
        </div>
    }
}

#[component]
pub fn Help() -> impl IntoView {
    let questions = [
        (
            "Que fait le bouton « M'inscrire » ?",
            "Il ouvre la page de l'association. Au retour, confirmez votre inscription pour la retrouver dans Mes inscriptions.",
        ),
        (
            "Les informations sont-elles fiables ?",
            "Chaque fiche porte la date de sa vérification. Les horaires peuvent changer : appelez avant de vous déplacer.",
        ),
        (
            "Ma ville n'est pas disponible, que faire ?",
            "Proposez une association : la ville sera ajoutée avec elle.",
        ),
    ];
    view! {
        <PageTitle text="Aide" />
        <PageHeader title="Aide" />
        <div class="wrap">
            <div class="max-w-3xl divide-y divide-line border-y border-line">
                {questions
                    .into_iter()
                    .map(|(question, answer)| {
                        view! {
                            <details class="group py-4">
                                <summary class="flex cursor-pointer items-center justify-between gap-4 text-lg font-semibold">
                                    {question}
                                    <span class="text-2xl text-plum group-open:rotate-45" aria-hidden="true">
                                        "+"
                                    </span>
                                </summary>
                                <p class="mt-2 max-w-2xl text-muted">{answer}</p>
                            </details>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
fn CitySetting() -> impl IntoView {
    let all = LocalResource::new(cities);
    let saved = RwSignal::new(local::last_city().map(|(slug, _)| slug));
    let changed = RwSignal::new(false);
    let pick = move |slug: String| {
        if let Some(Ok(list)) = all.get_untracked()
            && let Some(city) = list.iter().find(|city| city.slug == slug)
        {
            local::remember_city(&city.slug, &city.name);
            saved.set(Some(slug));
            changed.set(true);
        }
    };
    view! {
        <div class="mb-8 max-w-3xl rounded-3xl bg-mist p-5 md:p-8">
            <label for="ma-ville" class="mb-4 block text-2xl font-medium tracking-[-0.04em]">
                "Ma ville"
            </label>
            <select
                id="ma-ville"
                class="input max-w-sm"
                on:change:target=move |ev| pick(ev.target().value())
            >
                <option value="" disabled=true selected=move || saved.get().is_none()>
                    "Choisir une ville"
                </option>
                {move || {
                    all.get()
                        .and_then(Result::ok)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|city| {
                            let slug = city.slug.clone();
                            let selected = move || saved.with(|s| s.as_ref() == Some(&slug));
                            view! {
                                <option value=city.slug selected=selected>
                                    {city.name}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
            <p role="status" class="mt-3 empty:hidden">
                {move || changed.get().then_some("Ville enregistrée.")}
            </p>
        </div>
    }
}

/// Réglage de la ville et pages secondaires, réunies pour alléger les autres écrans du téléphone.
#[component]
pub fn Settings() -> impl IntoView {
    let links = [
        ("/aide", "help", "Aide"),
        ("/signaler", "flag", "Signaler une erreur"),
        ("/confidentialite", "lock", "Confidentialité"),
        ("/a-propos", "info", "À propos"),
        ("/admin", "key", "Administration"),
    ];
    view! {
        <PageTitle text="Réglages" />
        <PageHeader title="Réglages" />
        <div class="wrap">
            <CitySetting />
            <ul class="max-w-3xl divide-y divide-line border-y border-line">
                {links
                    .map(|(path, icon, title)| {
                        view! {
                            <li>
                                <a href=url(path) class="group flex items-center gap-4 py-4">
                                    <span class="grid size-11 shrink-0 place-items-center rounded-full bg-mist group-hover:bg-mirabelle">
                                        <Icon name=icon />
                                    </span>
                                    <span class="text-lg font-medium">{title}</span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}

#[component]
pub fn Privacy() -> impl IntoView {
    view! {
        <PageTitle text="Confidentialité" />
        <PageHeader
            title="Confidentialité"
            text="Distrup n'a ni compte visiteur, ni publicité, ni mesure d'audience."
        />
        <div class="wrap space-y-12">
            <Section title="Dans votre navigateur">
                <p>
                    "Vos favoris, vos inscriptions et votre ville restent sur votre appareil."
                </p>
            </Section>
            <Section title="Propositions et signalements">
                {if is_demo() {
                    view! {
                        <p>
                            "Rien n'est envoyé : vos saisies restent dans votre navigateur."
                        </p>
                    }
                } else {
                    view! {
                        <p>
                            "Nous utilisons ce que vous saisissez uniquement pour vérifier et corriger l'annuaire. Votre e-mail est facultatif et effacé 90 jours après le traitement. Votre adresse IP sert, en mémoire seulement, à limiter les envois abusifs."
                        </p>
                    }
                }}
            </Section>
            <Section title="Cartes">
                <p>
                    "Les cartes viennent d'OpenStreetMap, qui reçoit alors votre adresse IP."
                </p>
            </Section>
            <Section title="Vos droits">
                <p>
                    "Pour consulter ou supprimer une information vous concernant, écrivez à "
                    <a class="link" href=format!("mailto:{CONTACT}")>
                        {CONTACT}
                    </a> ". Vous pouvez aussi "
                    <a class="link" href=url("/signaler")>
                        "signaler une fiche"
                    </a> "."
                </p>
            </Section>
        </div>
    }
}
