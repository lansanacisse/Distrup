//! Données envoyées par les visiteurs et les administrateurs.
//!
//! Les règles sont déclarées ici une seule fois : le navigateur s'en sert pour
//! guider la saisie, l'API pour refuser ce qui ne convient pas.

use crate::{Association, OpeningHour, Suggestion};
use distrup_domain::{
    AssociationStatus, DistributionKind, Frequency, ReportKind,
    text::{is_slug, slugify, squish, squish_opt},
    validation,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;
use validator::{Validate, ValidationError, ValidationErrors, ValidationErrorsKind};

pub const MAX_NAME: u64 = 200;
pub const MAX_CITY: u64 = 120;
pub const MAX_ADDRESS: u64 = 200;
pub const MAX_SCHEDULE: u64 = 200;
pub const MAX_SUGGESTION_TEXT: u64 = 800;
pub const MAX_DESCRIPTION: u64 = 2000;

fn rule(ok: bool, message: &'static str) -> Result<(), ValidationError> {
    if ok {
        Ok(())
    } else {
        Err(ValidationError::new("format").with_message(message.into()))
    }
}

fn check_not_blank(value: &str) -> Result<(), ValidationError> {
    rule(!value.trim().is_empty(), "Ce champ est obligatoire.")
}

fn check_web_url(value: &str) -> Result<(), ValidationError> {
    rule(
        validation::is_web_url(value),
        "Indiquez une adresse complète, par exemple https://exemple.org.",
    )
}

/// Champ obligatoire : l'absence est signalée avant le format.
fn check_required_web_url(value: &str) -> Result<(), ValidationError> {
    check_not_blank(value)?;
    check_web_url(value)
}

fn check_image_url(value: &str) -> Result<(), ValidationError> {
    rule(
        validation::is_secure_image_url(value),
        "L'image doit avoir une adresse en https://.",
    )
}

fn check_email(value: &str) -> Result<(), ValidationError> {
    rule(
        validation::is_email(value),
        "Cette adresse e-mail n'est pas valide.",
    )
}

fn check_phone(value: &str) -> Result<(), ValidationError> {
    rule(
        validation::is_phone(value),
        "Ce numéro de téléphone n'est pas valide.",
    )
}

fn check_postal_code(value: &str) -> Result<(), ValidationError> {
    rule(
        validation::is_postal_code(value),
        "Un code postal comporte cinq chiffres.",
    )
}

fn check_postal_codes(values: &[String]) -> Result<(), ValidationError> {
    values.iter().try_for_each(|value| check_postal_code(value))
}

fn check_slug(value: &str) -> Result<(), ValidationError> {
    rule(
        is_slug(value),
        "Utilisez des minuscules sans accent, des chiffres et des tirets.",
    )
}

fn check_latitude(value: f64) -> Result<(), ValidationError> {
    rule(
        validation::is_latitude(value),
        "La latitude va de -90 à 90.",
    )
}

fn check_longitude(value: f64) -> Result<(), ValidationError> {
    rule(
        validation::is_longitude(value),
        "La longitude va de -180 à 180.",
    )
}

fn check_hours(values: &[OpeningHour]) -> Result<(), ValidationError> {
    rule(
        values
            .iter()
            .all(|h| (1..=7).contains(&h.weekday) && h.opening_time < h.closing_time),
        "L'heure de fermeture doit suivre l'heure d'ouverture.",
    )
}

/// Aplatit les erreurs de `validator` en un message par champ. Les champs
/// imbriqués sont nommés `distributions.0.title`.
pub fn field_errors(errors: &ValidationErrors) -> BTreeMap<String, String> {
    fn walk(errors: &ValidationErrors, prefix: &str, out: &mut BTreeMap<String, String>) {
        for (field, kind) in errors.errors() {
            let path = format!("{prefix}{field}");
            match kind {
                ValidationErrorsKind::Field(list) => {
                    if let Some(error) = list.first() {
                        let message = match (&error.message, error.code.as_ref()) {
                            (Some(message), _) => message.to_string(),
                            (None, "length") => "Ce champ est trop long.".into(),
                            _ => "Cette valeur ne convient pas.".into(),
                        };
                        out.insert(path, message);
                    }
                }
                ValidationErrorsKind::Struct(inner) => walk(inner, &format!("{path}."), out),
                ValidationErrorsKind::List(list) => {
                    for (index, inner) in list {
                        walk(inner, &format!("{path}.{index}."), out);
                    }
                }
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(errors, "", &mut out);
    out
}

/// Formulaire nettoyé puis validé.
pub trait Form: Validate + Sized {
    /// Retire les espaces superflus et transforme les champs vides en `None`.
    fn clean(self) -> Self;

    fn checked(self) -> Result<Self, BTreeMap<String, String>> {
        let form = self.clean();
        match form.validate() {
            Ok(()) => Ok(form),
            Err(errors) => Err(field_errors(&errors)),
        }
    }
}

/// Proposition d'une association absente de l'annuaire.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct SuggestionInput {
    #[validate(custom(function = check_not_blank), length(max = MAX_NAME))]
    pub name: String,
    #[validate(custom(function = check_not_blank), length(max = MAX_CITY))]
    pub city: String,
    #[validate(length(max = MAX_ADDRESS))]
    pub address: Option<String>,
    #[validate(length(max = MAX_SCHEDULE))]
    pub schedule: Option<String>,
    #[validate(length(max = MAX_SUGGESTION_TEXT))]
    pub description: Option<String>,
    #[validate(custom(function = check_web_url))]
    pub website: Option<String>,
    #[validate(custom(function = check_email))]
    pub contact_email: Option<String>,
    /// Page permettant de vérifier les informations.
    #[validate(custom(function = check_required_web_url))]
    pub source_url: String,
    /// Champ piège, invisible : seul un robot le remplit.
    pub nickname: Option<String>,
}

impl Form for SuggestionInput {
    fn clean(self) -> Self {
        Self {
            name: squish(&self.name),
            city: squish(&self.city),
            address: squish_opt(self.address.as_deref()),
            schedule: squish_opt(self.schedule.as_deref()),
            description: squish_opt(self.description.as_deref()),
            website: squish_opt(self.website.as_deref()),
            contact_email: squish_opt(self.contact_email.as_deref()),
            source_url: squish(&self.source_url),
            nickname: squish_opt(self.nickname.as_deref()),
        }
    }
}

/// Signalement d'une information incorrecte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct ReportInput {
    /// Slug de l'association concernée.
    #[validate(custom(function = check_not_blank), length(max = 120))]
    pub association: String,
    pub kind: ReportKind,
    #[validate(length(
        min = 10,
        max = MAX_SUGGESTION_TEXT,
        message = "Décrivez l'erreur en 10 à 800 caractères."
    ))]
    pub message: String,
    #[serde(default)]
    #[validate(custom(function = check_email))]
    pub contact_email: Option<String>,
    #[serde(default)]
    pub nickname: Option<String>,
}

