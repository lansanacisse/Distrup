pub mod associations;
pub mod cities;
pub mod dashboard;
mod drafts;
pub mod editor;
pub mod history;
pub mod reports;
pub mod suggestions;

use crate::{
    components::{Errors, set_error},
    layouts::Refresh,
    services::Reply,
};
use leptos::{prelude::*, task::spawn_local};
use std::future::Future;

/// Lance une action puis, si elle réussit, `done`. Une session expirée
/// ramène à la connexion.
pub fn run<T: 'static>(
    errors: Errors,
    refresh: Refresh,
    action: impl Future<Output = Reply<T>> + 'static,
    done: impl FnOnce(T) + 'static,
) {
    errors.update(|errors| errors.clear());
    spawn_local(async move {
        match action.await {
            Ok(value) => done(value),
            Err(error) if error.code == "unauthorized" => refresh.0.run(()),
            Err(error) => set_error(errors, error),
        }
    });
}

/// Pastille d'état : la couleur double toujours un texte.
#[component]
pub fn Status(label: &'static str, tone: &'static str) -> impl IntoView {
    let color = match tone {
        "good" => "bg-leaf-soft text-leaf-dark",
        "wait" => "bg-sun-soft text-sun-ink",
        _ => "bg-sand text-muted",
    };
    view! {
        <span class=format!(
            "inline-flex rounded-md px-2 py-0.5 text-sm font-medium whitespace-nowrap {color}",
        )>{label}</span>
    }
}

#[component]
pub fn Heading(title: &'static str, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <div class="mb-6 flex flex-wrap items-center justify-between gap-4">
            <h1 class="text-3xl">{title}</h1>
            {children.map(|children| children())}
        </div>
    }
}
