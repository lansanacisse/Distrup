use super::{Heading, Status, run};
use crate::{
    components::{Errors, FormError, loaded, url},
    services::{admin, time},
};
use distrup_domain::ReportStatus;
use leptos::prelude::*;

#[component]
pub fn Reports() -> impl IntoView {
    let list = LocalResource::new(admin::reports);
    let errors: Errors = RwSignal::default();
    let refresh = expect_context();
    view! {
        <Heading title="Signalements" />
        <FormError errors />
        {loaded(
            list,
            move |reports| {
                if reports.is_empty() {
                    return view! { <p class="text-muted">"Aucun signalement."</p> }.into_any();
                }
                view! {
                    <ul class="space-y-4">
                        {reports
                            .into_iter()
                            .map(|report| {
                                let open = report.status == ReportStatus::Open;
                                let tone = if open { "wait" } else { "good" };
                                view! {
                                    <li class="card p-5">
                                        <div class="flex flex-wrap items-center justify-between gap-2">
                                            <h2 class="text-lg">
                                                {report.association_name} " : " {report.kind.label()}
                                            </h2>
                                            <Status label=report.status.label() tone />
                                        </div>
                                        <p class="mt-2 whitespace-pre-line">{report.message}</p>
                                        <p class="mt-2 text-sm text-muted">
                                            {time::date_label(report.created_at)}
                                            {report.contact_email.map(|email| format!(", {email}"))}
                                        </p>
                                        <div class="mt-4 flex flex-wrap gap-3">
                                            <a
                                                class="btn-quiet"
                                                href=url(
                                                    &format!("/admin/associations/{}", report.association_id),
                                                )
                                            >
                                                "Corriger la fiche"
                                            </a>
                                            {open
                                                .then(|| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="btn-primary"
                                                            on:click=move |_| {
                                                                run(
                                                                    errors,
                                                                    refresh,
                                                                    admin::resolve_report(report.id),
                                                                    move |()| list.refetch(),
                                                                )
                                                            }
                                                        >
                                                            "Marquer comme traité"
                                                        </button>
                                                    }
                                                })}
                                        </div>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            },
        )}
    }
}
