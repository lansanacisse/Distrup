use super::{AssociationImage, url};
use crate::i18n::{data, fill, t};
use crate::services::{
    registrations::{Registration, Registrations},
    time,
};
use chrono::NaiveDateTime;
use distrup_domain::validation::is_web_url;
use distrup_shared::{Association, Distribution, Slot};
use leptos::prelude::*;

/// Le moyen le plus direct de joindre l'association : e-mail, téléphone, puis site.
fn contact_link(association: &Association) -> Option<String> {
    let email = association.email.as_ref().map(|e| format!("mailto:{e}"));
    let phone = association.phone.as_ref().map(|p| {
        let dial: String = p
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        format!("tel:{dial}")
    });
    let website = association.website.clone().filter(|w| is_web_url(w));
    email.or(phone).or(website)
}

/// Ouvre la page d'inscription de l'association, puis demande au retour si
/// l'inscription est faite. Sans inscription, propose de contacter l'association.
#[component]
pub fn Register(association: Association, distribution: Distribution) -> impl IntoView {
    let registrations = Registrations::expect();
    let name = format!("{}, {}", data(&distribution.title), association.name);
    let link = distribution
        .registration_url
        .filter(|link| is_web_url(link));
    let action = t("M'inscrire");
    let contact = link
        .is_none()
        .then(|| contact_link(&association))
        .flatten()
        .map(|href| {
            let action = t("Contacter");
            let (label, target) = if is_web_url(&href) {
                let label = fill("{} : {} (nouvel onglet)", &[action, &association.name]);
                (label, Some("_blank"))
            } else {
                (format!("{action} : {}", association.name), None)
            };
            view! {
                <a class="btn-primary" href=href target=target rel="noopener noreferrer" aria-label=label>
                    {action}
                </a>
            }
        });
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
                            {t("Inscription faite")}
                        </p>
                        <button
                            type="button"
                            class="btn-quiet"
                            aria-label=fill("Retirer de mes inscriptions : {}", &[&name])
                            on:click=move |_| registration.with_value(|r| registrations.remove(r))
                        >
                            {t("Retirer")}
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
                                aria-label=fill("{} : {} (nouvel onglet)", &[action, &name])
                                on:click=move |_| registration.with_value(|r| registrations.start(r))
                            >
                                {action}
                            </a>
                        }
                    })
                    .into_any()
            }}
            {contact}
            <div role="status" class="empty:hidden">
                {move || {
                    (pending.get() && !confirmed.get())
                        .then(|| {
                            view! {
                                <p class="font-medium">{t("Votre inscription est faite ?")}</p>
                                <div class="mt-2 flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        class="btn-primary"
                                        on:click=move |_| answer(true)
                                    >
                                        {t("Oui")}
                                    </button>
                                    <button
                                        type="button"
                                        class="btn-quiet"
                                        on:click=move |_| answer(false)
                                    >
                                        {t("Pas encore")}
                                    </button>
                                </div>
                            }
                        })
                }}
            </div>
        </div>
    }
}

/// « Demain, 9h - 12h ». Sans date certaine, le rythme annoncé.
pub fn when_label(
    association: &Association,
    distribution: &Distribution,
    next: Option<&Slot>,
    now: NaiveDateTime,
) -> Option<String> {
    let Some(slot) = next else {
        return distribution
            .schedule
            .as_deref()
            .map(data)
            .or_else(|| distribution.frequency.map(|f| t(f.label()).to_owned()));
    };
    let day = if slot.is_open(now) {
        t("Ouvert maintenant").to_owned()
    } else {
        time::day_label(slot.date)
    };
    Some(format!("{day}, {}", association.day_hours(slot, now)))
}

/// L'essentiel, pour l'accueil : qui, quand, à quelles conditions, et
/// l'inscription. Les adresses, parfois multiples, sont sur la fiche.
#[component]
pub fn DistributionSummary(
    association: Association,
    distribution: Distribution,
    when: Option<String>,
) -> impl IntoView {
    let href = url(&format!("/associations/{}", association.slug));
    view! {
        <li class="grid items-center gap-x-10 gap-y-3 py-5 lg:grid-cols-[1fr_auto]">
            <div class="flex items-start gap-4 md:items-center md:gap-6">
                <AssociationImage association=association.clone() class="w-16 md:w-24" />
                <div class="min-w-0">
                    <h3 class="text-xl md:text-2xl">
                        <a href=href>{association.name.clone()}</a>
                    </h3>
                    {when.map(|when| view! { <p class="mt-1 text-lg font-semibold">{when}</p> })}
                    {distribution
                        .access_conditions
                        .clone()
                        .map(|text| view! { <p class="mt-1">{data(&text)}</p> })}
                </div>
            </div>
            <div class="ps-20 empty:hidden md:ps-30 lg:ps-0">
                <Register association distribution />
            </div>
        </li>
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
            Some(t("Ouvert maintenant").to_owned()),
            distribution.schedule.as_deref().map(data),
        ),
        Some(slot) => (
            Some(time::day_label(slot.date)),
            distribution.schedule.as_deref().map(data),
        ),
        None => (
            distribution
                .schedule
                .as_deref()
                .map(data)
                .or_else(|| distribution.frequency.map(|f| t(f.label()).to_owned())),
            None,
        ),
    };
    let address = association.full_address();
    let href = url(&format!("/associations/{}", association.slug));
    view! {
        <li class="grid items-center gap-x-10 gap-y-3 py-5 lg:grid-cols-[14rem_1fr_auto]">
            <p class="text-lg font-medium md:text-2xl">{when}</p>
            <div class="flex items-start gap-4 max-lg:-mt-2 md:gap-6">
                <AssociationImage association=association.clone() class="w-16 md:w-24" />
                <div class="min-w-0">
                <h3 class="text-xl md:text-2xl">
                    <a href=href>
                        {association.name.clone()}
                    </a>
                </h3>
                <p class="font-medium">{data(&distribution.title)}</p>
                <p><bdi>{address}</bdi></p>
                {schedule.map(|text| view! { <p>{text}</p> })}
                {distribution
                    .access_conditions
                    .clone()
                    .map(|text| view! { <p class="mt-1">{data(&text)}</p> })}
                </div>
            </div>
            <Register association distribution />
        </li>
    }
}
