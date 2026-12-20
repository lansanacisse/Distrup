//! Création et modification d'une fiche, avec ses distributions et horaires.

use super::{
    Heading,
    drafts::{DistributionDraft, HourDraft, number, optional, parse_number, text},
    run,
};
use crate::{
    components::{
        Area, Errors, FormError, Icon, Select, TextField, clear_on_change, loaded, set_errors,
        text_opt, url,
    },
    layouts::Notice,
    services::{admin, directory, leave::set_unsaved, not_found},
};
use distrup_domain::{AssociationStatus, DistributionKind, Frequency};
use distrup_shared::{
    AssociationInput, Category, City, Form, MAX_ADDRESS, MAX_DESCRIPTION, MAX_NAME, MAX_SCHEDULE,
    weekday_label,
};
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};
use std::collections::BTreeMap;
use uuid::Uuid;
use wasm_bindgen::JsCast;

#[component]
pub fn New() -> impl IntoView {
    let options = LocalResource::new(|| async {
        Ok((admin::cities().await?, directory::categories().await?))
    });
    view! {
        <Back />
        <Heading title="Nouvelle association" />
        {loaded(
            options,
            |(cities, categories)| {
                // L'identifiant nul oblige à choisir une ville.
                let input = AssociationInput::empty(Uuid::nil());
                view! { <Editor id=None input cities categories /> }
            },
        )}
    }
}

#[component]
pub fn Edit() -> impl IntoView {
    let params = use_params_map();
    let data = LocalResource::new(move || {
        let id = params
            .with(|p| p.get("id").unwrap_or_default())
            .parse::<Uuid>();
        async move {
            let association = admin::association(id.map_err(|_| not_found())?).await?;
            let cities = admin::cities().await?;
            Ok((association, cities, directory::categories().await?))
        }
    });
    loaded(data, |(association, cities, categories)| {
        let input = AssociationInput::from(&association);
        let public = association
            .status
            .is_public()
            .then(|| url(&format!("/associations/{}", association.slug)));
        view! {
            <Back />
            <Heading title="Modifier l'association">
                {public
                    .map(|href| {
                        view! {
                            <a class="link" href=href>
                                "Voir la fiche publique"
                            </a>
                        }
                    })}
            </Heading>
            <Editor id=Some(association.id) input cities categories />
        }
    })
}

/// Retour à la liste, sur téléphone : les onglets sont masqués.
#[component]
fn Back() -> impl IntoView {
    view! {
        <a
            href=url("/admin/associations")
            class="-ms-1 mb-2 inline-flex min-h-11 items-center gap-1 font-medium lg:hidden"
        >
            <Icon name="back" />
            "Associations"
        </a>
    }
}

/// Rubrique de la fiche. Sur téléphone elle se déplie, et s'ouvre d'elle-même
/// si l'un de ses champs est à corriger ; sur ordinateur elle est toujours
/// visible. `fields` : débuts des noms de ses champs.
#[component]
fn Group(
    title: &'static str,
    #[prop(into)] summary: Signal<String>,
    errors: Errors,
    fields: &'static [&'static str],
    #[prop(optional)] open: bool,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(open);
    Effect::new(move || {
        let wrong = errors.with(|errors| {
            errors
                .keys()
                .any(|key| fields.iter().any(|field| key.starts_with(field)))
        });
        if wrong {
            open.set(true);
        }
    });
    let closed = move || !open.get();
    view! {
        <fieldset class="min-w-0 lg:pt-4">
            <legend class="float-left w-full text-xl font-bold lg:mb-4">
                <span class="max-lg:hidden">{title}</span>
                <button
                    type="button"
                    class="flex min-h-16 w-full items-center gap-4 text-start lg:hidden"
                    aria-expanded=move || open.get().to_string()
                    on:click=move |_| open.update(|open| *open = !*open)
                >
                    <span class="min-w-0 grow">
                        <span class="block text-lg">{title}</span>
                        <span class="block truncate text-base font-normal text-muted">
                            {move || closed().then(|| summary.get())}
                        </span>
                    </span>
                    <span class="transition-transform" class=("rotate-180", move || open.get())>
                        <Icon name="chevron" />
                    </span>
                </button>
            </legend>
            <div
                class="clear-both grid gap-5 max-lg:pt-2 max-lg:pb-6 sm:grid-cols-2"
                class=("max-lg:hidden", closed)
            >
                {children()}
            </div>
        </fieldset>
    }
}

