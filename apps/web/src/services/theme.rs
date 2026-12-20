//! Apparence claire ou sombre. `index.html` relit ce choix avant l'affichage,
//! pour éviter un éclair blanc.

use super::local;
use leptos::prelude::document;

const KEY: &str = "distrup.theme";

/// Valeurs et libellés. `auto` suit l'appareil.
pub const THEMES: [(&str, &str); 3] = [
    ("light", "Clair"),
    ("dark", "Sombre"),
    ("auto", "Comme l'appareil"),
];

pub fn current() -> String {
    local::read(KEY).unwrap_or_else(|| "light".to_owned())
}

pub fn choose(theme: &str) {
    local::write(KEY, &theme);
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("data-theme", theme);
    }
}
