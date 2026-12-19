//! Aperçu de l'administration : une copie des fixtures en mémoire.
//!
//! Rien n'est persistant et rien n'apparaît sur le site public. Un
//! rechargement de la page rétablit l'état initial.

use super::{Reply, directory::DIRECTORY, local, not_found, time};
use distrup_domain::{AssociationStatus, ReportStatus, SuggestionStatus, text::search_key};
use distrup_shared::{
    ApiError, Association, AssociationInput, AssociationQuery, AuditEntry, City, CityInput,
    CityRef, CollectionPoint, Dashboard, Distribution, Fixtures, Page, Report, Suggestion,
};
use std::{cell::RefCell, collections::BTreeMap};
use uuid::Uuid;

struct Store {
    data: Fixtures,
    audit: Vec<AuditEntry>,
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store { data: DIRECTORY.clone(), audit: Vec::new() });
}

impl Store {
    fn log(&mut self, action: &str, entity_type: &str, id: Uuid) {
        self.audit.insert(
            0,
            AuditEntry {
                id: Uuid::new_v4(),
                admin_email: Some("aperçu".into()),
                action: action.into(),
                entity_type: entity_type.into(),
                entity_id: Some(id),
                created_at: time::now(),
            },
        );
    }

    /// Ajoute les contributions saisies sur le site pendant la démonstration.
    fn merge_local(&mut self) {
        for suggestion in local::suggestions() {
            if !self.data.suggestions.iter().any(|s| s.id == suggestion.id) {
                self.data.suggestions.insert(0, suggestion);
            }
        }
        for report in local::reports() {
            if !self.data.reports.iter().any(|r| r.id == report.id) {
                self.data.reports.insert(0, report);
            }
        }
    }
}

fn with<T>(action: impl FnOnce(&mut Store) -> T) -> T {
    STORE.with_borrow_mut(|store| {
        store.merge_local();
        action(store)
    })
}

fn field_error(field: &str, message: &str) -> ApiError {
    ApiError::invalid(BTreeMap::from([(field.to_owned(), message.to_owned())]))
}

pub fn dashboard() -> Dashboard {
    with(|store| {
        let count = |status| {
            let matching = store
                .data
                .associations
                .iter()
                .filter(|a| a.status == status);
            matching.count() as i64
        };
        Dashboard {
            published_associations: count(AssociationStatus::Published),
            pending_associations: count(AssociationStatus::Pending),
            archived_associations: count(AssociationStatus::Archived),
            cities: store.data.cities.len() as i64,
            pending_suggestions: store
                .data
                .suggestions
                .iter()
                .filter(|s| s.status == SuggestionStatus::Pending)
                .count() as i64,
            open_reports: store
                .data
                .reports
                .iter()
                .filter(|r| r.status == ReportStatus::Open)
                .count() as i64,
        }
    })
}

pub fn audit_logs() -> Vec<AuditEntry> {
    with(|store| store.audit.clone())
}

pub fn suggestions() -> Vec<Suggestion> {
    with(|store| {
        let mut list = store.data.suggestions.clone();
        list.sort_by_key(|s| {
            (
                s.status != SuggestionStatus::Pending,
                std::cmp::Reverse(s.created_at),
            )
        });
        list
    })
}

fn review(store: &mut Store, id: Uuid, next: SuggestionStatus) -> Reply<Suggestion> {
    let suggestion = store
        .data
        .suggestions
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(not_found)?;
    if !suggestion.status.can_transition_to(next) {
        return Err(ApiError::new(
            "conflict",
            "Cette suggestion a déjà été traitée.",
        ));
    }
    suggestion.status = next;
    suggestion.reviewed_at = Some(time::now());
    Ok(suggestion.clone())
}

pub fn approve(id: Uuid, city_id: Option<Uuid>) -> Reply<Uuid> {
    with(|store| {
        let known = store.data.suggestions.iter().find(|s| s.id == id);
        let Some(city_id) = city_id.or(known.and_then(|s| s.city_id)) else {
            return Err(field_error(
                "city_id",
                "Cette ville n'est pas dans l'annuaire : ajoutez-la ou choisissez-en une.",
            ));
        };
        let suggestion = review(store, id, SuggestionStatus::Approved)?;
        let draft = AssociationInput::from_suggestion(&suggestion, city_id);
        let association = upsert(store, None, draft)?;
        if let Some(found) = store.data.suggestions.iter_mut().find(|s| s.id == id) {
            found.association_id = Some(association);
        }
        store.log("approve", "suggestion", id);
        Ok(association)
    })
}

pub fn reject(id: Uuid) -> Reply<()> {
    with(|store| {
        review(store, id, SuggestionStatus::Rejected)?;
        store.log("reject", "suggestion", id);
        Ok(())
    })
}

pub fn reports() -> Vec<Report> {
    with(|store| store.data.reports.clone())
}

pub fn resolve_report(id: Uuid) -> Reply<()> {
    with(|store| {
        let report = store
            .data
            .reports
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or_else(not_found)?;
        report.status = ReportStatus::Resolved;
        store.log("resolve", "report", id);
        Ok(())
    })
}

