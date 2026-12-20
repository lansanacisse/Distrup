use super::PageHeader;
use crate::{
    components::{Icon, PageTitle, url},
    services::{is_demo, mail::CONTACT},
};
use leptos::prelude::*;

/// Page de dons reprise de l'application foodCampus.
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
            title="À propos"
            text="Distrup aide les étudiants à trouver les distributions alimentaires gratuites près de chez eux."
        />
        <div class="wrap space-y-10">
            <Section title="Les associations">
                <p>
                    "Nous présentons uniquement des structures qui existent déjà et dont les distributions sont gratuites. Elles organisent elles-mêmes leurs distributions et leurs inscriptions. Distrup est indépendant et ne les représente pas."
                </p>
            </Section>
            <Section title="Les informations">
                <p>
                    "Elles viennent des associations et d'organismes publics. Chaque fiche indique la date de sa dernière vérification."
                </p>
            </Section>
            <Section title="Soutenir le projet">
                <p>
                    <a class="btn-primary" href=DONATE target="_blank" rel="noopener noreferrer">
                        "Faire un don"
                    </a>
                </p>
            </Section>
        </div>
    }
}

/// L'éditeur a choisi l'anonymat : n'ajouter aucun nom ici.
#[component]
pub fn Legal() -> impl IntoView {
    view! {
        <PageTitle text="Mentions légales" />
        <PageHeader title="Mentions légales" />
        <div class="wrap space-y-10">
            <Section title="Éditeur">
                <p>
                    "Ce site est un projet non commercial, édité au service des étudiants par une personne physique non professionnelle. Conformément à l'article 1-1, II de la loi n° 2004-575 du 21 juin 2004 pour la confiance dans l'économie numérique, l'éditeur a choisi de rester anonyme\u{a0}; ses coordonnées ont été communiquées à l'hébergeur."
                </p>
                <p>"Contact : " <ContactLink /></p>
            </Section>
            {is_demo()
                .then(|| {
                    view! {
                        <Section title="Hébergement">
                            <p>
                                "GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis."
                            </p>
                        </Section>
                    }
                })}
            <Section title="Contenu">
                <p>
                    "Les noms des associations leur appartiennent. Distrup est indépendant et ne les représente pas."
                </p>
            </Section>
        </div>
    }
}

#[component]
pub fn Help() -> impl IntoView {
    let questions = [
        (
            "Comment m'inscrire à une distribution ?",
            "Touchez le bouton d'inscription : la page de l'association s'ouvre. À votre retour, confirmez votre inscription pour la retrouver dans l'onglet Inscriptions.",
        ),
        (
            "Les horaires sont-ils à jour ?",
            "Chaque fiche indique la date de sa dernière vérification. Les horaires peuvent changer : appelez l'association avant de vous déplacer.",
        ),
        (
            "Comment corriger une erreur ?",
            "Ouvrez la fiche de l'association et touchez « Signaler une erreur ».",
        ),
        (
            "Ma ville n'apparaît pas, que faire ?",
            "Proposez une association de votre ville avec le bouton « Proposer ».",
        ),
        (
            "J'ai besoin d'aide rapidement, qui contacter ?",
            "Contactez le service social de votre Crous. Si vous êtes sans abri, appelez le 115 : c'est gratuit, jour et nuit.",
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

/// Pages secondaires, réunies pour alléger les autres écrans du téléphone.
#[component]
pub fn Settings() -> impl IntoView {
    let links = [
        ("/aide", "help", "Aide"),
        ("/signaler", "flag", "Signaler une erreur"),
        ("/confidentialite", "lock", "Confidentialité"),
        ("/mentions-legales", "file", "Mentions légales"),
        ("/a-propos", "info", "À propos"),
        ("/admin", "key", "Administration"),
    ];
    view! {
        <PageTitle text="Réglages" />
        <PageHeader title="Réglages" />
        <div class="wrap">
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
            text="Distrup fonctionne sans compte, sans publicité et sans mesure d'audience."
        />
        <div class="wrap space-y-10">
            <Section title="Qui est responsable ?">
                <p>"Distrup est responsable de vos données. Contact : " <ContactLink /></p>
            </Section>
            <Section title="Ce qui reste sur votre appareil">
                <p>
                    "Vos favoris, vos inscriptions et votre ville sont enregistrés dans votre navigateur, car le site en a besoin pour fonctionner. Nous n'y avons pas accès. Pour les supprimer, effacez les données du site dans votre navigateur."
                </p>
            </Section>
            <Section title="Propositions et signalements">
                {if is_demo() {
                    view! {
                        <p>
                            "Vous nous les envoyez par e-mail : nous recevons donc votre adresse. Une copie reste dans votre navigateur."
                        </p>
                    }
                } else {
                    view! {
                        <p>
                            "Votre e-mail est facultatif. Votre adresse IP sert à limiter les envois abusifs et n'est pas enregistrée."
                        </p>
                    }
                }}
                <p>
                    "Nous les utilisons uniquement pour vérifier et corriger l'annuaire, dans notre intérêt légitime à publier des informations exactes. Votre adresse e-mail est effacée au plus tard 90 jours après le traitement."
                </p>
            </Section>
            <Section title="Services extérieurs">
                {is_demo()
                    .then(|| {
                        view! {
                            <p>
                                "Le site est hébergé par GitHub, aux États-Unis, qui reçoit votre adresse IP."
                            </p>
                        }
                    })}
                <p>
                    "Les cartes viennent d'OpenStreetMap, qui reçoit aussi votre adresse IP. Les sites des associations et PayPal appliquent leurs propres règles."
                </p>
            </Section>
            <Section title="Vos droits">
                <p>
                    "Vous pouvez demander à consulter, corriger ou effacer vos données, en limiter l'utilisation ou vous y opposer. Écrivez à "
                    <ContactLink />
                </p>
                <p>
                    "Vous pouvez aussi adresser une réclamation à la "
                    <a class="link" href="https://www.cnil.fr/fr/plaintes" target="_blank" rel="noopener noreferrer">
                        "CNIL"
                    </a> "."
                </p>
            </Section>
            <p class="text-muted">"Mis à jour le 20 décembre 2026."</p>
        </div>
    }
}

#[component]
fn ContactLink() -> impl IntoView {
    view! {
        <a class="link break-all" href=format!("mailto:{CONTACT}")>
            {CONTACT}
        </a>
    }
}

/// Information exigée là où des données sont demandées.
#[component]
pub fn PrivacyLink() -> impl IntoView {
    view! {
        <p class="text-sm">
            <a class="link" href=url("/confidentialite")>
                "Comment vos données sont utilisées"
            </a>
        </p>
    }
}