#[component]
fn AddButton(label: &'static str, on_add: impl Fn() + 'static) -> impl IntoView {
    view! {
        <button type="button" class="btn-quiet" on:click=move |_| on_add()>
            {label}
        </button>
    }
}

#[component]
fn Editor(
    id: Option<Uuid>,
    input: AssociationInput,
    cities: Vec<City>,
    categories: Vec<Category>,
) -> impl IntoView {
    let errors: Errors = RwSignal::default();
    let refresh = expect_context();
    let notice: Notice = expect_context();
    let navigate = use_navigate();
    let back = Callback::new(move |()| navigate("/admin/associations", Default::default()));

    let is_demo = input.is_demo;
    let archived = input.status == AssociationStatus::Archived;
    let name = text(input.name);
    let slug = optional(input.slug);
    let city = optional((!input.city_id.is_nil()).then(|| input.city_id.to_string()));
    let status = text(input.status.as_str());
    let description = optional(input.description);
    let address = optional(input.address);
    let postal_code = optional(input.postal_code);
    let (latitude, longitude) = (number(input.latitude), number(input.longitude));
    let (phone, email) = (optional(input.phone), optional(input.email));
    let (website, logo_url) = (optional(input.website), optional(input.logo_url));
    let mark_verified = RwSignal::new(false);
    let chosen = RwSignal::new(input.category_ids);

    let keys = StoredValue::new(0_usize);
    let next_key = move || {
        keys.update_value(|key| *key += 1);
        keys.get_value()
    };
    let distributions: Vec<_> = input
        .distributions
        .into_iter()
        .map(|d| DistributionDraft::new(next_key(), d))
        .collect();
    let distributions = RwSignal::new(distributions);
    let hours: Vec<_> = input
        .opening_hours
        .iter()
        .map(|hour| HourDraft::new(next_key(), hour))
        .collect();
    let hours = RwSignal::new(hours);
    // Le site ne montre plus ces points, mais une fiche est enregistrée en bloc :
    // les renvoyer évite d'effacer ceux de la base.
    let points = StoredValue::new(input.collection_points);

    // Tout ce qui est saisi, comparé à l'état de départ.
    let content = Memo::new(move |_| {
        let fields = [
            name,
            slug,
            city,
            status,
            description,
            address,
            postal_code,
            latitude,
            longitude,
            phone,
            email,
            website,
            logo_url,
        ];
        let mut all = fields.map(|field| field.get()).to_vec();
        all.push(format!("{:?} {}", chosen.get(), mark_verified.get()));
        distributions.with(|list| all.extend(list.iter().map(|d| d.content())));
        hours.with(|list| all.extend(list.iter().map(|hour| hour.content())));
        all
    });
    let start = content.get_untracked();
    Effect::new(move || set_unsaved(content.with(|now| *now != start)));
    on_cleanup(|| set_unsaved(false));

    let read = move || -> Result<AssociationInput, BTreeMap<String, String>> {
        let mut bad = BTreeMap::new();
        let city_id = city.get_untracked().parse().unwrap_or_default();
        if city_id == Uuid::nil() {
            bad.insert("city_id".into(), "Choisissez une ville.".into());
        }
        let opening_hours: Option<Vec<_>> =
            hours.with_untracked(|hours| hours.iter().map(|hour| hour.read()).collect());
        if opening_hours.is_none() {
            let message = "Indiquez une heure d'ouverture et de fermeture pour chaque ligne.";
            bad.insert("opening_hours".into(), message.into());
        }
        let status = status.get_untracked().parse();
        let input = AssociationInput {
            name: name.get_untracked(),
            slug: text_opt(slug),
            city_id,
            description: text_opt(description),
            address: text_opt(address),
            postal_code: text_opt(postal_code),
            latitude: parse_number(latitude, "latitude".into(), &mut bad),
            longitude: parse_number(longitude, "longitude".into(), &mut bad),
            phone: text_opt(phone),
            email: text_opt(email),
            website: text_opt(website),
            logo_url: text_opt(logo_url),
            status: status.unwrap_or(AssociationStatus::Pending),
            is_demo,
            mark_verified: mark_verified.get_untracked(),
            category_ids: chosen.get_untracked(),
            distributions: distributions
                .with_untracked(|list| list.iter().map(|d| d.read()).collect()),
            opening_hours: opening_hours.unwrap_or_default(),
            collection_points: points.get_value(),
        };
        match input.checked() {
            Ok(input) if bad.is_empty() => Ok(input),
            Ok(_) => Err(bad),
            Err(mut found) => {
                found.extend(bad);
                Err(found)
            }
        }
    };
    let sending = RwSignal::new(false);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        match read() {
            Ok(input) => {
                sending.set(true);
                let visible = if input.status.is_public() {
                    "visible sur le site"
                } else {
                    "invisible sur le site"
                };
                let done = format!("« {} » est enregistrée, {visible}.", input.name);
                let action = async move {
                    let saved = admin::save_association(id, input).await;
                    sending.set(false);
                    saved
                };
                run(errors, refresh, action, move |()| {
                    set_unsaved(false);
                    notice.show(done);
                    back.run(());
                });
            }
            Err(fields) => {
                set_errors(errors, fields);
                // Une fois la rubrique dépliée.
                request_animation_frame(show_first_error);
            }
        }
    };
    let on_confirm = id.filter(|_| !archived).map(|id| {
        Callback::new(move |()| {
            let action = admin::archive_association(id);
            run(errors, refresh, action, move |()| {
                set_unsaved(false);
                notice.show(format!(
                    "« {} » est archivée, invisible sur le site.",
                    name.get_untracked()
                ));
                back.run(());
            });
        })
    });

    let mut city_options = vec![(String::new(), "Choisir…".to_owned())];
    city_options.extend(cities.into_iter().map(|c| (c.id.to_string(), c.name)));
    let city_names = StoredValue::new(city_options.clone());
    let status_options: Vec<_> = AssociationStatus::ALL
        .iter()
        .map(|s| (s.to_string(), s.label().to_owned()))
        .collect();
    let error_at = move |key: &'static str| {
        move || {
            errors.with(|errors| errors.get(key).cloned()).map(
                |message| view! { <p class="font-medium text-ink sm:col-span-2">{message}</p> },
            )
        }
    };

    let presentation = Signal::derive(move || {
        let city = city_names.with_value(|all| {
            let chosen = city.get();
            let found = all.iter().find(|(id, _)| !id.is_empty() && *id == chosen);
            found.map(|(_, name)| name.clone()).unwrap_or_default()
        });
        join([name.get(), city])
    });
    let contact = Signal::derive(move || join([address.get(), phone.get(), email.get()]));
    let opening = Signal::derive(move || match hours.with(Vec::len) {
        0 => "Aucun créneau".to_owned(),
        1 => "1 créneau".to_owned(),
        count => format!("{count} créneaux"),
    });
    let titles = Signal::derive(move || {
        let titles =
            distributions.with(|all| all.iter().map(|d| d.title.get()).collect::<Vec<_>>());
        if titles.is_empty() {
            "Aucune distribution".to_owned()
        } else {
            join(titles)
        }
    });
    let publication = Signal::derive(move || {
        let status = status.get().parse::<AssociationStatus>();
        status
            .map(|status| status.label().to_owned())
            .unwrap_or_default()
    });

    view! {
        <form class="max-lg:pb-28 lg:space-y-8" novalidate on:submit=submit>
            <Group
                title="Présentation"
                summary=presentation
                errors
                fields=&["name", "city_id", "description"]
                open=id.is_none()
            >
                <TextField name="name" label="Nom" value=name errors required=true max=MAX_NAME />
                <Select
                    name="city_id"
                    label="Ville"
                    value=city
                    errors
                    options=city_options
                    required=true
                />
                <div class="sm:col-span-2">
                    <Area
                        name="description"
                        label="Description de l'association"
                        value=description
                        errors
                        max=MAX_DESCRIPTION
                    />
                </div>
                <Categories categories chosen />
            </Group>

            <Group
                title="Lieu et contact"
                summary=contact
                errors
                fields=&[
                    "address",
                    "postal_code",
                    "latitude",
                    "longitude",
                    "phone",
                    "email",
                    "website",
                    "logo_url",
                ]
                open=id.is_none()
            >
                <TextField name="address" label="Adresse" value=address errors max=MAX_ADDRESS />
                <TextField name="postal_code" label="Code postal" value=postal_code errors />
                <TextField name="latitude" label="Latitude" value=latitude errors />
                <TextField name="longitude" label="Longitude" value=longitude errors />
                <TextField name="phone" label="Téléphone" value=phone errors kind="tel" />
                <TextField name="email" label="E-mail" value=email errors kind="email" />
                <TextField name="website" label="Site internet" value=website errors kind="url" />
                <TextField
                    name="logo_url"
                    label="Adresse du logo (https)"
                    value=logo_url
                    errors
                    kind="url"
                />
            </Group>

            <Group title="Horaires d'ouverture" summary=opening errors fields=&["opening_hours"] open=id.is_none()>
                {error_at("opening_hours")} <div class="space-y-6 sm:col-span-2 sm:space-y-3">
                    <For each=move || hours.get() key=|hour| hour.key let:hour>
                        <HourRow
                            hour
                            errors
                            on_remove=move || {
                                hours.update(|list| list.retain(|h| h.key != hour.key))
                            }
                        />
                    </For>
                    <AddButton
                        label="Ajouter un créneau"
                        on_add=move || {
                            let hour = HourDraft::empty(next_key());
                            hours.update(|list| list.push(hour));
                        }
                    />
                </div>
            </Group>

            <Group title="Distributions" summary=titles errors fields=&["distributions"] open=id.is_none()>
                {error_at("distributions")} <div class="space-y-8 sm:col-span-2 lg:space-y-4">
                    <ForEnumerate
                        each=move || distributions.get()
                        key=|d| d.key
                        children=move |index, draft| {
                            let on_remove = Callback::new(move |()| {
                                distributions.update(|list| list.retain(|d| d.key != draft.key));
                                // Les suivantes changent de numéro : leurs erreurs aussi.
                                errors.update(|errors| {
                                    errors.retain(|key, _| !key.starts_with("distributions"));
                                });
                            });
                            view! { <DistributionFields index draft errors on_remove /> }
                        }
                    />
                    <AddButton
                        label="Ajouter une distribution"
                        on_add=move || {
                            let draft = DistributionDraft::empty(next_key());
                            distributions.update(|list| list.push(draft));
                        }
                    />
                </div>
            </Group>

            <Group title="Publication" summary=publication errors fields=&["status", "slug"] open=id.is_none()>
                <Select
                    name="status"
                    label="État"
                    value=status
                    errors
                    options=status_options
                    required=true
                />
                <TextField
                    name="slug"
                    label="Adresse de la page"
                    value=slug
                    errors
                    hint="Déduite du nom si vide."
                />
                <label class="flex min-h-11 items-center gap-3 sm:col-span-2">
                    <input type="checkbox" class="size-5 accent-plum" bind:checked=mark_verified />
                    "J'ai vérifié ces informations aujourd'hui"
                </label>
                {on_confirm
                    .map(|on_confirm| {
                        view! {
                            <div class="grid lg:hidden">
                                <ArchiveButton on_confirm />
                            </div>
                        }
                    })}
            </Group>

            // Toujours à portée de pouce sur téléphone.
            <div class="max-lg:fixed max-lg:inset-x-0 max-lg:bottom-0 max-lg:z-40 max-lg:border-t max-lg:border-line max-lg:bg-paper max-lg:px-4 max-lg:pt-3 max-lg:pb-[calc(0.75rem+env(safe-area-inset-bottom))] sm:max-lg:px-8">
                <FormError errors />
                <div class="mt-3 flex gap-3 max-lg:flex-row-reverse lg:mt-8">
                    <button
                        type="submit"
                        class="btn-primary max-lg:grow"
                        disabled=move || sending.get()
                    >
                        "Enregistrer"
                    </button>
                    <a class="btn-quiet" href=url("/admin/associations")>
                        "Annuler"
                    </a>
                    {on_confirm
                        .map(|on_confirm| {
                            view! {
                                <div class="ms-auto max-lg:hidden">
                                    <ArchiveButton on_confirm />
                                </div>
                            }
                        })}
                </div>
            </div>
        </form>
    }
}

