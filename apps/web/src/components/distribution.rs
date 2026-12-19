use super::url;
use crate::services::{
    registrations::{Registration, Registrations},
    time,
};
use chrono::NaiveDate;
use distrup_shared::{Association, Distribution};
use leptos::prelude::*;

#[component]
pub fn RegisterButton(registration: Registration, #[prop(into)] title: String) -> impl IntoView {
    let registrations = Registrations::expect();
    let registration = StoredValue::new(registration);
    let active = move || registration.with_value(|r| registrations.contains(r));
    view! {
        <div>
        <button
            type="button"
            class="btn shrink-0 border border-plum bg-plum text-white hover:bg-plum/85 aria-pressed:bg-white aria-pressed:text-plum"
            aria-label=move || {
                let action = if active() { "Annuler mon inscription" } else { "M'inscrire" };
                format!("{action} : {title}")
            }
            aria-pressed=move || active().to_string()
            on:click=move |_| registration.with_value(|r| registrations.toggle(r))
        >
            {move || if active() { "Annuler mon inscription" } else { "M'inscrire" }}
        </button>
        <p role="status" class="mt-2 max-w-60 text-sm empty:hidden">
            {move || active().then_some("Noté sur cet appareil. L'association n'est pas prévenue.")}
        </p>
        </div>
    }
}

/// Une distribution à une date donnée, avec son bouton d'inscription.
#[component]
pub fn DistributionRow(
    association: Association,
    distribution: Distribution,
    date: Option<NaiveDate>,
    #[prop(optional)] open_now: bool,
) -> impl IntoView {
    let registration = Registration {
        association: association.id,
        distribution: distribution.title.clone(),
        date,
    };
    let when = match date {
        _ if open_now => "Ouvert maintenant".to_owned(),
        Some(date) => time::day_label(date),
        None => "Date à confirmer".to_owned(),
    };
    let address = association.full_address();
    let button = format!("{}, {}", distribution.title, association.name);
    view! {
        <li class="grid items-center gap-x-10 gap-y-3 border-b border-plum/20 py-5 last:border-0 lg:grid-cols-[14rem_1fr_auto]">
            <p class="text-lg font-medium md:text-2xl">{when}</p>
            <div class="max-lg:-mt-2">
                <h3 class="text-xl md:text-2xl">
                    <a
                        class="underline-offset-4 hover:underline"
                        href=url(&format!("/associations/{}", association.slug))
                    >
                        {association.name}
                    </a>
                </h3>
                <p class="font-medium">{distribution.title}</p>
                <p>{address}</p>
                {distribution.schedule.map(|text| view! { <p>{text}</p> })}
                {distribution.access_conditions.map(|text| view! { <p class="mt-1">{text}</p> })}
            </div>
            <div>
                <RegisterButton registration title=button />
            </div>
        </li>
    }
}
