use super::url;
use crate::services::{
    registrations::{Registration, Registrations},
    time,
};
use distrup_domain::validation::is_web_url;
use distrup_shared::{Association, Distribution, Slot};
use leptos::prelude::*;

/// Ouvre la page d'inscription de l'association, puis demande au retour si
/// l'inscription est faite. Rien si la distribution n'en demande pas.
#[component]
pub fn Register(association: Association, distribution: Distribution) -> impl IntoView {
    let registrations = Registrations::expect();
    let name = format!("{}, {}", distribution.title, association.name);
    let link = distribution
        .registration_url
        .filter(|link| is_web_url(link));
    // Sans formulaire en ligne, le lien est la page générale de l'association.
    let action = if link == association.website {
        "Comment s'inscrire"
    } else {
        "M'inscrire"
    };
    let registration = StoredValue::new(Registration {
        association: association.id,
        distribution: distribution.title,
    });
    let confirmed = Memo::new(move |_| registration.with_value(|r| registrations.is_confirmed(r)));
    let pending = Memo::new(move |_| registration.with_value(|r| registrations.is_pending(r)));
    let answer = move |done| registration.with_value(|r| registrations.answer(r, done));
    view! {
        <div class="grid justify-items-start gap-3 lg:max-w-56">
            {move || {
                if confirmed.get() {
                    return view! {
                        <p role="status" class="font-medium">
                            "Inscription faite"
                        </p>
                        <button
                            type="button"
                            class="btn-quiet"
                            aria-label=format!("Retirer de mes inscriptions : {name}")
                            on:click=move |_| registration.with_value(|r| registrations.remove(r))
                        >
                            "Retirer"
                        </button>
                    }
                        .into_any();
                }
                link.clone()
                    .map(|link| {
                        view! {
                            <a
                                class="btn-primary"
                                href=link
                                target="_blank"
                                rel="noopener noreferrer"
                                aria-label=format!("{action} : {name} (nouvel onglet)")
                                on:click=move |_| registration.with_value(|r| registrations.start(r))
                            >
                                {action}
                            </a>
                        }
                    })
                    .into_any()
            }}
            <div role="status" class="empty:hidden">
                {move || {
                    (pending.get() && !confirmed.get())
                        .then(|| {
                            view! {
                                <p class="font-medium">"Votre inscription est faite ?"</p>
                                <div class="mt-2 flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        class="btn-primary"
                                        on:click=move |_| answer(true)
                                    >
                                        "Oui"
                                    </button>
                                    <button
                                        type="button"
                                        class="btn-quiet"
                                        on:click=move |_| answer(false)
                                    >
                                        "Pas encore"
                                    </button>
                                </div>
                            }
                        })
                }}
            </div>
        </div>
    }
}

/// Une distribution et sa prochaine date, si elle est connue.
#[component]
pub fn DistributionRow(
    association: Association,
    distribution: Distribution,
    next: Option<Slot>,
) -> impl IntoView {
    // Sans date certaine, le rythme annoncé prend sa place.
    let (when, schedule) = match next {
        Some(slot) if slot.is_open(time::local_now()) => (
            Some("Ouvert maintenant".to_owned()),
            distribution.schedule.clone(),
        ),
        Some(slot) => (
            Some(time::day_label(slot.date)),
            distribution.schedule.clone(),
        ),
        None => (
            distribution
                .schedule
                .clone()
                .or_else(|| distribution.frequency.map(|f| f.label().to_owned())),
            None,
        ),
    };
    let address = association.full_address();
    let href = url(&format!("/associations/{}", association.slug));
    view! {
        <li class="grid items-center gap-x-10 gap-y-3 border-b border-plum/20 py-5 last:border-0 lg:grid-cols-[14rem_1fr_auto]">
            <p class="text-lg font-medium md:text-2xl">{when}</p>
            <div class="max-lg:-mt-2">
                <h3 class="text-xl md:text-2xl">
                    <a class="underline-offset-4 hover:underline" href=href>
                        {association.name.clone()}
                    </a>
                </h3>
                <p class="font-medium">{distribution.title.clone()}</p>
                <p>{address}</p>
                {schedule.map(|text| view! { <p>{text}</p> })}
                {distribution
                    .access_conditions
                    .clone()
                    .map(|text| view! { <p class="mt-1">{text}</p> })}
            </div>
            <Register association distribution />
        </li>
    }
}
