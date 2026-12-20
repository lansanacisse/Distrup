use super::PageHeader;
use crate::i18n::t;
use crate::{
    components::{PageTitle, url},
    services::{is_static, mail::CONTACT},
};
use leptos::prelude::*;

#[component]
fn Section(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="prose-text">
            <h2 class="text-2xl text-ink">{t(title)}</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn About() -> impl IntoView {
    view! {
        <PageTitle text=t("À propos") />
        <PageHeader
            title=t("À propos")
            text=t("Distrup aide les étudiants à trouver les distributions alimentaires gratuites près de chez eux.")
        />
        <div class="wrap space-y-10">
            <Section title="Les associations">
                <p>
                    {t("Nous présentons uniquement des structures qui existent déjà et dont les distributions sont gratuites. Elles organisent elles-mêmes leurs distributions et leurs inscriptions. Distrup est indépendant et ne les représente pas.")}
                </p>
            </Section>
            <Section title="Les informations">
                <p>
                    {t("Elles viennent des associations et d'organismes publics. Chaque fiche indique la date de sa dernière vérification.")}
                </p>
            </Section>
        </div>
    }
}

/// L'éditeur a choisi l'anonymat : n'ajouter aucun nom ici.
#[component]
pub fn Legal() -> impl IntoView {
    view! {
        <PageTitle text=t("Mentions légales") />
        <PageHeader title=t("Mentions légales") />
        <div class="wrap space-y-10">
            <Section title="Éditeur">
                <p>
                    {t("Ce site est un projet non commercial, édité au service des étudiants par une personne physique non professionnelle. Conformément à l'article 1-1, II de la loi n° 2004-575 du 21 juin 2004 pour la confiance dans l'économie numérique, l'éditeur a choisi de rester anonyme\u{a0}; ses coordonnées ont été communiquées à l'hébergeur.")}
                </p>
                <p>{t("Contact : ")} <ContactLink /></p>
            </Section>
            {is_static()
                .then(|| {
                    view! {
                        <Section title="Hébergement">
                            <p>
                                {t("GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis.")}
                            </p>
                        </Section>
                    }
                })}
            <Section title="Contenu">
                <p>
                    {t("Les noms et les logos des associations leur appartiennent et servent seulement à les identifier. Distrup est indépendant et ne les représente pas. Une association peut demander le retrait de son logo par e-mail.")}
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
        <PageTitle text=t("Aide et FAQ") />
        <PageHeader title=t("Aide et FAQ") />
        <div class="wrap">
            <div class="max-w-3xl divide-y divide-line border-y border-line">
                {questions
                    .into_iter()
                    .map(|(question, answer)| {
                        view! {
                            <details class="group py-4">
                                <summary class="flex cursor-pointer items-center justify-between gap-4 text-lg font-semibold">
                                    {t(question)}
                                    <span class="text-2xl text-ink group-open:rotate-45" aria-hidden="true">
                                        "+"
                                    </span>
                                </summary>
                                <p class="mt-2 max-w-2xl text-muted">{t(answer)}</p>
                            </details>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn Privacy() -> impl IntoView {
    view! {
        <PageTitle text=t("Confidentialité") />
        <PageHeader
            title=t("Confidentialité")
            text=t("Distrup fonctionne sans compte, sans publicité et sans mesure d'audience.")
        />
        <div class="wrap space-y-10">
            <Section title="Qui est responsable ?">
                <p>{t("Distrup est responsable de vos données. Contact : ")} <ContactLink /></p>
            </Section>
            <Section title="Ce qui reste sur votre appareil">
                <p>
                    {t("Vos favoris, vos inscriptions, votre ville et vos préférences sont enregistrés dans votre navigateur, car le site en a besoin pour fonctionner. Nous n'y avons pas accès. Pour les effacer, supprimez les données du site dans votre navigateur.")}
                </p>
            </Section>
            <Section title="Propositions et signalements">
                {if is_static() {
                    view! {
                        <p>
                            {t("Vous nous les envoyez par e-mail : nous recevons donc votre adresse. Une copie reste dans votre navigateur.")}
                        </p>
                    }
                } else {
                    view! {
                        <p>
                            {t("Votre e-mail est facultatif. Votre adresse IP sert à limiter les envois abusifs et n'est pas enregistrée.")}
                        </p>
                    }
                }}
                <p>
                    {t("Nous les utilisons uniquement pour vérifier et corriger l'annuaire, dans notre intérêt légitime à publier des informations exactes. Votre adresse e-mail est effacée au plus tard 90 jours après le traitement.")}
                </p>
            </Section>
            <Section title="Services extérieurs">
                {is_static()
                    .then(|| {
                        view! {
                            <p>
                                {t("Le site est hébergé par GitHub, aux États-Unis, qui reçoit votre adresse IP.")}
                            </p>
                            <p>
                                {t("L'annuaire est hébergé par Supabase, en Allemagne, qui reçoit aussi votre adresse IP.")}
                            </p>
                        }
                    })}
                <p>
                    {t("Les cartes viennent d'OpenStreetMap, qui reçoit aussi votre adresse IP. Les sites des associations et Ko-fi appliquent leurs propres règles.")}
                </p>
            </Section>
            <Section title="Vos droits">
                <p>
                    {t("Vous pouvez demander à consulter, corriger ou effacer vos données, en limiter l'utilisation ou vous y opposer. Écrivez à ")}
                    <ContactLink />
                </p>
                <p>
                    {t("Vous pouvez aussi adresser une réclamation à la ")}
                    <a class="link" href="https://www.cnil.fr/fr/plaintes" target="_blank" rel="noopener noreferrer">
                        {t("CNIL")}
                    </a> "."
                </p>
            </Section>
            <p class="text-muted">{t("Mis à jour le 20 décembre 2026.")}</p>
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
                {t("Comment vos données sont utilisées")}
            </a>
        </p>
    }
}
