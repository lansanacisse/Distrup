//! Distributions auxquelles la personne dit s'être inscrite, sans compte.
//!
//! L'inscription se fait chez l'association. Au retour, la personne confirme :
//! rien ne permet de le savoir à sa place.

use super::{directory::may_exist, local};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const CONFIRMED: &str = "distrup.registered";
/// Gardées aussi : le téléphone peut recharger la page entre-temps.
const PENDING: &str = "distrup.registering";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registration {
    pub association: Uuid,
    /// Titre : l'identifiant change à chaque enregistrement de la fiche.
    pub distribution: String,
}

#[derive(Clone, Copy)]
pub struct Registrations {
    confirmed: RwSignal<Vec<Registration>>,
    pending: RwSignal<Vec<Registration>>,
}

impl Registrations {
    /// Les fiches disparues ne sont pas reprises.
    pub fn provide() {
        let load = |key| {
            let mut list: Vec<Registration> = local::read(key).unwrap_or_default();
            list.retain(|r| may_exist(r.association));
            RwSignal::new(list)
        };
        provide_context(Self {
            confirmed: load(CONFIRMED),
            pending: load(PENDING),
        });
    }

    pub fn expect() -> Self {
        expect_context()
    }

    pub fn list(self) -> Vec<Registration> {
        self.confirmed.get()
    }

    pub fn count(self) -> usize {
        self.confirmed.with(Vec::len)
    }

    pub fn is_confirmed(self, registration: &Registration) -> bool {
        self.confirmed.with(|list| list.contains(registration))
    }

    pub fn is_pending(self, registration: &Registration) -> bool {
        self.pending.with(|list| list.contains(registration))
    }

    /// La page de l'association vient d'être ouverte.
    pub fn start(self, registration: &Registration) {
        set(self.pending, PENDING, registration, true);
    }

    /// Réponse au retour : inscription faite, ou pas.
    pub fn answer(self, registration: &Registration, done: bool) {
        set(self.pending, PENDING, registration, false);
        if done {
            set(self.confirmed, CONFIRMED, registration, true);
        }
    }

    pub fn remove(self, registration: &Registration) {
        set(self.confirmed, CONFIRMED, registration, false);
    }
}

fn set(list: RwSignal<Vec<Registration>>, key: &str, registration: &Registration, present: bool) {
    list.update(|list| {
        list.retain(|other| other != registration);
        if present {
            list.push(registration.clone());
        }
    });
    list.with_untracked(|list| local::write(key, list));
}
