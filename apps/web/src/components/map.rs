use super::Icon;
use crate::i18n::t;
use crate::services::map::{self, Marker};
use leptos::{html::Div, prelude::*, task::spawn_local};
use send_wrapper::SendWrapper;

/// Carte interactive. La liste qui l'accompagne contient les mêmes
/// informations : la carte n'est jamais le seul moyen d'y accéder.
#[component]
pub fn MapView(
    #[prop(into)] markers: Signal<Vec<Marker>, LocalStorage>,
    #[prop(default = "h-80 sm:h-[28rem]")] size: &'static str,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let failed = RwSignal::new(false);

    Effect::new(move || {
        let Some(element) = node.get() else { return };
        markers.with(|markers| {
            let json = map::encode(markers);
            let element = element.clone();
            spawn_local(async move {
                failed.try_set(!map::render(&element, json).await);
            });
        });
    });
    let kept = StoredValue::new_local(None::<SendWrapper<web_sys::HtmlDivElement>>);
    Effect::new(move || kept.set_value(node.get().map(SendWrapper::new)));
    on_cleanup(move || {
        if let Some(Some(element)) = kept.try_get_value() {
            map::remove(&element);
        }
    });

    view! {
        <div class=format!(
            "relative isolate overflow-hidden rounded-card border border-line bg-paper {size}",
        )>
            <div aria-hidden="true" class="absolute inset-0 grid place-items-center text-muted">
                <Icon name="pin" class="size-8 animate-pulse" />
            </div>
            <div node_ref=node class="relative h-full" role="region" aria-label=t("Carte interactive")></div>
            <Show when=move || failed.get()>
                <p role="status" class="absolute inset-0 grid place-items-center bg-mist p-6 text-center text-muted">
                    {t("Carte indisponible.")}
                </p>
            </Show>
        </div>
    }
}
