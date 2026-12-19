use super::PageHeader;
use crate::{
    components::{Icon, PageTitle, url},
    services::{directory::cities, is_demo, local},
};
use leptos::prelude::*;

/// Adresse et page de dons reprises de l'application foodCampus.
const CONTACT: &str = "foodcampus.dev@gmail.com";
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
            text="La précarité alimentaire touche de nombreux étudiants. L'aide existe, mais elle est dispersée et souvent méconnue."
        />
        <div class="wrap space-y-12">
            <Section title="Ce que fait Distrup">
                <p>
                    "Distrup recense les associations qui distribuent de la nourriture aux étudiants : où, quand et à quelles conditions. Nous ne les remplaçons pas, nous aidons à les trouver."
                </p>
            </Section>
            <Section title="Nos règles">
                <ul class="list-disc space-y-2 pl-5">
                    <li>"Nous nous appuyons sur des structures qui existent déjà."</li>
                    <li>"Leurs distributions alimentaires sont gratuites."</li>
                    <li>"La consultation est publique et gratuite, sans compte ni publicité."</li>
                    <li>"Chaque fiche est vérifiée par une personne avant publication."</li>
                    <li>"Chacun peut proposer une association ou signaler une erreur."</li>
                    <li>"Nous collectons le moins de données possible."</li>
                </ul>
            </Section>
            <Section title="Soutenir le projet">
                <p>
                    "Distrup est un projet indépendant. Les dons servent uniquement au développement, à la maintenance et à l'hébergement."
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
            "Comment ça marche ?",
            "Choisissez votre ville, lisez les horaires et les conditions, inscrivez-vous, puis allez-y. Gardez l'adresse dans vos favoris pour la retrouver.",
        ),
        (
            "Que fait le bouton « M'inscrire » ?",
            "Il note la distribution dans Mes inscriptions, sur cet appareil. L'association n'est pas prévenue : si elle demande une réservation, contactez-la aussi.",
        ),
        (
            "À qui s'adresse Distrup ?",
            "À tous les étudiants, en particulier ceux qui traversent une période difficile. Le site est gratuit et sans compte.",
        ),
        (
            "Les informations sont-elles fiables ?",
            "Chaque fiche est vérifiée avant publication et porte la date de sa dernière vérification. Les horaires peuvent changer : contactez l'association avant de vous déplacer.",
        ),
        (
            "Ma ville n'est pas disponible, que faire ?",
            "Proposez une association de votre ville. Nous l'examinerons et ajouterons la ville avec elle.",
        ),
        (
            "Comment signaler une erreur ou une fermeture ?",
            "Ouvrez la fiche de l'association et choisissez « Signaler une erreur ».",
        ),
        (
            "Où sont enregistrés mes favoris ?",
            "Dans votre navigateur, sur cet appareil. Ils disparaissent si vous effacez les données du site.",
        ),
        (
            "Est-ce gratuit ?",
            "Oui, entièrement, sans publicité ni abonnement.",
        ),
    ];
    view! {
        <PageTitle text="Aide" />
        <PageHeader title="Aide" text="Les questions les plus fréquentes." />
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
            <label for="ma-ville" class="block text-2xl font-medium tracking-[-0.04em]">
                "Ma ville"
            </label>
            <p id="ma-ville-aide" class="mt-1 mb-4 text-muted">
                "L'accueil affiche les distributions de cette ville."
            </p>
            <select
                id="ma-ville"
                class="input max-w-sm"
                aria-describedby="ma-ville-aide"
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
        ("/aide", "help", "Aide", "Les questions fréquentes"),
        (
            "/signaler",
            "flag",
            "Signaler une erreur",
            "Horaire, adresse ou fermeture",
        ),
        (
            "/confidentialite",
            "lock",
            "Confidentialité",
            "Ce qui est enregistré, et où",
        ),
        (
            "/a-propos",
            "info",
            "À propos",
            "Le projet et comment le soutenir",
        ),
        ("/admin", "key", "Administration", "Réservé à l'équipe"),
    ];
    view! {
        <PageTitle text="Réglages" />
        <PageHeader title="Réglages" text="Votre ville, l'aide et les informations sur Distrup." />
        <div class="wrap">
            <CitySetting />
            <ul class="max-w-3xl divide-y divide-line border-y border-line">
                {links
                    .map(|(path, icon, title, text)| {
                        view! {
                            <li>
                                <a href=url(path) class="group flex items-center gap-4 py-4">
                                    <span class="grid size-11 shrink-0 place-items-center rounded-full bg-mist group-hover:bg-mirabelle">
                                        <Icon name=icon />
                                    </span>
                                    <span>
                                        <span class="block text-lg font-medium">{title}</span>
                                        <span class="text-muted">{text}</span>
                                    </span>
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
                    "Vos favoris, vos inscriptions et votre ville sont enregistrés sur votre appareil. Ils ne nous sont jamais transmis."
                </p>
            </Section>
            <Section title="Propositions et signalements">
                {if is_demo() {
                    view! {
                        <p>
                            "Cette version de démonstration n'envoie rien : vos saisies restent dans votre navigateur et vous pouvez les effacer."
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
                    "Les pages avec une carte chargent des images depuis OpenStreetMap, qui reçoit alors votre adresse IP. Les adresses sont aussi écrites dans la page."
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
