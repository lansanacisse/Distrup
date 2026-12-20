//! Données de l'annuaire, telles que lues par les clients.

use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime, Utc};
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
    /// Page où l'on s'inscrit, en ligne ou en suivant les indications.
    #[serde(default)]
    pub registration_url: Option<String>,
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

/// Prochaine ouverture d'une distribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub date: NaiveDate,
    pub hour: OpeningHour,
}

impl Slot {
    pub fn is_open(&self, now: NaiveDateTime) -> bool {
        self.date == now.date() && self.hour.opening_time <= now.time()
    }
}

/// Jours fériés en France, hors particularités locales.
fn is_public_holiday(date: NaiveDate) -> bool {
    matches!(
        (date.month(), date.day()),
        (1, 1) | (5, 1) | (5, 8) | (7, 14) | (8, 15) | (11, 1) | (11, 11) | (12, 25)
    ) || easter(date.year()).is_some_and(|easter| {
        // Lundi de Pâques, Ascension, lundi de Pentecôte.
        matches!((date - easter).num_days(), 1 | 39 | 50)
    })
}

/// Dimanche de Pâques (calendrier grégorien, algorithme de Butcher).
fn easter(year: i32) -> Option<NaiveDate> {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let n = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    NaiveDate::from_ymd_opt(year, (n / 31) as u32, (n % 31 + 1) as u32)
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

    /// Prochain créneau pas encore terminé, hors jours fériés : beaucoup de
    /// structures ferment, mieux vaut ne rien annoncer. `None` si la distribution n'a pas
    /// lieu chaque semaine : sa date exacte n'est pas connue.
    pub fn next_slot(&self, distribution: &Distribution, now: NaiveDateTime) -> Option<Slot> {
        if !matches!(
            distribution.frequency,
            Some(Frequency::Daily | Frequency::Weekly)
        ) {
            return None;
        }
        // Les créneaux appartiennent à l'association. Si elle organise
        // plusieurs distributions, le texte dit lesquels les concernent.
        let schedule = distribution
            .schedule
            .as_deref()
            .filter(|text| self.distributions.len() > 1 && !text.contains(" au "))
            .map(str::to_lowercase);
        // Assez loin pour sauter deux semaines de suite fériées (Noël, jour de l'An).
        (0..=28).find_map(|days| {
            let date = now.date().checked_add_days(Days::new(days))?;
            if is_public_holiday(date) {
                return None;
            }
            let weekday = date.weekday().number_from_monday() as i16;
            self.opening_hours
                .iter()
                .filter(|hour| hour.weekday == weekday)
                .filter(|hour| days > 0 || hour.closing_time > now.time())
                .filter(|hour| {
                    schedule
                        .as_ref()
                        .is_none_or(|text| text.contains(&hour.weekday_label().to_lowercase()))
                })
                .min_by_key(|hour| hour.opening_time)
                .map(|hour| Slot {
                    date,
                    hour: hour.clone(),
                })
        })
    }

    /// Horaires encore à venir le jour du créneau : « 9h - 12h, 13h30 - 17h ».
    pub fn day_hours(&self, slot: &Slot, now: NaiveDateTime) -> String {
        // Plusieurs distributions : seul le créneau trouvé est certain.
        let whole_day = self.distributions.len() == 1;
        let mut hours: Vec<_> = self
            .opening_hours
            .iter()
            .filter(|hour| **hour == slot.hour || whole_day && hour.weekday == slot.hour.weekday)
            .filter(|hour| slot.date > now.date() || hour.closing_time > now.time())
            .collect();
        hours.sort_by_key(|hour| hour.opening_time);
        let hours: Vec<_> = hours.into_iter().map(OpeningHour::range_label).collect();
        hours.join(", ")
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
    fn next_slot_skips_what_is_over() {
        let data = crate::Fixtures::demo();
        let find = |slug: &str| data.associations.iter().find(|a| a.slug == slug).unwrap();
        // 2026-12-17 est un jeudi.
        let at = |day, hour| {
            NaiveDate::from_ymd_opt(2026, 12, day)
                .unwrap()
                .and_hms_opt(hour, 0, 0)
                .unwrap()
        };
        let a = find("le-panier-lorrain");
        let weekly = &a.distributions[0];
        let slot = a.next_slot(weekly, at(17, 19)).unwrap();
        assert_eq!(slot.date, at(17, 0).date());
        assert!(slot.is_open(at(17, 19)));
        assert!(!slot.is_open(at(17, 9)));
        // Terminée : la semaine suivante, et non le samedi de l'autre distribution.
        let slot = a.next_slot(weekly, at(17, 20)).unwrap();
        assert_eq!(slot.date, at(24, 0).date());
        // Un samedi sur deux : date inconnue.
        assert_eq!(a.next_slot(&a.distributions[1], at(17, 9)), None);
        // « Du lundi au vendredi » couvre aussi le jeudi.
        let a = find("table-ouverte-guillotiere");
        let slot = a.next_slot(&a.distributions[0], at(17, 9)).unwrap();
        assert_eq!(slot.date, at(17, 0).date());
        assert_eq!(
            a.next_slot(&a.distributions[0], at(18, 14)).unwrap().date,
            at(21, 0).date()
        );
    }

    #[test]
    fn next_slot_looks_past_two_holidays_in_a_row() {
        let data = crate::Fixtures::directory();
        let a = data
            .associations
            .iter()
            .find(|a| a.slug == "restos-du-coeur-brest")
            .unwrap();
        // Ouvert le vendredi : Noël et le jour de l'An tombent ce jour-là.
        let now = NaiveDate::from_ymd_opt(2026, 12, 20)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap();
        let slot = a.next_slot(&a.distributions[0], now).unwrap();
        assert_eq!(slot.date, NaiveDate::from_ymd_opt(2027, 1, 8).unwrap());
    }

    #[test]
    fn day_hours_lists_what_remains_of_the_day() {
        let data = crate::Fixtures::directory();
        let a = data
            .associations
            .iter()
            .find(|a| a.slug == "restos-du-coeur-nancy-patton")
            .unwrap();
        let hours = |day, hour| {
            let now = NaiveDate::from_ymd_opt(2026, 12, day)
                .unwrap()
                .and_hms_opt(hour, 0, 0)
                .unwrap();
            let slot = a.next_slot(&a.distributions[0], now).unwrap();
            a.day_hours(&slot, now)
        };
        // Dimanche, puis lundi matin et lundi après-midi.
        assert_eq!(hours(20, 10), "8h30 - 12h, 13h30 - 18h");
        assert_eq!(hours(21, 10), "8h30 - 12h, 13h30 - 18h");
        assert_eq!(hours(21, 13), "13h30 - 18h");
    }

    #[test]
    fn next_slot_skips_public_holidays() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert_eq!(easter(2026), Some(day(2026, 4, 5)));
        assert_eq!(easter(2027), Some(day(2027, 3, 28)));
        assert!(is_public_holiday(day(2027, 3, 29)));
        assert!(is_public_holiday(day(2027, 5, 6)));
        assert!(is_public_holiday(day(2027, 5, 17)));
        assert!(!is_public_holiday(day(2026, 12, 24)));

        let data = crate::Fixtures::directory();
        let a = data
            .associations
            .iter()
            .find(|a| a.slug == "convives-repas-du-soir")
            .unwrap();
        // Jeudi 24 décembre après le service : ni Noël, ni le week-end.
        let now = day(2026, 12, 24).and_hms_opt(21, 0, 0).unwrap();
        let slot = a.next_slot(&a.distributions[0], now).unwrap();
        assert_eq!(slot.date, day(2026, 12, 28));
    }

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
