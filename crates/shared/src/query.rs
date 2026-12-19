//! Recherche dans l'annuaire.
//!
//! [`AssociationQuery`] est à la fois la chaîne de requête de l'API et le
//! filtre appliqué dans le navigateur par la démonstration statique.

use crate::{Association, City};
use distrup_domain::{
    DistributionKind, Frequency,
    text::{city_matches, search_key},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DEFAULT_PER_PAGE: u32 = 9;
pub const MAX_PER_PAGE: u32 = 50;
/// Nombre maximal de favoris résolus en un appel.
pub const MAX_IDS: usize = 100;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssociationQuery {
    /// Texte cherché dans le nom et la description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// Slug de la ville.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Slug de la catégorie.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<DistributionKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<Frequency>,
    /// Identifiants séparés par des virgules (favoris).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ids: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<u32>,
}

impl AssociationQuery {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).clamp(1, 100_000)
    }

    pub fn per_page(&self) -> u32 {
        self.per_page
            .unwrap_or(DEFAULT_PER_PAGE)
            .clamp(1, MAX_PER_PAGE)
    }

    pub fn offset(&self) -> u32 {
        (self.page() - 1) * self.per_page()
    }

    /// Texte cherché, normalisé ; `None` s'il est vide.
    pub fn search(&self) -> Option<String> {
        self.q
            .as_deref()
            .map(search_key)
            .filter(|key| !key.is_empty())
    }

    /// Identifiants demandés. Les valeurs illisibles sont ignorées.
    pub fn id_list(&self) -> Option<Vec<Uuid>> {
        self.ids.as_deref().map(|ids| {
            ids.split(',')
                .filter_map(|id| id.trim().parse().ok())
                .take(MAX_IDS)
                .collect()
        })
    }

    pub fn matches(&self, association: &Association) -> bool {
        let text_ok = self.search().is_none_or(|key| {
            search_key(&format!(
                "{} {}",
                association.name,
                association.description.as_deref().unwrap_or_default()
            ))
            .contains(&key)
        });
        text_ok
            && self
                .city
                .as_ref()
                .is_none_or(|slug| association.city.slug == *slug)
            && self
                .category
                .as_ref()
                .is_none_or(|slug| association.categories.iter().any(|c| c.slug == *slug))
            && self
                .kind
                .is_none_or(|kind| association.distributions.iter().any(|d| d.kind == kind))
            && self.frequency.is_none_or(|frequency| {
                association
                    .distributions
                    .iter()
                    .any(|d| d.frequency == Some(frequency))
            })
            && self
                .id_list()
                .is_none_or(|ids| ids.contains(&association.id))
    }

    /// Filtre, trie par nom et pagine des associations en mémoire.
    /// Seules les fiches publiées sont visibles, comme dans l'API.
    pub fn apply(&self, associations: &[Association]) -> Page<Association> {
        let mut found: Vec<&Association> = associations
            .iter()
            .filter(|a| a.status.is_public() && self.matches(a))
            .collect();
        found.sort_by_cached_key(|a| search_key(&a.name));
        Page {
            total: found.len() as i64,
            page: self.page(),
            per_page: self.per_page(),
            items: found
                .into_iter()
                .skip(self.offset() as usize)
                .take(self.per_page() as usize)
                .cloned()
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: u32,
    pub per_page: u32,
}

impl<T> Page<T> {
    pub fn page_count(&self) -> u32 {
        let per_page = i64::from(self.per_page.max(1));
        u32::try_from((self.total + per_page - 1) / per_page)
            .unwrap_or(u32::MAX)
            .max(1)
    }
}

/// Villes correspondant à un nom ou à un code postal.
pub fn search_cities<'a>(cities: &'a [City], query: &str) -> Vec<&'a City> {
    cities
        .iter()
        .filter(|city| city_matches(&city.name, &city.postal_codes, query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Fixtures;
    use distrup_domain::AssociationStatus;

    fn data() -> Vec<Association> {
        Fixtures::demo().associations
    }

    #[test]
    fn filters_combine() {
        let data = data();
        let all = AssociationQuery::default().apply(&data);
        assert!(all.total > i64::from(DEFAULT_PER_PAGE));

        let query = AssociationQuery {
            city: Some("nancy".into()),
            kind: Some(DistributionKind::Parcel),
            ..Default::default()
        };
        let found = query.apply(&data);
        assert!(found.total >= 1 && found.total < all.total);
        assert!(
            found
                .items
                .iter()
                .all(|a| a.city.slug == "nancy" && a.kinds().contains(&DistributionKind::Parcel))
        );
    }

    #[test]
    fn search_ignores_accents() {
        let data = data();
        let find = |q: &str| {
            AssociationQuery {
                q: Some(q.into()),
                ..Default::default()
            }
            .apply(&data)
            .total
        };
        assert!(find("epicerie") >= 1);
        assert_eq!(find("epicerie"), find("ÉPICERIE"));
        assert_eq!(find("zzzz"), 0);
        assert_eq!(find("   "), find(""));
    }

    #[test]
    fn unpublished_are_never_returned() {
        let mut data = data();
        let hidden = data[0].id;
        data[0].status = AssociationStatus::Pending;
        let query = AssociationQuery {
            ids: Some(hidden.to_string()),
            ..Default::default()
        };
        assert_eq!(query.apply(&data).total, 0);
    }

    #[test]
    fn pagination_covers_everything_once() {
        let data = data();
        let mut seen = Vec::new();
        let mut page = 1;
        loop {
            let result = AssociationQuery {
                page: Some(page),
                per_page: Some(5),
                ..Default::default()
            }
            .apply(&data);
            seen.extend(result.items.iter().map(|a| a.id));
            if page >= result.page_count() {
                break;
            }
            page += 1;
        }
        let total = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), total);
        assert_eq!(total as i64, AssociationQuery::default().apply(&data).total);
    }

    #[test]
    fn bounds_are_enforced() {
        let query = AssociationQuery {
            page: Some(0),
            per_page: Some(10_000),
            ids: Some("x, ,".into()),
            ..Default::default()
        };
        assert_eq!((query.page(), query.per_page()), (1, MAX_PER_PAGE));
        assert_eq!(query.id_list(), Some(vec![]));
    }

    #[test]
    fn empty_page_still_counts_one() {
        let page: Page<u8> = Page {
            items: vec![],
            total: 0,
            page: 1,
            per_page: 9,
        };
        assert_eq!(page.page_count(), 1);
    }
}