impl Form for ReportInput {
    fn clean(self) -> Self {
        Self {
            association: squish(&self.association),
            message: squish(&self.message),
            contact_email: squish_opt(self.contact_email.as_deref()),
            nickname: squish_opt(self.nickname.as_deref()),
            ..self
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct CityInput {
    #[validate(custom(function = check_not_blank), length(max = MAX_CITY))]
    pub name: String,
    #[validate(custom(function = check_slug))]
    pub slug: String,
    #[validate(length(max = 60), custom(function = check_postal_codes))]
    pub postal_codes: Vec<String>,
    #[validate(length(max = 120))]
    pub region: Option<String>,
}

impl Form for CityInput {
    fn clean(self) -> Self {
        let name = squish(&self.name);
        let slug = squish(&self.slug);
        Self {
            slug: if slug.is_empty() {
                slugify(&name)
            } else {
                slug
            },
            name,
            postal_codes: self
                .postal_codes
                .iter()
                .map(|code| squish(code))
                .filter(|code| !code.is_empty())
                .collect(),
            region: squish_opt(self.region.as_deref()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct DistributionInput {
    #[validate(custom(function = check_not_blank), length(max = MAX_NAME))]
    pub title: String,
    pub kind: DistributionKind,
    #[serde(default)]
    pub frequency: Option<Frequency>,
    #[serde(default)]
    #[validate(length(max = MAX_DESCRIPTION))]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(length(max = MAX_SCHEDULE))]
    pub schedule: Option<String>,
    #[serde(default)]
    #[validate(length(max = 500))]
    pub access_conditions: Option<String>,
    #[serde(default)]
    #[validate(custom(function = check_web_url))]
    pub registration_url: Option<String>,
    #[serde(default)]
    #[validate(length(max = 30))]
    pub products: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct CollectionPointInput {
    #[validate(custom(function = check_not_blank), length(max = MAX_NAME))]
    pub name: String,
    #[validate(custom(function = check_not_blank), length(max = MAX_ADDRESS))]
    pub address: String,
    #[validate(custom(function = check_latitude))]
    pub latitude: Option<f64>,
    #[validate(custom(function = check_longitude))]
    pub longitude: Option<f64>,
    #[validate(length(max = MAX_SCHEDULE))]
    pub schedule: Option<String>,
    #[validate(length(max = MAX_DESCRIPTION))]
    pub description: Option<String>,
}

/// Fiche complète. Les distributions, horaires et points de collecte font
/// partie de la fiche : ils sont enregistrés avec elle, en une transaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct AssociationInput {
    #[validate(custom(function = check_not_blank), length(max = MAX_NAME))]
    pub name: String,
    /// Déduit du nom et de la ville s'il est absent.
    #[serde(default)]
    #[validate(custom(function = check_slug))]
    pub slug: Option<String>,
    pub city_id: Uuid,
    #[serde(default)]
    #[validate(length(max = MAX_DESCRIPTION))]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(length(max = MAX_ADDRESS))]
    pub address: Option<String>,
    #[serde(default)]
    #[validate(custom(function = check_postal_code))]
    pub postal_code: Option<String>,
    #[serde(default)]
    #[validate(custom(function = check_latitude))]
    pub latitude: Option<f64>,
    #[serde(default)]
    #[validate(custom(function = check_longitude))]
    pub longitude: Option<f64>,
    #[serde(default)]
    #[validate(custom(function = check_phone))]
    pub phone: Option<String>,
    #[serde(default)]
    #[validate(custom(function = check_email))]
    pub email: Option<String>,
    #[serde(default)]
    #[validate(custom(function = check_web_url))]
    pub website: Option<String>,
    #[serde(default)]
    #[validate(custom(function = check_image_url))]
    pub logo_url: Option<String>,
    pub status: AssociationStatus,
    #[serde(default)]
    pub is_demo: bool,
    /// Atteste que les informations viennent d'être vérifiées. Implicite à la
    /// première publication.
    #[serde(default)]
    pub mark_verified: bool,
    #[serde(default)]
    #[validate(length(max = 20))]
    pub category_ids: Vec<Uuid>,
    #[serde(default)]
    #[validate(length(max = 30), nested)]
    pub distributions: Vec<DistributionInput>,
    #[serde(default)]
    #[validate(length(max = 42), custom(function = check_hours))]
    pub opening_hours: Vec<OpeningHour>,
    #[serde(default)]
    #[validate(length(max = 30), nested)]
    pub collection_points: Vec<CollectionPointInput>,
}

impl AssociationInput {
    pub fn empty(city_id: Uuid) -> Self {
        Self {
            name: String::new(),
            slug: None,
            city_id,
            description: None,
            address: None,
            postal_code: None,
            latitude: None,
            longitude: None,
            phone: None,
            email: None,
            website: None,
            logo_url: None,
            status: AssociationStatus::Pending,
            is_demo: false,
            mark_verified: false,
            category_ids: vec![],
            distributions: vec![],
            opening_hours: vec![],
            collection_points: vec![],
        }
    }
}

impl AssociationInput {
    /// Brouillon tiré d'une suggestion acceptée. Les horaires proposés sont
    /// joints à la description : au relecteur de les vérifier et de les saisir.
    pub fn from_suggestion(suggestion: &Suggestion, city_id: Uuid) -> Self {
        let schedule = suggestion
            .schedule
            .as_ref()
            .map(|schedule| format!("Horaires proposés : {schedule}"));
        let parts: Vec<String> = [suggestion.description.clone(), schedule]
            .into_iter()
            .flatten()
            .collect();
        Self {
            name: suggestion.name.clone(),
            description: Some(parts.join("\n")).filter(|text| !text.is_empty()),
            address: suggestion.address.clone(),
            website: suggestion.website.clone(),
            ..Self::empty(city_id)
        }
    }
}

impl Form for AssociationInput {
    fn clean(self) -> Self {
        Self {
            name: squish(&self.name),
            slug: squish_opt(self.slug.as_deref()),
            description: squish_opt(self.description.as_deref()),
            address: squish_opt(self.address.as_deref()),
            postal_code: squish_opt(self.postal_code.as_deref()),
            phone: squish_opt(self.phone.as_deref()),
            email: squish_opt(self.email.as_deref()),
            website: squish_opt(self.website.as_deref()),
            logo_url: squish_opt(self.logo_url.as_deref()),
            distributions: self
                .distributions
                .into_iter()
                .map(|d| DistributionInput {
                    title: squish(&d.title),
                    description: squish_opt(d.description.as_deref()),
                    schedule: squish_opt(d.schedule.as_deref()),
                    access_conditions: squish_opt(d.access_conditions.as_deref()),
                    registration_url: squish_opt(d.registration_url.as_deref()),
                    products: d
                        .products
                        .iter()
                        .map(|p| squish(p))
                        .filter(|p| !p.is_empty())
                        .collect(),
                    ..d
                })
                .collect(),
            collection_points: self
                .collection_points
                .into_iter()
                .map(|p| CollectionPointInput {
                    name: squish(&p.name),
                    address: squish(&p.address),
                    schedule: squish_opt(p.schedule.as_deref()),
                    description: squish_opt(p.description.as_deref()),
                    ..p
                })
                .collect(),
            ..self
        }
    }
}

impl From<&Association> for AssociationInput {
    fn from(a: &Association) -> Self {
        Self {
            name: a.name.clone(),
            slug: Some(a.slug.clone()),
            city_id: a.city.id,
            description: a.description.clone(),
            address: a.address.clone(),
            postal_code: a.postal_code.clone(),
            latitude: a.latitude,
            longitude: a.longitude,
            phone: a.phone.clone(),
            email: a.email.clone(),
            website: a.website.clone(),
            logo_url: a.logo_url.clone(),
            status: a.status,
            is_demo: a.is_demo,
            mark_verified: false,
            category_ids: a.categories.iter().map(|c| c.id).collect(),
            distributions: a
                .distributions
                .iter()
                .cloned()
                .map(|d| DistributionInput {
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
            opening_hours: a.opening_hours.clone(),
            collection_points: a
                .collection_points
                .iter()
                .cloned()
                .map(|p| CollectionPointInput {
                    name: p.name,
                    address: p.address,
                    latitude: p.latitude,
                    longitude: p.longitude,
                    schedule: p.schedule,
                    description: p.description,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suggestion() -> SuggestionInput {
        SuggestionInput {
            name: "  Épicerie   du campus ".into(),
            city: "Nancy".into(),
            website: Some("  ".into()),
            source_url: "https://example.org/horaires".into(),
            ..Default::default()
        }
    }

    #[test]
    fn suggestion_is_cleaned() {
        let form = suggestion().checked().unwrap();
        assert_eq!(form.name, "Épicerie du campus");
        assert_eq!(form.website, None);
    }

    #[test]
    fn suggestion_errors_name_the_field() {
        let errors = SuggestionInput {
            name: " ".into(),
            website: Some("javascript:alert(1)".into()),
            contact_email: Some("pas-un-email".into()),
            source_url: String::new(),
            ..suggestion()
        }
        .checked()
        .unwrap_err();
        let fields: Vec<_> = errors.keys().map(String::as_str).collect();
        assert_eq!(fields, ["contact_email", "name", "source_url", "website"]);
        assert_eq!(errors["name"], "Ce champ est obligatoire.");
        assert_eq!(errors["source_url"], "Ce champ est obligatoire.");
    }

    #[test]
    fn suggestion_length_is_limited() {
        let errors = SuggestionInput {
            description: Some("a".repeat(801)),
            ..suggestion()
        }
        .checked()
        .unwrap_err();
        assert!(errors.contains_key("description"));
    }

    #[test]
    fn nested_errors_have_a_path() {
        let mut form = AssociationInput::empty(Uuid::nil());
        form.name = "Test".into();
        form.distributions.push(DistributionInput {
            title: String::new(),
            kind: DistributionKind::Meal,
            frequency: None,
            description: None,
            schedule: None,
            access_conditions: None,
            registration_url: Some("javascript:alert(1)".into()),
            products: vec![],
        });
        form.collection_points.push(CollectionPointInput {
            name: "Accueil".into(),
            address: "1 rue de l'Exemple".into(),
            latitude: Some(120.0),
            ..Default::default()
        });
        let errors = form.checked().unwrap_err();
        assert!(errors.contains_key("distributions.0.title"), "{errors:?}");
        assert!(errors.contains_key("distributions.0.registration_url"));
        assert!(errors.contains_key("collection_points.0.latitude"));
    }

    #[test]
    fn city_slug_is_derived() {
        let city = CityInput {
            name: "Clermont-Ferrand".into(),
            postal_codes: vec!["63000".into(), " ".into()],
            ..Default::default()
        }
        .checked()
        .unwrap();
        assert_eq!(city.slug, "clermont-ferrand");
        assert_eq!(city.postal_codes, ["63000"]);
        let bad = CityInput {
            postal_codes: vec!["630".into()],
            ..city
        };
        assert!(bad.checked().is_err());
    }
}
