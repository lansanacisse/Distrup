//! Contributions envoyées par e-mail tant que le site n'a pas de serveur.

use js_sys::encode_uri_component;

pub const CONTACT: &str = "contactreplay.dev@gmail.com";

/// Lien `mailto:` déjà rempli. Les champs vides sont omis.
pub fn compose(subject: &str, fields: &[(&str, Option<&str>)]) -> String {
    let body: Vec<String> = fields
        .iter()
        .filter_map(|(label, value)| Some(format!("{label} : {}", (*value)?)))
        .collect();
    format!(
        "mailto:{CONTACT}?subject={}&body={}",
        String::from(encode_uri_component(subject)),
        String::from(encode_uri_component(&body.join("\r\n"))),
    )
}

/// Ouvre la messagerie. Sans effet si l'appareil n'en a pas : la page de
/// confirmation garde le lien et l'adresse.
pub fn open(link: &str) {
    let _ = leptos::prelude::window().location().set_href(link);
}
