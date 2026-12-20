use super::{
    PageHeader,
    about::PrivacyLink,
    suggestions::{Confirmation, FinishByMail},
};
use crate::i18n::t;
use crate::{
    components::{
        Area, Errors, FormError, Honeypot, PageTitle, Select, TextField, loaded, set_error,
        set_errors, text_opt, url,
    },
    services::{
        directory::{self, all_associations},
        is_static, mail,
    },
};
use distrup_domain::ReportKind;
use distrup_shared::{AssociationQuery, Form, MAX_SUGGESTION_TEXT, ReportInput};
use leptos::{prelude::*, task::spawn_local};
use leptos_router::hooks::use_query_map;

#[component]
pub fn ReportPage() -> impl IntoView {
    let sent = RwSignal::new(None::<String>);
    let all = LocalResource::new(|| all_associations(AssociationQuery::default()));
    let chosen = use_query_map()
        .with_untracked(|query| query.get("association"))
        .unwrap_or_default();
    view! {
        <PageTitle text=t("Signaler une erreur") />
        <PageHeader title=t("Signaler une erreur") />
        <div class="wrap max-w-3xl">
            {move || {
                if let Some(link) = sent.get() {
                    return view! {
                        <Confirmation title=if is_static() { t("Plus qu'une étape") } else { t("Merci pour votre signalement") }>
                            {if is_static() {
                                view! { <FinishByMail link /> }.into_any()
                            } else {
                                view! {
                                    <p class="mx-auto mt-2 mb-6 max-w-md text-muted">
                                        {t("Nous allons vérifier.")}
                                    </p>
                                }
                                    .into_any()
                            }}
                            <a class="btn-quiet m-2" href=url("/associations")>
                                {t("Retour à l'annuaire")}
                            </a>
                        </Confirmation>
                    }
                        .into_any();
                }
                let chosen = chosen.clone();
                loaded(
                        all,
                        move |list| {
                            let mut options = vec![(String::new(), t("Choisir…").to_owned())];
                            options
                                .extend(
                                    list
                                        .into_iter()
                                        .map(|a| (a.slug, format!("{} ({})", a.name, a.city.name))),
                                );
                            view! { <ReportForm options chosen=chosen.clone() sent /> }
                        },
                    )
                    .into_any()
            }}
        </div>
    }
}

#[component]
fn ReportForm(
    options: Vec<(String, String)>,
    chosen: String,
    sent: RwSignal<Option<String>>,
) -> impl IntoView {
    let known = options.iter().any(|(slug, _)| *slug == chosen);
    let association = RwSignal::new(if known { chosen } else { String::new() });
    let kind = RwSignal::new(ReportKind::Schedule.to_string());
    let field = || RwSignal::new(String::new());
    let (message, email, nickname) = (field(), field(), field());
    let errors: Errors = RwSignal::default();
    let sending = RwSignal::new(false);

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if sending.get_untracked() {
            return;
        }
        let input = ReportInput {
            association: association.get_untracked(),
            kind: kind.get_untracked().parse().unwrap_or(ReportKind::Other),
            message: message.get_untracked(),
            contact_email: text_opt(email),
            nickname: text_opt(nickname),
        };
        let input = match input.checked() {
            Ok(input) => input,
            Err(fields) => return set_errors(errors, fields),
        };
        errors.update(|errors| errors.clear());
        sending.set(true);
        let link = mail::compose(
            &format!("Erreur signalée : {}", input.association),
            &[
                ("Fiche", Some(&input.association)),
                ("À corriger", Some(input.kind.label())),
                ("Précisions", Some(&input.message)),
            ],
        );
        spawn_local(async move {
            match directory::report(input).await {
                Ok(()) => {
                    if is_static() {
                        mail::open(&link);
                    }
                    sent.set(Some(link));
                }
                Err(error) => set_error(errors, error),
            }
            sending.set(false);
        });
    };

    let kinds: Vec<_> = ReportKind::ALL
        .iter()
        .map(|kind| (kind.to_string(), t(kind.label()).to_owned()))
        .collect();
    view! {
        <form class="card space-y-5 p-5 sm:p-8" novalidate on:submit=submit>
            <FormError errors />
            <Select name="association" label="Association" value=association errors options required=true />
            <Select
                name="kind"
                label="Que faut-il corriger ?"
                value=kind
                errors
                required=true
                options=kinds
            />
            <Area
                name="message"
                label="Précisions"
                value=message
                errors
                required=true
                max=MAX_SUGGESTION_TEXT
            />
            {(!is_static())
                .then(|| {
                    view! {
                        <TextField
                            name="contact_email"
                            label="Votre e-mail"
                            value=email
                            errors
                            kind="email"
                            autocomplete="email"
                        />
                    }
                })}
            <Honeypot value=nickname />
            <button type="submit" class="btn-primary w-full sm:w-auto" disabled=move || sending.get()>
                {move || if sending.get() { t("Envoi…") } else { t("Envoyer le signalement") }}
            </button>
            <PrivacyLink />
        </form>
    }
}
