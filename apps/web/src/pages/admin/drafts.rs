//! État de saisie des listes de l'éditeur. Chaque ligne a une clé stable :
//! retirer une ligne ne mélange pas les autres.

use crate::components::text_opt;
use distrup_domain::DistributionKind;
use distrup_shared::{CollectionPointInput, DistributionInput, OpeningHour};
use leptos::prelude::*;
use std::collections::BTreeMap;

pub type Text = RwSignal<String>;

pub fn text(value: impl Into<String>) -> Text {
    RwSignal::new(value.into())
}

pub fn optional(value: Option<String>) -> Text {
    text(value.unwrap_or_default())
}

pub fn number(value: Option<f64>) -> Text {
    optional(value.map(|value| value.to_string()))
}

/// Un nombre illisible est signalé, jamais ignoré en silence.
pub fn parse_number(value: Text, key: String, bad: &mut BTreeMap<String, String>) -> Option<f64> {
    let raw = text_opt(value)?;
    let parsed = raw.trim().replace(',', ".").parse().ok();
    if parsed.is_none() {
        bad.insert(key, "Nombre attendu, par exemple 48.6921.".into());
    }
    parsed
}

#[derive(Clone, Copy)]
pub struct DistributionDraft {
    pub key: usize,
    pub title: Text,
    pub kind: Text,
    pub frequency: Text,
    pub schedule: Text,
    pub access_conditions: Text,
    pub products: Text,
    pub description: Text,
}

impl DistributionDraft {
    pub fn empty(key: usize) -> Self {
        Self {
            key,
            title: text(""),
            kind: text(DistributionKind::Parcel.as_str()),
            frequency: text(""),
            schedule: text(""),
            access_conditions: text(""),
            products: text(""),
            description: text(""),
        }
    }

    pub fn new(key: usize, d: DistributionInput) -> Self {
        Self {
            key,
            title: text(d.title),
            kind: text(d.kind.as_str()),
            frequency: text(d.frequency.map_or("", |f| f.as_str())),
            schedule: optional(d.schedule),
            access_conditions: optional(d.access_conditions),
            products: text(d.products.join(", ")),
            description: optional(d.description),
        }
    }

    pub fn read(self) -> DistributionInput {
        let kind = self.kind.get_untracked().parse();
        DistributionInput {
            title: self.title.get_untracked(),
            kind: kind.unwrap_or(DistributionKind::Parcel),
            frequency: self.frequency.get_untracked().parse().ok(),
            description: text_opt(self.description),
            schedule: text_opt(self.schedule),
            access_conditions: text_opt(self.access_conditions),
            products: self
                .products
                .get_untracked()
                .split(',')
                .map(str::trim)
                .filter(|product| !product.is_empty())
                .map(str::to_owned)
                .collect(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct HourDraft {
    pub key: usize,
    pub weekday: Text,
    pub opening: Text,
    pub closing: Text,
}

impl HourDraft {
    pub fn empty(key: usize) -> Self {
        Self {
            key,
            weekday: text("1"),
            opening: text(""),
            closing: text(""),
        }
    }

    pub fn new(key: usize, hour: &OpeningHour) -> Self {
        Self {
            key,
            weekday: text(hour.weekday.to_string()),
            opening: text(hour.opening_time.format("%H:%M").to_string()),
            closing: text(hour.closing_time.format("%H:%M").to_string()),
        }
    }

    /// `None` si une heure manque.
    pub fn read(self) -> Option<OpeningHour> {
        let time = |value: Text| {
            chrono::NaiveTime::parse_from_str(value.get_untracked().get(..5)?, "%H:%M").ok()
        };
        Some(OpeningHour {
            weekday: self.weekday.get_untracked().parse().ok()?,
            opening_time: time(self.opening)?,
            closing_time: time(self.closing)?,
        })
    }
}

#[derive(Clone, Copy)]
pub struct PointDraft {
    pub key: usize,
    pub name: Text,
    pub address: Text,
    pub latitude: Text,
    pub longitude: Text,
    pub schedule: Text,
    pub description: Text,
}

impl PointDraft {
    pub fn new(key: usize, p: CollectionPointInput) -> Self {
        Self {
            key,
            name: text(p.name),
            address: text(p.address),
            latitude: number(p.latitude),
            longitude: number(p.longitude),
            schedule: optional(p.schedule),
            description: optional(p.description),
        }
    }

    pub fn read(self, index: usize, bad: &mut BTreeMap<String, String>) -> CollectionPointInput {
        let key = |field| format!("collection_points.{index}.{field}");
        CollectionPointInput {
            name: self.name.get_untracked(),
            address: self.address.get_untracked(),
            latitude: parse_number(self.latitude, key("latitude"), bad),
            longitude: parse_number(self.longitude, key("longitude"), bad),
            schedule: text_opt(self.schedule),
            description: text_opt(self.description),
        }
    }
}
