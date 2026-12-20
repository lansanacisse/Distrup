//! Champs de formulaire accessibles : libellé, aide et erreur reliés.

use crate::i18n::{data, t};
use distrup_shared::ApiError;
use leptos::prelude::*;
use std::collections::BTreeMap;

/// Erreurs d'un formulaire, par champ. La clé vide est l'erreur générale.
pub type Errors = RwSignal<BTreeMap<String, String>>;

pub fn set_errors(errors: Errors, fields: BTreeMap<String, String>) {
    errors.set(fields);
}

pub fn set_error(errors: Errors, error: ApiError) {
    let mut fields = error.fields;
    fields.insert(String::new(), error.message);
    errors.set(fields);
}

pub fn text_opt(value: RwSignal<String>) -> Option<String> {
    Some(value.get_untracked()).filter(|text| !text.trim().is_empty())
}

/// Efface l'erreur d'un champ dès que sa valeur change.
pub fn clear_on_change(value: RwSignal<String>, errors: Errors, name: String) {
    Effect::new(move |seen: Option<()>| {
        value.track();
        if seen.is_some() && errors.with_untracked(|errors| errors.contains_key(&name)) {
            errors.update(|errors| {
                errors.remove(&name);
                // Le résumé n'a plus lieu d'être quand tout est corrigé.
                if errors.keys().all(String::is_empty) {
                    errors.clear();
                }
            });
        }
    });
}

/// Résumé affiché en tête du formulaire et annoncé aux lecteurs d'écran.
#[component]
pub fn FormError(errors: Errors) -> impl IntoView {
    view! {
        <div role="alert">
            {move || {
                errors
                    .with(|errors| {
                        (!errors.is_empty())
                            .then(|| {
                                errors
                                    .get("")
                                    .cloned()
                                    .unwrap_or_else(|| "Certains champs sont à corriger.".to_owned())
                            })
                    })
                    .map(|message| {
                        view! {
                            <p class="rounded-lg bg-mirabelle px-4 py-3 font-medium text-plum">
                                {data(&message)}
                            </p>
                        }
                    })
            }}
        </div>
    }
}

#[component]
fn Wrapper(
    #[prop(into)] name: String,
    label: &'static str,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] hint: Option<String>,
    errors: Errors,
    children: Children,
) -> impl IntoView {
    let key = name.clone();
    let error = move || errors.with(|errors| errors.get(&key).map(|text| data(text)));
    let id = name.clone();
    view! {
        <div>
            <label for=name class="mb-1.5 block font-semibold">
                {t(label)}
                {(!required)
                    .then(|| view! { <span class="font-normal text-muted">{t(" (facultatif)")}</span> })}
            </label>
            {hint.filter(|hint| !hint.is_empty()).map(|hint| view! { <p class="mb-1.5 text-sm text-muted">{hint}</p> })}
            {children()}
            <p id=format!("{id}-erreur") class="mt-1.5 text-sm font-medium text-ink empty:hidden">
                {error}
            </p>
        </div>
    }
}

#[component]
pub fn TextField(
    #[prop(into)] name: String,
    label: &'static str,
    value: RwSignal<String>,
    errors: Errors,
    #[prop(default = "text")] kind: &'static str,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional)] placeholder: &'static str,
    #[prop(optional)] max: Option<u64>,
    /// Identifiant d'une `datalist`.
    #[prop(optional)]
    list: Option<&'static str>,
    #[prop(default = "off")] autocomplete: &'static str,
) -> impl IntoView {
    clear_on_change(value, errors, name.clone());
    let key = name.clone();
    let invalid = move || errors.with(|errors| errors.contains_key(&key));
    let id = name.clone();
    view! {
        <Wrapper name=name.clone() label required hint=hint.unwrap_or_default() errors>
            <input
                class="input"
                id=id.clone()
                name=id.clone()
                type=kind
                step=(kind == "number").then_some("any")
                list=list
                placeholder=placeholder
                maxlength=max
                autocomplete=autocomplete
                aria-required=required.to_string()
                aria-invalid=move || invalid().to_string()
                aria-describedby=format!("{id}-erreur")
                bind:value=value
            />
        </Wrapper>
    }
}

#[component]
pub fn Area(
    #[prop(into)] name: String,
    label: &'static str,
    value: RwSignal<String>,
    errors: Errors,
    max: u64,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] hint: Option<String>,
) -> impl IntoView {
    clear_on_change(value, errors, name.clone());
    let key = name.clone();
    let invalid = move || errors.with(|errors| errors.contains_key(&key));
    let id = name.clone();
    view! {
        <Wrapper name=name.clone() label required hint=hint.unwrap_or_default() errors>
            <textarea
                class="input"
                id=id.clone()
                name=id.clone()
                rows="4"
                maxlength=max
                aria-required=required.to_string()
                aria-invalid=move || invalid().to_string()
                aria-describedby=format!("{id}-erreur")
                prop:value=move || value.get()
                on:input:target=move |ev| value.set(ev.target().value())
            ></textarea>
        </Wrapper>
    }
}

/// Liste déroulante. `options` contient des couples (valeur, libellé).
#[component]
pub fn Select(
    #[prop(into)] name: String,
    label: &'static str,
    value: RwSignal<String>,
    errors: Errors,
    #[prop(into)] options: Vec<(String, String)>,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] hint: Option<String>,
) -> impl IntoView {
    clear_on_change(value, errors, name.clone());
    let key = name.clone();
    let invalid = move || errors.with(|errors| errors.contains_key(&key));
    let id = name.clone();
    view! {
        <Wrapper name=name.clone() label required hint=hint.unwrap_or_default() errors>
            <select
                class="input"
                id=id.clone()
                name=id.clone()
                aria-invalid=move || invalid().to_string()
                aria-describedby=format!("{id}-erreur")
                on:change:target=move |ev| value.set(ev.target().value())
            >
                {options
                    .into_iter()
                    .map(|(option, text)| {
                        let this = option.clone();
                        view! {
                            <option value=option selected=move || value.get() == this>
                                {text}
                            </option>
                        }
                    })
                    .collect_view()}
            </select>
        </Wrapper>
    }
}

/// Champ piège : hors de l'écran et ignoré des lecteurs d'écran, seul un
/// robot le remplit. Le serveur écarte alors l'envoi.
#[component]
pub fn Honeypot(value: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="absolute -start-[9999px]" aria-hidden="true">
            <label>
                {t("Ne pas remplir")}
                <input type="text" name="nickname" tabindex="-1" autocomplete="off" bind:value=value />
            </label>
        </div>
    }
}
