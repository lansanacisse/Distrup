//! Données de démonstration, entièrement fictives hormis les villes.

use crate::{Association, Category, City, Report, Suggestion};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Fixtures {
    pub cities: Vec<City>,
    pub categories: Vec<Category>,
    pub associations: Vec<Association>,
    #[serde(default)]
    pub suggestions: Vec<Suggestion>,
    #[serde(default)]
    pub reports: Vec<Report>,
}

impl Fixtures {
    /// Charge `fixtures/demo.json`, inclus à la compilation.
    pub fn demo() -> Self {
        let mut data: Self = serde_json::from_str(include_str!("../../../fixtures/demo.json"))
            .expect("fixtures/demo.json est contrôlé par les tests");
        for city in &mut data.cities {
            city.association_count = data
                .associations
                .iter()
                .filter(|a| a.status.is_public() && a.city.id == city.id)
                .count() as i64;
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssociationInput, Form};
    use std::collections::HashSet;

    #[test]
    fn covers_the_expected_cities() {
        let data = Fixtures::demo();
        for slug in ["nancy", "paris", "lyon", "lille", "strasbourg"] {
            let city = data.cities.iter().find(|c| c.slug == slug).unwrap();
            assert!(city.association_count > 0, "{slug}");
            assert!(!city.postal_codes.is_empty(), "{slug}");
        }
    }

    #[test]
    fn every_association_is_fictional_and_valid() {
        let data = Fixtures::demo();
        let cities: HashSet<_> = data
            .cities
            .iter()
            .map(|c| (c.id, &c.name, &c.slug))
            .collect();
        let mut slugs = HashSet::new();
        for a in &data.associations {
            assert!(a.is_demo, "{} doit être marquée fictive", a.slug);
            assert!(
                a.website
                    .as_deref()
                    .is_none_or(|w| w.starts_with("https://example.org/")),
                "{} : seul example.org est permis",
                a.slug
            );
            assert!(slugs.insert(&a.slug), "doublon {}", a.slug);
            assert!(cities.contains(&(a.city.id, &a.city.name, &a.city.slug)));
            if let Err(errors) = AssociationInput::from(a).checked() {
                panic!("{} : {errors:?}", a.slug);
            }
        }
    }
}
