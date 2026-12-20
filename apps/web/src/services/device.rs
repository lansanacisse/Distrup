//! Partage du site depuis l'appareil du visiteur.

use js_sys::Reflect;
use leptos::prelude::window;
use wasm_bindgen_futures::JsFuture;

pub enum Shared {
    /// Feuille de partage du téléphone, y compris si la personne la ferme.
    Done,
    Copied,
    Failed,
}

/// Partage l'adresse `path` du site, ou la copie si l'appareil ne sait pas
/// partager.
pub async fn share(path: &str) -> Shared {
    let Ok(origin) = window().location().origin() else {
        return Shared::Failed;
    };
    let link = format!("{origin}{path}");
    let navigator = window().navigator();
    if Reflect::has(&navigator, &"share".into()).unwrap_or(false) {
        let data = web_sys::ShareData::new();
        data.set_title("Distrup");
        data.set_url(&link);
        let _ = JsFuture::from(navigator.share_with_data(&data)).await;
        return Shared::Done;
    }
    // Absent hors HTTPS.
    if !Reflect::get(&navigator, &"clipboard".into()).is_ok_and(|value| value.is_object()) {
        return Shared::Failed;
    }
    match JsFuture::from(navigator.clipboard().write_text(&link)).await {
        Ok(_) => Shared::Copied,
        Err(_) => Shared::Failed,
    }
}
