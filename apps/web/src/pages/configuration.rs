use super::PageHeader;
use crate::{
    components::PageTitle,
    i18n::{self, Lang, t},
    services::{directory::cities, local, theme},
};
use leptos::prelude::*;

/// Ville, langue et apparence. Chaque choix s'applique aussitôt.
#[component]
pub fn Configuration() -> impl IntoView {
    let all = LocalResource::new(cities);
    let slug = local::last_city().map(|(slug, _)| slug);
    let available = move || {
        all.get()
            .and_then(Result::ok)
            .unwrap_or_default()
            .into_iter()
            .filter(|c| c.association_count != 0)
            .collect::<Vec<_>>()
    };
    let choose_city = move |slug: String| {
        if let Some(city) = available().into_iter().find(|c| c.slug == slug) {
            local::remember_city(&city.slug, &city.name);
        }
    };
    let theme = theme::current();
    view! {
        <PageTitle text=t("Configurer l'application") />
        <PageHeader title=t("Configurer l'application") />
        <div class="wrap">
            <div class="max-w-md space-y-6">
                <Choice id="ville" label="Ville" on_change=choose_city>
                    {move || {
                        let cities = available();
                        // Aucune ville retenue, ou ville sans distribution.
                        let unknown = !cities.iter().any(|city| slug.as_ref() == Some(&city.slug));
                        let empty = unknown
                            .then(|| {
                                view! {
                                    <option value="" disabled selected>
                                        {t("Choisir…")}
                                    </option>
                                }
                            });
                        let cities = cities
                            .into_iter()
                            .map(|city| {
                                let selected = slug.as_ref() == Some(&city.slug);
                                view! {
                                    <option value=city.slug selected=selected>
                                        {city.name}
                                    </option>
                                }
                            })
                            .collect_view();
                        (empty, cities)
                    }}
                </Choice>
                <Choice
                    id="langue"
                    label="Langue"
                    on_change=|code| {
                        if let Some(lang) = Lang::ALL.into_iter().find(|lang| lang.code() == code) {
                            i18n::change(lang);
                        }
                    }
                >
                    {Lang::ALL
                        .map(|lang| {
                            view! {
                                <option
                                    value=lang.code()
                                    lang=lang.code()
                                    selected=lang == i18n::lang()
                                >
                                    {lang.name()}
                                </option>
                            }
                        })
                        .collect_view()}
                </Choice>
                <Choice id="apparence" label="Apparence" on_change=|theme| theme::choose(&theme)>
                    {theme::THEMES
                        .map(|(value, label)| {
                            view! {
                                <option value=value selected=value == theme>
                                    {t(label)}
                                </option>
                            }
                        })
                        .collect_view()}
                </Choice>
            </div>
        </div>
    }
}

#[component]
fn Choice(
    id: &'static str,
    label: &'static str,
    on_change: impl Fn(String) + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <div>
            <label for=id class="mb-1.5 block font-semibold">
                {t(label)}
            </label>
            <select id=id class="input" on:change:target=move |ev| on_change(ev.target().value())>
                {children()}
            </select>
        </div>
    }
}
