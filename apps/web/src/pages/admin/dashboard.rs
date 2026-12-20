use super::Heading;
use crate::{
    components::{loaded, url},
    services::{admin, is_static},
};
use leptos::prelude::*;

#[component]
pub fn Dashboard() -> impl IntoView {
    let data = LocalResource::new(admin::dashboard);
    view! {
        <Heading title="Tableau de bord" />
        {loaded(
            data,
            |data| {
                let todo = [
                    (!is_static(), data.pending_suggestions, "Suggestions à examiner", "/admin/suggestions"),
                    (!is_static(), data.open_reports, "Signalements à traiter", "/admin/signalements"),
                    (
                        true,
                        data.pending_associations,
                        "Fiches à vérifier",
                        "/admin/associations?status=pending",
                    ),
                ];
                view! {
                    <h2 class="text-xl">"À faire"</h2>
                    <ul class="mt-3 divide-y divide-line border-y border-line">
                        {todo
                            .into_iter()
                            .filter(|(shown, ..)| *shown)
                            .map(|(_, count, label, path)| {
                                let color = if count > 0 { "text-ink" } else { "text-muted" };
                                view! {
                                    <li>
                                        <a
                                            href=url(path)
                                            class="flex items-center gap-5 px-2 py-4 hover:bg-paper"
                                        >
                                            <span class=format!(
                                                "w-12 text-right text-3xl font-bold tabular-nums {color}",
                                            )>{count}</span>
                                            <span class="text-lg font-medium">{label}</span>
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <h2 class="mt-10 text-xl">"L'annuaire"</h2>
                    <dl class="mt-3 grid max-w-md grid-cols-[1fr_auto] gap-y-2">
                        {[
                            ("Associations publiées", data.published_associations),
                            ("Associations archivées", data.archived_associations),
                            ("Villes", data.cities),
                        ]
                            .into_iter()
                            .map(|(label, count)| {
                                view! {
                                    <dt class="text-muted">{label}</dt>
                                    <dd class="font-semibold tabular-nums">{count}</dd>
                                }
                            })
                            .collect_view()}
                    </dl>
                }
            },
        )}
    }
}
