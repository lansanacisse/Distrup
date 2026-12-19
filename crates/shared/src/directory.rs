//! Données de l'annuaire, telles que lues par les clients.

use chrono::{DateTime, NaiveTime, Utc};
use distrup_domain::{AssociationStatus, DistributionKind, Frequency};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct City {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub postal_codes: Vec<String>,
    #[serde(default)]
    pub region: Option<String>,
    /// Nombre d'associations publiées.
    #[serde(default)]
    pub association_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CityRef {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Distribution {
    pub id: Uuid,
    pub title: String,
    pub kind: DistributionKind,
    #[serde(default)]
    pub frequency: Option<Frequency>,
    #[serde(default)]
    pub description: Option<String>,
    /// Horaires en texte libre (« Jeudi, 18h - 20h »).
    #[serde(default)]
    pub schedule: Option<String>,
    #[serde(default)]
    pub access_conditions: Option<String>,
    /// Denrées habituellement proposées.
    #[serde(default)]
    pub products: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpeningHour {
    /// Jour ISO : 1 = lundi, 7 = dimanche.
    pub weekday: i16,
    pub opening_time: NaiveTime,
    pub closing_time: NaiveTime,
}

impl OpeningHour {
    pub fn weekday_label(&self) -> &'static str {
        weekday_label(self.weekday)
    }

    /// « 18h - 20h30 ».
    pub fn range_label(&self) -> String {
        format!(
            "{} - {}",
            time_label(self.opening_time),
            time_label(self.closing_time)
        )
    }
}

pub fn weekday_label(weekday: i16) -> &'static str {
    match weekday {
        1 => "Lundi",
        2 => "Mardi",
        3 => "Mercredi",
        4 => "Jeudi",
        5 => "Vendredi",
        6 => "Samedi",
        7 => "Dimanche",
        _ => "",
    }
}

fn time_label(time: NaiveTime) -> String {
    let text = time.format("%-Hh%M").to_string();
    match text.strip_suffix("00") {
        Some(hour) => hour.to_owned(),
        None => text,
    }
}

/// Lieu où déposer des dons alimentaires.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionPoint {
    pub id: Uuid,
    pub name: String,
    pub address: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub schedule: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// Point de collecte accompagné de l'association qui le gère.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionPointEntry {
    #[serde(flatten)]
    pub point: CollectionPoint,
    pub association_name: String,
    pub association_slug: String,
    pub city: CityRef,
    #[serde(default)]
    pub is_demo: bool,
}

/// Distribution accompagnée de l'association qui l'organise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DistributionEntry {
    #[serde(flatten)]
    pub distribution: Distribution,
    pub association_name: String,
    pub association_slug: String,
    pub city: CityRef,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Association {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub city: CityRef,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub logo_url: Option<String>,
    pub status: AssociationStatus,
    /// Fiche fictive servant à la démonstration.
    #[serde(default)]
    pub is_demo: bool,
    #[serde(default)]
    pub verified_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub distributions: Vec<Distribution>,
    #[serde(default)]
    pub opening_hours: Vec<OpeningHour>,
    #[serde(default)]
    pub collection_points: Vec<CollectionPoint>,
}

impl Association {
    /// « 1 rue de l'Exemple, 54000 Nancy ».
    pub fn full_address(&self) -> String {
        let town = match &self.postal_code {
            Some(code) => format!("{code} {}", self.city.name),
            None => self.city.name.clone(),
        };
        match &self.address {
            // Les données historiques contiennent parfois déjà la ville.
            Some(address) if address.contains(&self.city.name) => address.clone(),
            Some(address) => format!("{address}, {town}"),
            None => town,
        }
    }

    /// Types d'aide proposés, sans doublon.
    pub fn kinds(&self) -> Vec<DistributionKind> {
        DistributionKind::ALL
            .iter()
            .copied()
            .filter(|kind| self.distributions.iter().any(|d| d.kind == *kind))
            .collect()
    }

    /// Résumé des horaires pour les cartes de l'annuaire.
    pub fn schedule_summary(&self) -> Option<String> {
        self.distributions
            .iter()
            .find_map(|d| d.schedule.clone())
            .or_else(|| {
                let hour = self.opening_hours.first()?;
                Some(format!("{}, {}", hour.weekday_label(), hour.range_label()))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hour_labels() {
        let hour = OpeningHour {
            weekday: 4,
            opening_time: NaiveTime::from_hms_opt(18, 0, 0).unwrap(),
            closing_time: NaiveTime::from_hms_opt(20, 30, 0).unwrap(),
        };
        assert_eq!(hour.weekday_label(), "Jeudi");
        assert_eq!(hour.range_label(), "18h - 20h30");
    }
}
