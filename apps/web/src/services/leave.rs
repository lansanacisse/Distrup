//! Avertissement avant de quitter une saisie non enregistrée : `js/leave.js`.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/js/leave.js")]
extern "C" {
    pub fn set_unsaved(value: bool);
}
