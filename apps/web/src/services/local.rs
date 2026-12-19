//! Données conservées dans ce navigateur uniquement.

use distrup_shared::{Report, Suggestion};
use serde::{Serialize, de::DeserializeOwned};

/// Lit une valeur. Absente, illisible ou stockage désactivé : `None`.
pub fn read<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = storage()?.get_item(key).ok()??;
    serde_json::from_str(&raw).ok()
}

/// Renvoie `false` si le navigateur refuse (navigation privée, quota).
pub fn write<T: Serialize>(key: &str, value: &T) -> bool {
    let Ok(raw) = serde_json::to_string(value) else {
        return false;
    };
    storage().is_some_and(|storage| storage.set_item(key, &raw).is_ok())
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

const CITY: &str = "distrup.city";
const SUGGESTIONS: &str = "distrup.demo.suggestions";
const REPORTS: &str = "distrup.demo.reports";

/// Dernière ville consultée : slug et nom.
pub fn last_city() -> Option<(String, String)> {
    read(CITY)
}

pub fn remember_city(slug: &str, name: &str) {
    write(CITY, &(slug, name));
}

/// Suggestions saisies pendant la démonstration.
pub fn suggestions() -> Vec<Suggestion> {
    read(SUGGESTIONS).unwrap_or_default()
}

pub fn save_suggestions(list: &[Suggestion]) -> bool {
    write(SUGGESTIONS, &list)
}

pub fn reports() -> Vec<Report> {
    read(REPORTS).unwrap_or_default()
}

pub fn save_reports(list: &[Report]) -> bool {
    write(REPORTS, &list)
}