/// Résumé d'une rubrique repliée.
fn join(parts: impl IntoIterator<Item = String>) -> String {
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(", ")
}

/// Amène au premier champ à corriger, parfois loin du bouton.
fn show_first_error() {
    let found = document().query_selector("form [aria-invalid=true]");
    if let Ok(Some(field)) = found
        && let Ok(field) = field.dyn_into::<web_sys::HtmlElement>()
    {
        let _ = field.focus();
    }
}

/// Demande une confirmation sur place, sans fenêtre modale.
#[component]
fn ArchiveButton(on_confirm: Callback<()>) -> impl IntoView {
    let confirming = RwSignal::new(false);
    view! {
        <button
            type="button"
            class="btn-danger"
            on:click=move |_| {
                if confirming.get_untracked() {
                    on_confirm.run(());
                } else {
                    confirming.set(true);
                }
            }
        >
            {move || if confirming.get() { "Confirmer l'archivage" } else { "Archiver" }}
        </button>
    }
}

#[component]
fn Categories(categories: Vec<Category>, chosen: RwSignal<Vec<Uuid>>) -> impl IntoView {
    let toggle = move |id: Uuid| {
        chosen.update(|ids| {
            if ids.contains(&id) {
                ids.retain(|other| *other != id);
            } else {
                ids.push(id);
            }
        });
    };
    view! {
        <fieldset class="sm:col-span-2">
            <legend class="mb-1.5 font-semibold">"Catégories"</legend>
            <div class="flex flex-wrap gap-x-6">
                {categories
                    .into_iter()
                    .map(|Category { id, name, .. }| {
                        view! {
                            <label class="flex min-h-11 items-center gap-2">
                                <input
                                    type="checkbox"
                                    class="size-5 accent-plum"
                                    prop:checked=move || chosen.with(|ids| ids.contains(&id))
                                    on:change=move |_| toggle(id)
                                />
                                {name}
                            </label>
                        }
                    })
                    .collect_view()}
            </div>
        </fieldset>
    }
}

