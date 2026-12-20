//! Données incluses à la compilation : l'annuaire réel publié sur le site
//! statique, et des fiches fictives pour le développement et les tests.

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
    /// Structures réelles : `fixtures/annuaire.json`.
    pub fn directory() -> Self {
        Self::load(include_str!("../../../fixtures/annuaire.json"))
    }

    /// Associations fictives : `fixtures/demo.json`.
    pub fn demo() -> Self {
        Self::load(include_str!("../../../fixtures/demo.json"))
    }

    fn load(json: &str) -> Self {
        serde_json::from_str::<Self>(json)
            .expect("les fixtures sont contrôlées par les tests")
            .counted()
    }

    /// Compte les fiches publiées de chaque ville.
    pub fn counted(mut self) -> Self {
        for city in &mut self.cities {
            city.association_count = self
                .associations
                .iter()
                .filter(|a| a.status.is_public() && a.city.id == city.id)
                .count() as i64;
        }
        self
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
    fn every_published_structure_is_real_sourced_and_valid() {
        let data = Fixtures::directory();
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/annuaire.json")).unwrap();
        let mut slugs = HashSet::new();
        assert!(!data.associations.is_empty());
        for (a, raw) in data
            .associations
            .iter()
            .zip(raw["associations"].as_array().unwrap())
        {
            assert!(!a.is_demo, "{}", a.slug);
            assert!(a.verified_at.is_some(), "{} : date absente", a.slug);
            assert!(slugs.insert(&a.slug), "doublon {}", a.slug);
            assert!(
                data.cities
                    .iter()
                    .any(|c| (c.id, &c.slug) == (a.city.id, &a.city.slug)),
                "{} : ville inconnue",
                a.slug
            );
            let sources = raw["_sources"].as_array().unwrap();
            assert!(!sources.is_empty(), "{} : source absente", a.slug);
            for source in sources {
                let source = source.as_str().unwrap();
                assert!(source.starts_with("https://") && !source.contains("example."));
            }
            if let Err(errors) = AssociationInput::from(a).checked() {
                panic!("{} : {errors:?}", a.slug);
            }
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
