//! Distributions auxquelles la personne s'est inscrite, sans compte. Rien
//! n'est envoyé : l'association n'est pas prévenue.

use super::{directory::may_exist, local, time};
use chrono::NaiveDate;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const KEY: &str = "distrup.registrations";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registration {
    pub association: Uuid,
    /// Titre : l'identifiant change à chaque enregistrement de la fiche.
    pub distribution: String,
    /// Absente quand la distribution n'a pas de prochaine date certaine.
    pub date: Option<NaiveDate>,
}

#[derive(Clone, Copy)]
pub struct Registrations(RwSignal<Vec<Registration>>);

impl Registrations {
    /// Les dates passées et les fiches disparues ne sont pas reprises.
    pub fn provide() {
        let today = time::local_now().date();
        let mut list: Vec<Registration> = local::read(KEY).unwrap_or_default();
        list.retain(|r| may_exist(r.association) && r.date.is_none_or(|date| date >= today));
        provide_context(Self(RwSignal::new(list)));
    }

    pub fn expect() -> Self {
        expect_context()
    }

    pub fn list(self) -> Vec<Registration> {
        self.0.get()
    }

    pub fn count(self) -> usize {
        self.0.with(Vec::len)
    }

    pub fn contains(self, registration: &Registration) -> bool {
        self.0.with(|list| list.contains(registration))
    }

    pub fn toggle(self, registration: &Registration) {
        self.0.update(|list| {
            if list.contains(registration) {
                list.retain(|other| other != registration);
            } else {
                list.push(registration.clone());
            }
        });
        self.0.with_untracked(|list| local::write(KEY, list));
    }
}