#[component]
fn HourRow(hour: HourDraft, errors: Errors, on_remove: impl Fn() + 'static) -> impl IntoView {
    for value in [hour.weekday, hour.opening, hour.closing] {
        clear_on_change(value, errors, "opening_hours".into());
    }
    // L'erreur porte sur toute la liste : seules les lignes fautives sont marquées.
    let invalid = move || {
        let wrong = errors.with(|errors| errors.contains_key("opening_hours"))
            && hour
                .read()
                .is_none_or(|hour| hour.closing_time <= hour.opening_time);
        wrong.to_string()
    };
    let remove_label = move || {
        let day = hour.weekday.get().parse().map(weekday_label);
        format!("Retirer le créneau : {}", day.unwrap_or_default())
    };
    let days = (1..=7)
        .map(|day: i16| {
            let value = day.to_string();
            let this = value.clone();
            view! {
                <option value=value selected=move || hour.weekday.get() == this>
                    {weekday_label(day)}
                </option>
            }
        })
        .collect_view();
    view! {
        // Téléphone : le jour, puis les deux heures côte à côte.
        <div class="grid grid-cols-2 items-center gap-2 sm:flex sm:flex-wrap sm:gap-3">
            <div>
                <select
                    class="input"
                    aria-label="Jour"
                    on:change:target=move |ev| hour.weekday.set(ev.target().value())
                >
                    {days}
                </select>
            </div>
            <div>
                <input type="time" class="input" aria-label="Ouverture" aria-invalid=invalid bind:value=hour.opening />
            </div>
            <div>
                <input type="time" class="input" aria-label="Fermeture" aria-invalid=invalid bind:value=hour.closing />
            </div>
            <button
                type="button"
                aria-label=remove_label
                class="link min-h-11 max-sm:col-start-2 max-sm:row-start-1 max-sm:justify-self-end"
                on:click=move |_| on_remove()
            >
                "Retirer"
            </button>
        </div>
    }
}

