//! Conversion des documents Firestore vers le nouveau modèle.
//!
//! Les documents étaient saisis à la main dans la console Firebase : la
//! lecture est tolérante, et tout ce qui est écarté est signalé.

use chrono::{DateTime, NaiveTime, Utc};
use distrup_domain::{
    AssociationStatus, DistributionKind, Frequency, SuggestionStatus,
    text::{is_slug, search_key, slugify},
    validation::is_secure_image_url,
};
use distrup_shared::{
    AssociationInput, DistributionInput, Form, OpeningHour, SuggestionInput, weekday_label,
};
use serde_json::Value;
use uuid::Uuid;

/// Contenu d'un export, ou d'un fichier `firebase/data/<ville>.json`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Export {
    /// Format des fichiers par ville.
    pub city: Option<Value>,
    /// Format de `export.js` : documents indexés par identifiant.
    pub cities: serde_json::Map<String, Value>,
    pub associations: serde_json::Map<String, Value>,
    pub suggestions: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyCity {
    pub slug: String,
    pub name: String,
}

#[derive(Debug)]
pub struct Converted<T> {
    pub value: T,
    pub warnings: Vec<String>,
}

type Checked<T> = Result<T, Vec<String>>;

fn text(doc: &Value, key: &str) -> Option<String> {
    let value = doc.get(key)?.as_str()?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

pub fn city(id: Option<&str>, doc: &Value) -> Checked<LegacyCity> {
    let name = text(doc, "name").ok_or_else(|| vec!["nom de ville manquant".to_owned()])?;
    let slug = text(doc, "slug").unwrap_or_else(|| slugify(&name));
    if !is_slug(&slug) || id.is_some_and(|id| id != slug) {
        return Err(vec![format!("slug de ville invalide : « {slug} »")]);
    }
    Ok(LegacyCity { slug, name })
}

/// Ville à laquelle l'association se rattache.
pub fn city_of(doc: &Value) -> Option<LegacyCity> {
    let slug = text(doc, "city_slug")?;
    let name = text(doc, "city_name")?;
    is_slug(&slug).then_some(LegacyCity { slug, name })
}

fn frequency(doc: &Value) -> Option<Frequency> {
    text(doc, "frequency")?.parse().ok()
}

/// Jour et heure prioritaires, sinon texte libre (règle de l'application
/// Flutter).
fn schedule(day: Option<String>, time: Option<String>, free: Option<String>) -> Option<String> {
    let parts: Vec<String> = [day, time].into_iter().flatten().collect();
    if parts.is_empty() {
        free
    } else {
        Some(parts.join(", "))
    }
}

fn weekday(day: &str) -> Option<i16> {
    let key = search_key(day);
    (1..=7).find(|n| search_key(weekday_label(*n)) == key)
}

/// « 16h30 », « 18h », « 18:00 ».
fn clock(text: &str) -> Option<NaiveTime> {
    let text = text.trim().to_lowercase().replace(':', "h");
    let (hours, minutes) = text.split_once('h')?;
    let minutes = match minutes.trim() {
        "" => 0,
        minutes => minutes.parse().ok()?,
    };
    NaiveTime::from_hms_opt(hours.trim().parse().ok()?, minutes, 0)
}

/// Créneau exploitable, uniquement si le jour et les deux heures sont clairs.
fn opening_hour(day: Option<&str>, time: Option<&str>) -> Option<OpeningHour> {
    let time = time?.replace(['–', '—'], "-");
    let (start, end) = time.split_once('-')?;
    let hour = OpeningHour {
        weekday: weekday(day?)?,
        opening_time: clock(start)?,
        closing_time: clock(end)?,
    };
    (hour.opening_time < hour.closing_time).then_some(hour)
}

/// L'ancien schéma n'avait pas de type d'aide : il est deviné à partir du
/// texte, et la déduction est toujours signalée.
fn guess_kind(name: &str, description: &str) -> DistributionKind {
    let key = search_key(&format!("{name} {description}"));
    let has = |words: &[&str]| words.iter().any(|word| key.contains(word));
    if has(&["epicerie"]) {
        DistributionKind::Grocery
    } else if has(&["colis", "panier"]) {
        DistributionKind::Parcel
    } else if has(&["repas", "food truck", "cantine", "soupe"]) {
        DistributionKind::Meal
    } else {
        DistributionKind::Parcel
    }
}

/// Champs du schéma historique (`firebase/schema.js`).
const KNOWN_FIELDS: [&str; 16] = [
    "name",
    "city_slug",
    "city_name",
    "is_verified",
    "frequency",
    "description",
    "address",
    "zip_code",
    "latitude",
    "longitude",
    "day_of_week",
    "time",
    "schedule",
    "image",
    "website",
    "products",
];

/// `publish_verified` reprend `is_verified` tel quel. Par défaut, tout arrive
/// en attente : la date réelle de vérification n'était pas enregistrée.
pub fn association(
    doc: &Value,
    city_id: Uuid,
    publish_verified: bool,
) -> Checked<Converted<AssociationInput>> {
    let mut warnings = Vec::new();
    for key in doc.as_object().into_iter().flat_map(|object| object.keys()) {
        // Les clés « _sources » et « _note » n'ont jamais été importées.
        if !key.starts_with('_') && !KNOWN_FIELDS.contains(&key.as_str()) {
            warnings.push(format!("champ inconnu ignoré : « {key} »"));
        }
    }

    let mut input = AssociationInput::empty(city_id);
    input.name = text(doc, "name").unwrap_or_default();
    input.description = text(doc, "description");
    input.address = text(doc, "address");
    input.website = text(doc, "website");
    input.postal_code = text(doc, "zip_code").or_else(|| {
        // Un nombre a perdu le zéro initial des départements 01 à 09.
        let code = doc.get("zip_code")?.as_u64()?;
        Some(format!("{code:05}"))
    });
    input.latitude = doc.get("latitude").and_then(Value::as_f64);
    input.longitude = doc.get("longitude").and_then(Value::as_f64);
    if input.latitude.is_some() != input.longitude.is_some() {
        warnings.push("coordonnées incomplètes, ignorées".into());
        (input.latitude, input.longitude) = (None, None);
    }
    input.logo_url = text(doc, "image");
    if let Some(url) = input.logo_url.take_if(|url| !is_secure_image_url(url)) {
        warnings.push(format!("image ignorée : « {url} »"));
    }
    let verified = doc.get("is_verified") == Some(&Value::Bool(true));
    if verified && publish_verified {
        input.status = AssociationStatus::Published;
    }

    let (day, time) = (text(doc, "day_of_week"), text(doc, "time"));
    if frequency(doc) == Some(Frequency::Weekly) {
        input
            .opening_hours
            .extend(opening_hour(day.as_deref(), time.as_deref()));
    }
    let products: Vec<String> = doc
        .get("products")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|product| product.as_str().map(str::to_owned))
        .collect();
    let schedule = schedule(day, time, text(doc, "schedule"));
    if schedule.is_some() || frequency(doc).is_some() || !products.is_empty() {
        let kind = guess_kind(
            &input.name,
            input.description.as_deref().unwrap_or_default(),
        );
        warnings.push(format!(
            "type d'aide déduit du texte, à vérifier : {}",
            kind.label()
        ));
        input.distributions.push(DistributionInput {
            title: "Distribution alimentaire".into(),
            kind,
            frequency: frequency(doc),
            description: None,
            schedule,
            access_conditions: None,
            registration_url: None,
            products,
        });
    }

    match input.checked() {
        Ok(value) => Ok(Converted { value, warnings }),
        Err(errors) => Err(errors
            .into_iter()
            .map(|(field, message)| format!("{field} : {message}"))
            .collect()),
    }
}