pub fn associations(
    query: &AssociationQuery,
    status: Option<AssociationStatus>,
) -> Page<Association> {
    with(|store| {
        let mut found: Vec<Association> = store
            .data
            .associations
            .iter()
            .filter(|a| status.is_none_or(|s| a.status == s) && query.matches(a))
            .cloned()
            .collect();
        found.sort_by_cached_key(|a| search_key(&a.name));
        Page {
            total: found.len() as i64,
            page: query.page(),
            per_page: query.per_page(),
            items: found
                .into_iter()
                .skip(query.offset() as usize)
                .take(query.per_page() as usize)
                .collect(),
        }
    })
}

pub fn association(id: Uuid) -> Reply<Association> {
    with(|store| {
        let mut all = store.data.associations.iter();
        all.find(|a| a.id == id).cloned().ok_or_else(not_found)
    })
}

pub fn save_association(id: Option<Uuid>, input: AssociationInput) -> Reply<()> {
    with(|store| upsert(store, id, input).map(|_| ()))
}

fn upsert(store: &mut Store, id: Option<Uuid>, input: AssociationInput) -> Reply<Uuid> {
    let city = store
        .data
        .cities
        .iter()
        .find(|c| c.id == input.city_id)
        .ok_or_else(|| field_error("city_id", "Choisissez une ville."))?;
    let city = CityRef {
        id: city.id,
        name: city.name.clone(),
        slug: city.slug.clone(),
    };
    let base = input
        .slug
        .clone()
        .unwrap_or_else(|| distrup_domain::text::slugify(&input.name));
    let taken = |slug: &str| {
        let mut all = store.data.associations.iter();
        all.any(|a| a.slug == slug && Some(a.id) != id)
    };
    let slug = if !taken(&base) {
        base
    } else if input.slug.is_some() {
        return Err(field_error(
            "slug",
            "Cette adresse est déjà utilisée par une autre fiche.",
        ));
    } else {
        format!("{base}-{}", city.slug)
    };
    let previous = store
        .data
        .associations
        .iter()
        .position(|a| Some(a.id) == id);
    let before = previous.map(|index| &store.data.associations[index]);
    let newly_public = input.status.is_public() && !before.is_some_and(|a| a.status.is_public());
    let verified_at = if newly_public || input.mark_verified {
        Some(time::now())
    } else {
        before.and_then(|a| a.verified_at)
    };
    let association = Association {
        id: id.unwrap_or_else(Uuid::new_v4),
        name: input.name,
        slug,
        city,
        description: input.description,
        address: input.address,
        postal_code: input.postal_code,
        latitude: input.latitude,
        longitude: input.longitude,
        phone: input.phone,
        email: input.email,
        website: input.website,
        logo_url: input.logo_url,
        status: input.status,
        is_demo: true,
        verified_at,
        updated_at: time::now(),
        categories: store
            .data
            .categories
            .iter()
            .filter(|c| input.category_ids.contains(&c.id))
            .cloned()
            .collect(),
        distributions: input
            .distributions
            .into_iter()
            .map(|d| Distribution {
                id: Uuid::new_v4(),
                title: d.title,
                kind: d.kind,
                frequency: d.frequency,
                description: d.description,
                schedule: d.schedule,
                access_conditions: d.access_conditions,
                registration_url: d.registration_url,
                products: d.products,
            })
            .collect(),
        opening_hours: input.opening_hours,
        collection_points: input
            .collection_points
            .into_iter()
            .map(|p| CollectionPoint {
                id: Uuid::new_v4(),
                name: p.name,
                address: p.address,
                latitude: p.latitude,
                longitude: p.longitude,
                schedule: p.schedule,
                description: p.description,
            })
            .collect(),
    };
    let saved = association.id;
    match previous {
        Some(index) => store.data.associations[index] = association,
        None => store.data.associations.push(association),
    }
    let action = if previous.is_some() {
        "update"
    } else {
        "create"
    };
    store.log(action, "association", saved);
    Ok(saved)
}

pub fn archive_association(id: Uuid) -> Reply<()> {
    with(|store| {
        let association = store
            .data
            .associations
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or_else(not_found)?;
        association.status = AssociationStatus::Archived;
        store.log("archive", "association", id);
        Ok(())
    })
}

pub fn cities() -> Vec<City> {
    with(|store| {
        let mut cities = store.data.cities.clone();
        cities.sort_by(|a, b| a.slug.cmp(&b.slug));
        cities
    })
}

pub fn save_city(id: Option<Uuid>, input: CityInput) -> Reply<()> {
    with(|store| {
        let mut others = store.data.cities.iter().filter(|c| Some(c.id) != id);
        if others.any(|c| c.slug == input.slug) {
            return Err(field_error("slug", "Cette ville existe déjà."));
        }
        let saved = id.unwrap_or_else(Uuid::new_v4);
        match store.data.cities.iter_mut().find(|c| c.id == saved) {
            Some(city) => {
                city.name = input.name;
                city.slug = input.slug;
                city.postal_codes = input.postal_codes;
                city.region = input.region;
                let city = CityRef {
                    id: saved,
                    name: city.name.clone(),
                    slug: city.slug.clone(),
                };
                for association in &mut store.data.associations {
                    if association.city.id == saved {
                        association.city = city.clone();
                    }
                }
                store.log("update", "city", saved);
            }
            None => {
                store.data.cities.push(City {
                    id: saved,
                    name: input.name,
                    slug: input.slug,
                    postal_codes: input.postal_codes,
                    region: input.region,
                    association_count: 0,
                });
                store.log("create", "city", saved);
            }
        }
        Ok(())
    })
}
