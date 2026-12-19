use super::{PageHeader, about::CONTACT};
use crate::{
    components::{
        Area, Errors, FormError, Honeypot, Icon, PageTitle, TextField, set_error, set_errors,
        text_opt,
    },
    services::{directory, is_demo, local, time},
};
use distrup_shared::{
    Form, MAX_ADDRESS, MAX_CITY, MAX_NAME, MAX_SCHEDULE, MAX_SUGGESTION_TEXT, Suggestion,
    SuggestionInput,
};
use leptos::{prelude::*, task::spawn_local};

#[component]
pub fn Suggest() -> impl IntoView {
    let sent = RwSignal::new(None::<String>);
    view! {
        <PageTitle text="Proposer une association" />
        <PageHeader
            title="Proposer une association"
            text="Une structure existante, dont les distributions alimentaires sont gratuites. Chaque proposition est vérifiée par un administrateur avant d'apparaître dans l'annuaire."
        />
        <div class="wrap max-w-3xl">
            {move || match sent.get() {
                Some(name) => view! { <Thanks name on_again=move || sent.set(None) /> }.into_any(),
                None => view! { <SuggestForm sent /> }.into_any(),
            }}
            {is_demo().then(|| view! { <LocalSuggestions sent /> })}
        </div>
    }
}

/// Dit clairement où part l'envoi, pour ne pas laisser croire qu'une
/// version sans serveur transmet quoi que ce soit.
#[component]
pub fn DemoNotice() -> impl IntoView {
    is_demo().then(|| {
        view! {
            <p class="rounded-lg bg-mirabelle px-4 py-3 text-plum">
                <strong>"Envoi pas encore actif. "</strong>
                "Votre envoi reste dans ce navigateur : personne ne le reçoit. Pour nous prévenir, écrivez à "
                <a class="underline" href=format!("mailto:{CONTACT}")>{CONTACT}</a> "."
            </p>
        }
    })
}

#[component]
pub fn Confirmation(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <div role="status" class="card p-8 text-center">
            <span class="mx-auto grid size-14 place-items-center rounded-full bg-mist text-plum">
                <Icon name="check" class="size-7" />
            </span>
            <h2 class="mt-4 text-2xl">{title}</h2>
            {children()}
        </div>
    }
}

#[component]
fn Thanks(name: String, on_again: impl Fn() + Send + 'static) -> impl IntoView {
    view! {
        <Confirmation title="Merci pour votre proposition">
            <p class="mx-auto mt-2 mb-6 max-w-md text-muted">
                {if is_demo() {
                    format!(
                        "« {name} » est enregistrée dans ce navigateur, pour essai. Vous pouvez la retrouver dans l'aperçu de l'administration.",
                    )
                } else {
                    format!("« {name} » sera vérifiée avant d'être publiée.")
                }}
            </p>
            <button type="button" class="btn-primary" on:click=move |_| on_again()>
                "Proposer une autre association"
            </button>
        </Confirmation>
    }
}

#[component]
fn SuggestForm(sent: RwSignal<Option<String>>) -> impl IntoView {
    let field = || RwSignal::new(String::new());
    let (name, city, address, schedule) = (field(), field(), field(), field());
    let (description, website, email) = (field(), field(), field());
    let (source, nickname) = (field(), field());
    let errors: Errors = RwSignal::default();
    let sending = RwSignal::new(false);
    let cities = LocalResource::new(directory::cities);

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if sending.get_untracked() {
            return;
        }
        let input = SuggestionInput {
            name: name.get_untracked(),
            city: city.get_untracked(),
            address: text_opt(address),
            schedule: text_opt(schedule),
            description: text_opt(description),
            website: text_opt(website),
            contact_email: text_opt(email),
            source_url: source.get_untracked(),
            nickname: text_opt(nickname),
        };
        let input = match input.checked() {
            Ok(input) => input,
            Err(fields) => return set_errors(errors, fields),
        };
        errors.update(|errors| errors.clear());
        sending.set(true);
        spawn_local(async move {
            let title = input.name.clone();
            match directory::suggest(input).await {
                Ok(()) => sent.set(Some(title)),
                Err(error) => set_error(errors, error),
            }
            sending.set(false);
        });
    };

    view! {
        <form class="card space-y-5 p-5 sm:p-8" novalidate on:submit=submit>
            <DemoNotice />
            <FormError errors />
            <TextField name="name" label="Nom de l'association" value=name errors required=true max=MAX_NAME />
            <TextField name="city" label="Ville" value=city errors required=true max=MAX_CITY list="villes" />
            <datalist id="villes">
                {move || {
                    cities
                        .get()
                        .and_then(Result::ok)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|city| view! { <option value=city.name></option> })
                        .collect_view()
                }}
            </datalist>
            <TextField
                name="source_url"
                label="Lien pour vérifier"
                value=source
                errors
                required=true
                kind="url"
                hint="Site, page Instagram, article ou affiche en ligne qui confirme ces informations."
                placeholder="https://"
            />
            <TextField name="address" label="Adresse" value=address errors max=MAX_ADDRESS />
            <TextField
                name="schedule"
                label="Horaires"
                value=schedule
                errors
                max=MAX_SCHEDULE
                placeholder="Mercredi, 14h - 17h"
            />
            <Area
                name="description"
                label="Description"
                value=description
                errors
                max=MAX_SUGGESTION_TEXT
                hint="Type d'aide, public, conditions d'accès…"
            />
            <TextField name="website" label="Site internet" value=website errors kind="url" placeholder="https://" />
            <TextField
                name="contact_email"
                label="Votre e-mail"
                value=email
                errors
                kind="email"
                autocomplete="email"
                hint="Uniquement si vous acceptez qu'on vous recontacte. Effacé 90 jours après le traitement."
            />
            <Honeypot value=nickname />
            <button type="submit" class="btn-primary w-full sm:w-auto" disabled=move || sending.get()>
                {move || if sending.get() { "Envoi…" } else { "Envoyer la proposition" }}
            </button>
        </form>
    }
}

/// Propositions faites pendant la démonstration, effaçables par le visiteur.
#[component]
fn LocalSuggestions(sent: RwSignal<Option<String>>) -> impl IntoView {
    let list = RwSignal::new(local::suggestions());
    Effect::new(move || {
        sent.track();
        list.set(local::suggestions());
    });
    let remove = move |id| {
        list.update(|list| list.retain(|s: &Suggestion| s.id != id));
        list.with_untracked(|list| local::save_suggestions(list));
    };
    view! {
        <Show when=move || !list.get().is_empty()>
            <section class="mt-10" aria-labelledby="locales">
                <h2 id="locales" class="text-2xl">
                    "Vos propositions d'essai"
                </h2>
                <ul class="mt-4 space-y-2">
                    <For each=move || list.get() key=|s| s.id let:suggestion>
                        <li class="card flex items-center justify-between gap-4 px-5 py-3">
                            <span>
                                <span class="font-semibold">{suggestion.name.clone()}</span>
                                <span class="text-muted">
                                    {format!(
                                        ", {}, {}",
                                        suggestion.city_name,
                                        time::date_label(suggestion.created_at),
                                    )}
                                </span>
                            </span>
                            <button
                                type="button"
                                class="link min-h-11"
                                aria-label=format!("Effacer {}", suggestion.name)
                                on:click=move |_| remove(suggestion.id)
                            >
                                "Effacer"
                            </button>
                        </li>
                    </For>
                </ul>
            </section>
        </Show>
    }
}