#[derive(Debug)]
pub struct LegacySuggestion {
    pub input: SuggestionInput,
    pub status: SuggestionStatus,
    pub created_at: DateTime<Utc>,
}

/// L'identifiant anonyme de l'auteur (`uid`) n'est volontairement pas repris.
pub fn suggestion(doc: &Value) -> Checked<LegacySuggestion> {
    let frequency = frequency(doc).map(|f| f.label().to_owned());
    let when = schedule(text(doc, "day"), text(doc, "time"), None);
    let input = SuggestionInput {
        name: text(doc, "name").unwrap_or_default(),
        city: text(doc, "city").unwrap_or_default(),
        address: text(doc, "address"),
        schedule: schedule(frequency, when, None),
        description: text(doc, "description"),
        ..Default::default()
    }
    .clean();

    let mut errors = Vec::new();
    if let Err(invalid) = input.clone().checked() {
        // L'ancien formulaire ne demandait pas de source.
        errors.extend(
            invalid
                .into_iter()
                .filter(|(field, _)| field != "source_url")
                .map(|(field, message)| format!("{field} : {message}")),
        );
    }
    let status = text(doc, "status").and_then(|status| status.parse().ok());
    if status.is_none() {
        errors.push("statut manquant ou inconnu".into());
    }
    let created_at = text(doc, "submitted_at").and_then(|date| date.parse().ok());
    if created_at.is_none() {
        errors.push("date d'envoi manquante ou illisible".into());
    }
    match (status, created_at) {
        (Some(status), Some(created_at)) if errors.is_empty() => Ok(LegacySuggestion {
            input,
            status,
            created_at,
        }),
        _ => Err(errors),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn convert(doc: Value) -> Checked<Converted<AssociationInput>> {
        association(&doc, Uuid::nil(), true)
    }

    #[test]
    fn full_document() {
        let Converted { value, warnings } = convert(json!({
            "name": "Les Bruits du Cœur", "is_verified": true, "frequency": "weekly",
            "description": "Food-truck solidaire : repas.", "zip_code": 54000,
            "day_of_week": "Samedi", "time": "16h30 - 18h30", "products": ["Soupe", 3],
            "latitude": 48.69, "longitude": 6, "_sources": ["x"], "extra": 1
        }))
        .unwrap();
        assert_eq!(value.status, AssociationStatus::Published);
        assert_eq!(value.postal_code.as_deref(), Some("54000"));
        assert_eq!(value.longitude, Some(6.0));
        let distribution = &value.distributions[0];
        assert_eq!(distribution.kind, DistributionKind::Meal);
        assert_eq!(
            distribution.schedule.as_deref(),
            Some("Samedi, 16h30 - 18h30")
        );
        assert_eq!(distribution.products, ["Soupe"]);
        assert_eq!(value.opening_hours[0].range_label(), "16h30 - 18h30");
        assert_eq!(warnings.len(), 2, "{warnings:?}");
    }

    #[test]
    fn minimal_document_invents_nothing() {
        let Converted { value, warnings } = convert(json!({"name": "Asso"})).unwrap();
        assert_eq!(value.status, AssociationStatus::Pending);
        assert!(value.distributions.is_empty() && value.opening_hours.is_empty());
        assert!(warnings.is_empty());
    }

    #[test]
    fn leading_zero_is_restored() {
        let found = convert(json!({"name": "A", "zip_code": 6000})).unwrap();
        assert_eq!(found.value.postal_code.as_deref(), Some("06000"));
    }

    #[test]
    fn is_verified_must_be_a_boolean() {
        let found = convert(json!({"name": "A", "is_verified": "true"})).unwrap();
        assert_eq!(found.value.status, AssociationStatus::Pending);
    }

    #[test]
    fn invalid_documents_are_refused() {
        let errors = convert(json!({"website": "javascript:alert(1)"})).unwrap_err();
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    #[test]
    fn unclear_hours_stay_text_only() {
        for time in ["soir", "18h", "20h - 18h", "18h - minuit"] {
            assert_eq!(opening_hour(Some("Mardi"), Some(time)), None, "{time}");
        }
        assert_eq!(opening_hour(Some("1er mardi"), Some("18h - 20h")), None);
    }

    #[test]
    fn suggestions_drop_the_author_id() {
        let found = suggestion(&json!({
            "name": "X", "city": "Nancy", "frequency": "monthly", "day": "Mardi", "time": "18h",
            "uid": "abc", "status": "approved", "submitted_at": "2026-11-20T10:00:00.000Z"
        }))
        .unwrap();
        assert_eq!(
            found.input.schedule.as_deref(),
            Some("Chaque mois, Mardi, 18h")
        );
        assert!(!format!("{found:?}").contains("abc"));
        assert_eq!(suggestion(&json!({"name": "X"})).unwrap_err().len(), 3);
    }
}
