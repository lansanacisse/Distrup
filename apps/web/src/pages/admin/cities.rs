use super::{Heading, run};
use crate::{
    components::{Errors, FormError, TextField, loaded, set_errors, text_opt},
    layouts::Notice,
    services::{admin, leave},
};
use distrup_shared::{City, CityInput, Form};
use leptos::prelude::*;

#[derive(Clone)]
enum Editing {
    Closed,
    New,
    Existing(City),
}

#[component]
pub fn Cities() -> impl IntoView {
    let list = LocalResource::new(admin::cities);
    let editing = RwSignal::new(Editing::Closed);
    let close = Callback::new(move |()| editing.set(Editing::Closed));
    let saved = Callback::new(move |()| {
        close.run(());
        list.refetch();
    });
    view! {
        <Heading title="Villes">
            <button type="button" class="btn-primary" data-leaves on:click=move |_| editing.set(Editing::New)>
                "Ajouter une ville"
            </button>
        </Heading>
        {move || match editing.get() {
            Editing::Closed => ().into_any(),
            Editing::New => view! { <CityForm city=None saved close /> }.into_any(),
            Editing::Existing(city) => view! { <CityForm city=Some(city) saved close /> }.into_any(),
        }}
        {loaded(
            list,
            move |cities| {
                let rows = cities
                    .into_iter()
                    .map(|city| view! { <Row city editing /> })
                    .collect_view();
                view! { <ul>{rows}</ul> }
            },
        )}
    }
}

#[component]
fn Row(city: City, editing: RwSignal<Editing>) -> impl IntoView {
    let label = format!("Modifier {}", city.name);
    let codes = city.postal_codes.join(", ");
    let name = city.name.clone();
    view! {
        <li class="flex items-center justify-between gap-4 px-2 py-2">
            <span class="min-w-0">
                <span class="font-semibold">{name}</span>
                <span class="block text-sm text-muted">{codes}</span>
            </span>
            <button
                type="button"
                class="link min-h-11"
                data-leaves
                aria-label=label
                on:click=move |_| {
                    editing.set(Editing::Existing(city.clone()));
                    window().scroll_to_with_x_and_y(0.0, 0.0);
                }
            >
                "Modifier"
            </button>
        </li>
    }
}

#[component]
fn CityForm(city: Option<City>, saved: Callback<()>, close: Callback<()>) -> impl IntoView {
    let id = city.as_ref().map(|city| city.id);
    let title = if id.is_some() {
        "Modifier la ville"
    } else {
        "Nouvelle ville"
    };
    let start =
        |get: fn(&City) -> String| RwSignal::new(city.as_ref().map(get).unwrap_or_default());
    let name = start(|c| c.name.clone());
    let slug = start(|c| c.slug.clone());
    let codes = start(|c| c.postal_codes.join(", "));
    let region = start(|c| c.region.clone().unwrap_or_default());
    leave::watch(Memo::new(move |_| {
        [name, slug, codes, region]
            .map(|field| field.get())
            .to_vec()
    }));
    let errors: Errors = RwSignal::default();
    let refresh = expect_context();
    let notice: Notice = expect_context();
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let input = CityInput {
            name: name.get_untracked(),
            slug: slug.get_untracked(),
            postal_codes: codes
                .get_untracked()
                .split([',', ' '])
                .filter(|code| !code.is_empty())
                .map(str::to_owned)
                .collect(),
            region: text_opt(region),
        };
        match input.checked() {
            Ok(input) => {
                let done = format!("{} est enregistrée.", input.name);
                run(errors, refresh, admin::save_city(id, input), move |()| {
                    notice.show(done);
                    saved.run(());
                });
            }
            Err(fields) => set_errors(errors, fields),
        }
    };
    view! {
        <form class="card mb-8 grid gap-5 bg-paper p-5 sm:grid-cols-2" novalidate on:submit=submit>
            <h2 class="text-xl sm:col-span-2">{title}</h2>
            <div class="sm:col-span-2">
                <FormError errors />
            </div>
            <TextField name="name" label="Nom" value=name errors required=true />
            <TextField name="region" label="Région" value=region errors />
            <TextField
                name="postal_codes"
                label="Codes postaux"
                value=codes
                errors
                hint="Séparés par des virgules."
            />
            <TextField
                name="slug"
                label="Adresse de la page"
                value=slug
                errors
                hint="Déduite du nom si vide."
            />
            <div class="flex gap-3 bg-paper sm:col-span-2 max-lg:sticky max-lg:bottom-22 max-lg:py-3">
                <button type="submit" class="btn-primary">
                    "Enregistrer"
                </button>
                <button type="button" class="btn-quiet" data-leaves on:click=move |_| close.run(())>
                    "Annuler"
                </button>
            </div>
        </form>
    }
}
