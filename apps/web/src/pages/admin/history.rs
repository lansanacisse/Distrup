use super::Heading;
use crate::{
    components::{loaded, url},
    services::{admin, time},
};
use leptos::prelude::*;

fn action_label(action: &str) -> &str {
    match action {
        "create" => "Création",
        "update" => "Modification",
        "archive" => "Archivage",
        "approve" => "Validation",
        "reject" => "Refus",
        "resolve" => "Traitement",
        "login" => "Connexion",
        "logout" => "Déconnexion",
        other => other,
    }
}

fn entity_label(entity: &str) -> &str {
    match entity {
        "association" => "association",
        "city" => "ville",
        "suggestion" => "suggestion",
        "report" => "signalement",
        "admin_user" => "compte administrateur",
        other => other,
    }
}

#[component]
pub fn History() -> impl IntoView {
    let entries = LocalResource::new(admin::audit_logs);
    view! {
        <Heading title="Historique" />
        {loaded(
            entries,
            |entries| {
                if entries.is_empty() {
                    return view! { <p class="text-muted">"Aucune action enregistrée."</p> }.into_any();
                }
                view! {
                    <ul>
                        {entries
                            .into_iter()
                            .map(|entry| {
                                let action = action_label(&entry.action).to_owned();
                                let kind = entity_label(&entry.entity_type).to_owned();
                                let page = match (entry.entity_type.as_str(), entry.entity_id) {
                                    ("association", Some(id)) => {
                                        Some(url(&format!("/admin/associations/{id}")))
                                    }
                                    ("city", _) => Some(url("/admin/villes")),
                                    _ => None,
                                };
                                // Le nom mène à la fiche ; supprimée, il n'en reste que le type.
                                let what = match (entry.entity_name, page) {
                                    (Some(name), Some(href)) => {
                                        view! { <a class="link" href=href>{name}</a> }.into_any()
                                    }
                                    _ => kind.into_any(),
                                };
                                view! {
                                    <li class="flex flex-wrap justify-between gap-x-6 py-3">
                                        <span class="min-w-0">
                                            {action} " : " {what}
                                        </span>
                                        <span class="text-muted">
                                            {entry.admin_email.unwrap_or_else(|| "Système".into())} ", "
                                            {time::moment_label(entry.created_at)}
                                        </span>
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
