//! Création et modification d'une fiche, avec ses distributions, horaires et
//! points de collecte.

use super::{
    Heading,
    drafts::{DistributionDraft, HourDraft, PointDraft, number, optional, parse_number, text},
    run,
};
use crate::{
    components::{Area, Errors, FormError, Select, TextField, loaded, set_errors, text_opt, url},
    services::{admin, directory, not_found},
};
use distrup_domain::{AssociationStatus, DistributionKind, Frequency};
use distrup_shared::{
    AssociationInput, Category, City, CollectionPointInput, Form, MAX_ADDRESS, MAX_DESCRIPTION,
    MAX_NAME, MAX_SCHEDULE, weekday_label,
};
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};
use std::collections::BTreeMap;
use uuid::Uuid;

#[component]
pub fn New() -> impl IntoView {
    let options = LocalResource::new(|| async {
        Ok((admin::cities().await?, directory::categories().await?))
    });
    view! {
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

#[component]
fn Group(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <fieldset class="border-t border-line pt-6">
            <legend class="float-left mb-4 w-full font-display text-xl font-bold">{title}</legend>
            <div class="clear-both grid gap-5 sm:grid-cols-2">{children()}</div>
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
    let points: Vec<_> = input
        .collection_points
        .into_iter()
        .map(|p| PointDraft::new(next_key(), p))
        .collect();
    let points = RwSignal::new(points);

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
            collection_points: points.with_untracked(|list| {
                let numbered = list.iter().enumerate();
                numbered.map(|(index, p)| p.read(index, &mut bad)).collect()
            }),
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
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        match read() {
            Ok(input) => {
                let action = admin::save_association(id, input);
                run(errors, refresh, action, move |()| back.run(()));
            }
            Err(fields) => set_errors(errors, fields),
        }
    };

    let mut city_options = vec![(String::new(), "Choisir…".to_owned())];
    city_options.extend(cities.into_iter().map(|c| (c.id.to_string(), c.name)));
    let status_options: Vec<_> = AssociationStatus::ALL
        .iter()
        .map(|s| (s.to_string(), s.label().to_owned()))
        .collect();
    let error_at = move |key: &'static str| {
        move || {
            errors.with(|errors| errors.get(key).cloned()).map(
                |message| view! { <p class="font-medium text-clay sm:col-span-2">{message}</p> },
            )
        }
    };

    view! {
        <form class="space-y-8" novalidate on:submit=submit>
            <Group title="Présentation">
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
                        label="Description"
                        value=description
                        errors
                        max=MAX_DESCRIPTION
                    />
                </div>
                <Categories categories chosen />
            </Group>

            <Group title="Lieu et contact">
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

            <Group title="Horaires d'ouverture">
                {error_at("opening_hours")} <div class="space-y-3 sm:col-span-2">
                    <For each=move || hours.get() key=|hour| hour.key let:hour>
                        <HourRow
                            hour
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

            <Group title="Distributions">
                {error_at("distributions")} <div class="space-y-4 sm:col-span-2">
                    <ForEnumerate
                        each=move || distributions.get()
                        key=|d| d.key
                        children=move |index, draft| {
                            let on_remove = Callback::new(move |()| {
                                distributions.update(|list| list.retain(|d| d.key != draft.key));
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

            <Group title="Points de collecte">
                {error_at("collection_points")} <div class="space-y-4 sm:col-span-2">
                    <ForEnumerate
                        each=move || points.get()
                        key=|p| p.key
                        children=move |index, draft| {
                            let on_remove = Callback::new(move |()| {
                                points.update(|list| list.retain(|p| p.key != draft.key));
                            });
                            view! { <PointFields index draft errors on_remove /> }
                        }
                    />
                    <AddButton
                        label="Ajouter un point de collecte"
                        on_add=move || {
                            let empty = CollectionPointInput::default();
                            let draft = PointDraft::new(next_key(), empty);
                            points.update(|list| list.push(draft));
                        }
                    />
                </div>
            </Group>

            <Group title="Publication">
                <Select
                    name="status"
                    label="État"
                    value=status
                    errors
                    options=status_options
                    required=true
                    hint="Seules les fiches publiées sont visibles sur le site."
                />
                <TextField
                    name="slug"
                    label="Adresse de la page"
                    value=slug
                    errors
                    hint="Laissez vide pour la déduire du nom."
                />
                <label class="flex min-h-11 items-center gap-3 sm:col-span-2">
                    <input type="checkbox" class="size-5 accent-leaf" bind:checked=mark_verified />
                    "J'ai vérifié ces informations aujourd'hui"
                </label>
            </Group>

            <FormError errors />
            <div class="flex flex-wrap gap-3 border-t border-line pt-6">
                <button type="submit" class="btn-primary">
                    "Enregistrer"
                </button>
                <a class="btn-quiet" href=url("/admin/associations")>
                    "Annuler"
                </a>
                {id
                    .filter(|_| !archived)
                    .map(|id| {
                        let on_confirm = Callback::new(move |()| {
                            let action = admin::archive_association(id);
                            run(errors, refresh, action, move |()| back.run(()));
                        });
                        view! { <ArchiveButton on_confirm /> }
                    })}
            </div>
        </form>
    }
}

/// Demande une confirmation sur place, sans fenêtre modale.
#[component]
fn ArchiveButton(on_confirm: Callback<()>) -> impl IntoView {
    let confirming = RwSignal::new(false);
    view! {
        <button
            type="button"
            class="btn-danger sm:ml-auto"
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
                                    class="size-5 accent-leaf"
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
fn HourRow(hour: HourDraft, on_remove: impl Fn() + 'static) -> impl IntoView {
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
        <div class="flex flex-wrap items-center gap-3">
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
                <input type="time" class="input" aria-label="Ouverture" bind:value=hour.opening />
            </div>
            <div>
                <input type="time" class="input" aria-label="Fermeture" bind:value=hour.closing />
            </div>
            <button type="button" class="link min-h-11" on:click=move |_| on_remove()>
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
            <div class="grid gap-5 rounded-card bg-cream p-5 sm:grid-cols-2">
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
                <TextField
                    name=key("access_conditions")
                    label="Conditions d'accès"
                    value=d.access_conditions
                    errors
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
                        label="Description"
                        value=d.description
                        errors
                    />
                </div>
                <button
                    type="button"
                    class="link min-h-11 justify-self-start"
                    on:click=move |_| on_remove.run(())
                >
                    "Retirer cette distribution"
                </button>
            </div>
        }
    }
}

#[component]
fn PointFields(
    index: ReadSignal<usize>,
    draft: PointDraft,
    errors: Errors,
    on_remove: Callback<()>,
) -> impl IntoView {
    let p = draft;
    move || {
        let index = index.get();
        let key = |field| format!("collection_points.{index}.{field}");
        view! {
            <div class="grid gap-5 rounded-card bg-cream p-5 sm:grid-cols-2">
                <TextField name=key("name") label="Nom" value=p.name errors required=true />
                <TextField name=key("address") label="Adresse" value=p.address errors required=true />
                <TextField name=key("latitude") label="Latitude" value=p.latitude errors />
                <TextField name=key("longitude") label="Longitude" value=p.longitude errors />
                <TextField name=key("schedule") label="Horaires" value=p.schedule errors />
                <TextField name=key("description") label="Description" value=p.description errors />
                <button
                    type="button"
                    class="link min-h-11 justify-self-start"
                    on:click=move |_| on_remove.run(())
                >
                    "Retirer ce point"
                </button>
            </div>
        }
    }
}
