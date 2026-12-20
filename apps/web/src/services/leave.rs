//! Avertissement avant de quitter une saisie non enregistrée : `js/leave.js`.

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/js/leave.js")]
extern "C" {
    pub fn set_unsaved(value: bool);
}

/// Surveille une saisie : elle est à enregistrer dès qu'elle diffère de son
/// état de départ, et ne compte plus quand le formulaire disparaît.
pub fn watch(content: Memo<Vec<String>>) {
    let start = content.get_untracked();
    Effect::new(move || set_unsaved(content.with(|now| *now != start)));
    on_cleanup(|| set_unsaved(false));
}
