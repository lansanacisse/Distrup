//! Carte Leaflet, pilotée par `js/map.js`.

use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Clone, Serialize)]
pub struct Marker {
    pub latitude: f64,
    pub longitude: f64,
    pub title: String,
    pub text: String,
    pub href: String,
}

#[wasm_bindgen(module = "/js/map.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn show(element: &web_sys::HtmlElement, markers: &str) -> Result<JsValue, JsValue>;
    pub fn remove(element: &web_sys::HtmlElement);
}

pub fn encode(markers: &[Marker]) -> String {
    serde_json::to_string(markers).unwrap_or_else(|_| "[]".into())
}

/// Affiche ou met à jour la carte. `false` si elle n'a pas pu être chargée.
pub async fn render(element: &web_sys::HtmlElement, markers: String) -> bool {
    show(element, &markers).await.is_ok()
}
