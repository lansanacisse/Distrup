use super::Heading;
use crate::{
    components::loaded,
    services::{admin, time},
};
use leptos::prelude::*;

fn sentence(action: &str, entity: &str) -> String {
    let action = match action {
        "create" => "Création",
        "update" => "Modification",
        "archive" => "Archivage",
        "approve" => "Validation",
        "reject" => "Refus",
        "resolve" => "Traitement",
        "login" => "Connexion",
        "logout" => "Déconnexion",
        other => other,
    };
    let entity = match entity {
        "association" => "association",
        "city" => "ville",
        "suggestion" => "suggestion",
        "report" => "signalement",
        "admin_user" => "compte administrateur",
        other => other,
    };
    format!("{action} : {entity}")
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
                    <ul class="divide-y divide-line border-y border-line">
                        {entries
                            .into_iter()
                            .map(|entry| {
                                view! {
                                    <li class="flex flex-wrap justify-between gap-x-6 py-3">
                                        <span class="font-medium">
                                            {sentence(&entry.action, &entry.entity_type)}
                                        </span>
                                        <span class="text-muted">
                                            {entry.admin_email.unwrap_or_else(|| "Système".into())} ", "
                                            {time::date_label(entry.created_at)}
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