/// Les noms des champs suivent l'index, pour que les erreurs (locales ou du
/// serveur) visent la bonne ligne.
#[component]
fn DistributionFields(
    index: ReadSignal<usize>,
    draft: DistributionDraft,
    errors: Errors,
    on_remove: Callback<()>,
) -> impl IntoView {
    let d = draft;
    move || {
        let index = index.get();
        let key = |field| format!("distributions.{index}.{field}");
        let kinds: Vec<_> = DistributionKind::ALL
            .iter()
            .map(|kind| (kind.to_string(), kind.label().to_owned()))
            .collect();
        let mut frequencies = vec![(String::new(), "Non précisée".to_owned())];
        let labels = Frequency::ALL.iter();
        frequencies.extend(labels.map(|f| (f.to_string(), f.label().to_owned())));
        view! {
            <div class="grid gap-5 rounded-card bg-mist p-4 sm:grid-cols-2 lg:p-5">
                <h3 class="text-lg sm:col-span-2">"Distribution " {index + 1}</h3>
                <TextField name=key("title") label="Titre" value=d.title errors required=true />
                <Select
                    name=key("kind")
                    label="Type d'aide"
                    value=d.kind
                    errors
                    options=kinds
                    required=true
                />
                <Select
                    name=key("frequency")
                    label="Fréquence"
                    value=d.frequency
                    errors
                    options=frequencies
                />
                <TextField
                    name=key("schedule")
                    label="Horaires affichés"
                    value=d.schedule
                    errors
                    max=MAX_SCHEDULE
                />
                <div class="sm:col-span-2">
                    <Area
                        name=key("access_conditions")
                        label="Conditions d'accès"
                        value=d.access_conditions
                        errors
                        max=500
                    />
                </div>
                <TextField
                    name=key("registration_url")
                    label="Lien d'inscription"
                    value=d.registration_url
                    errors
                    kind="url"
                    placeholder="https://"
                />
                <TextField
                    name=key("products")
                    label="Produits"
                    value=d.products
                    errors
                    hint="Séparés par des virgules."
                />
                <div class="sm:col-span-2">
                    <TextField
                        name=key("description")
                        label="Description de la distribution"
                        value=d.description
                        errors
                    />
                </div>
                <button
                    type="button"
                    class="link min-h-11 justify-self-start"
                    on:click=move |_| on_remove.run(())
                >
                    "Retirer la distribution " {index + 1}
                </button>
            </div>
        }
    }
}
