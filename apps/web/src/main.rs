//! Site public et administration de Distrup.

mod app;
mod components;
mod i18n;
mod layouts;
mod pages;
mod services;

fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        services::directory::load().await;
        if let Some(placeholder) = leptos::prelude::document().get_element_by_id("chargement") {
            placeholder.remove();
        }
        leptos::mount::mount_to_body(app::App);
    });
}
