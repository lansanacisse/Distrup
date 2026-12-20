//! Base Supabase : annuaire public et administration. Voir docs/SUPABASE.md.

use super::{Reply, http::unreachable, not_found};
use distrup_domain::{AdminRole, AssociationStatus, text::search_key};
use distrup_shared::{
    AdminSession, ApiError, Association, AssociationInput, AssociationQuery, AuditEntry, City,
    CityInput, Dashboard, Fixtures, LoginInput, Page,
};
use gloo_net::http::{Method, RequestBuilder, Response};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;

// Publiques par conception : les règles d'accès de la base protègent les
// données. Ne jamais mettre ici une clé `sb_secret_`. L'adresse est aussi lue
// par scripts/prerender.mjs et les tests de bout en bout.
const URL: &str = "https://fehjnhipvuamghhvyuni.supabase.co";
const KEY: &str = "sb_publishable_38kmbagSnFSuU8YDTgrUbw_JHzwCZb-";

/// Au-delà, le site s'ouvre avec la copie de l'annuaire qu'il contient.
const PATIENCE_MS: u32 = 3_000;

const ASSOCIATIONS: &str = "/associations?select=*,city:cities(id,name,slug),\
    categories:association_categories(id,name,slug),distributions(*),\
    opening_hours:association_opening_hours(weekday,opening_time,closing_time),\
    collection_points(*)&distributions.order=position&collection_points.order=position\
    &opening_hours.order=weekday,opening_time&order=slug";
const CITIES: &str = "/cities?select=*&order=slug";
const CATEGORIES: &str = "/association_categories?select=*&order=name";

// Annuaire public -------------------------------------------------------------

/// La clé est dans l'adresse plutôt que dans un en-tête : le navigateur
/// s'épargne ainsi une requête préalable.
async fn public<T: DeserializeOwned>(path: &str) -> Reply<T> {
    let signal = web_sys::AbortSignal::timeout_with_u32(PATIENCE_MS);
    let response = RequestBuilder::new(&format!("{URL}/rest/v1{path}&apikey={KEY}"))
        .abort_signal(Some(&signal))
        .send()
        .await
        .map_err(unreachable)?;
    if !response.ok() {
        return Err(refusal(response).await);
    }
    response.json().await.map_err(unreachable)
}

pub async fn directory() -> Reply<Fixtures> {
    let (cities, categories, associations) =
        futures::try_join!(public(CITIES), public(CATEGORIES), public(ASSOCIATIONS))?;
    Ok(Fixtures {
        cities,
        categories,
        associations,
        suggestions: vec![],
        reports: vec![],
    }
    .counted())
}

// Session ---------------------------------------------------------------------

/// Gardée dans l'onglet : elle se termine quand on le ferme.
const SESSION: &str = "distrup.admin";

#[derive(Serialize, Deserialize)]
struct Session {
    access_token: String,
    refresh_token: String,
    /// Secondes depuis 1970.
    expires_at: f64,
    user: User,
}

#[derive(Serialize, Deserialize)]
struct User {
    email: String,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok()?
}

fn stored() -> Option<Session> {
    let raw = storage()?.get_item(SESSION).ok()??;
    serde_json::from_str(&raw).ok()
}

fn store(session: &Session) {
    if let (Some(storage), Ok(raw)) = (storage(), serde_json::to_string(session)) {
        let _ = storage.set_item(SESSION, &raw);
    }
}

fn forget() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(SESSION);
    }
}

fn unauthorized() -> ApiError {
    ApiError::new("unauthorized", "Reconnectez-vous.")
}

async fn open(grant: &str, body: Value) -> Reply<Session> {
    let response = send(
        Method::POST,
        &format!("/auth/v1/token?grant_type={grant}"),
        None,
        Some(body),
    )
    .await?;
    match response.status() {
        200 => {
            let session = response.json().await.map_err(unreachable)?;
            store(&session);
            Ok(session)
        }
        429 => Err(ApiError::new(
            "rate_limited",
            "Trop d'essais. Réessayez dans quelques minutes.",
        )),
        400..500 => Err(unauthorized()),
        _ => Err(ApiError::new(
            "network",
            "Service indisponible. Réessayez plus tard.",
        )),
    }
}

/// Session valide, renouvelée si elle va expirer.
async fn current() -> Reply<Session> {
    let session = stored().ok_or_else(unauthorized)?;
    if session.expires_at > js_sys::Date::now() / 1000.0 + 60.0 {
        return Ok(session);
    }
    let renewed = open(
        "refresh_token",
        json!({ "refresh_token": session.refresh_token }),
    )
    .await;
    if matches!(&renewed, Err(error) if error.code == "unauthorized") {
        forget();
    }
    renewed
}

fn describe(session: Session) -> AdminSession {
    AdminSession {
        email: session.user.email,
        role: AdminRole::Admin,
        csrf_token: String::new(),
    }
}

pub async fn session() -> Reply<AdminSession> {
    current().await.map(describe)
}

pub async fn login(input: LoginInput) -> Reply<AdminSession> {
    let body = json!({ "email": input.email, "password": input.password });
    match open("password", body).await {
        Err(error) if error.code == "unauthorized" => Err(ApiError::new(
            "credentials",
            "E-mail ou mot de passe incorrect.",
        )),
        other => other.map(describe),
    }
}

pub async fn logout() {
    if let Some(session) = stored() {
        let path = "/auth/v1/logout?scope=local";
        let _ = send(Method::POST, path, Some(&session.access_token), None).await;
    }
    forget();
}

// Requêtes d'administration ---------------------------------------------------

async fn send(
    method: Method,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Reply<Response> {
    let mut builder = RequestBuilder::new(&format!("{URL}{path}"))
        .method(method)
        .header("apikey", KEY)
        .header("Prefer", "return=representation");
    if let Some(token) = token {
        builder = builder.header("Authorization", &format!("Bearer {token}"));
    }
    match body {
        Some(body) => builder.json(&body),
        None => builder.build(),
    }
    .map_err(unreachable)?
    .send()
    .await
    .map_err(unreachable)
}

/// Explique un refus de la base.
async fn refusal(response: Response) -> ApiError {
    #[derive(Deserialize)]
    struct Body {
        code: String,
        message: String,
    }
    let status = response.status();
    match response.json::<Body>().await {
        _ if status == 401 => unauthorized(),
        Ok(body) if body.code == "42501" => ApiError::new(
            "forbidden",
            "Ce compte n'a pas les droits d'administration.",
        ),
        Ok(body) if body.code == "23505" => ApiError::new("conflict", body.message),
        Ok(body) => ApiError::new("refused", format!("Refusé par la base : {}", body.message)),
        Err(_) => ApiError::new("network", "Service indisponible. Réessayez plus tard."),
    }
}

async fn rest<T: DeserializeOwned>(method: Method, path: &str, body: Option<Value>) -> Reply<T> {
    let session = current().await?;
    let path = format!("/rest/v1{path}");
    let response = send(method, &path, Some(&session.access_token), body).await?;
    if response.ok() {
        return response.json().await.map_err(unreachable);
    }
    let error = refusal(response).await;
    if error.code == "unauthorized" {
        forget();
    }
    Err(error)
}

/// Modifie une ligne. Les règles d'accès masquent une ligne interdite au lieu
/// de la refuser : zéro ligne touchée est donc un échec.
async fn patch(table: &str, id: Uuid, body: Value) -> Reply<()> {
    let path = format!("/{table}?id=eq.{id}&select=id");
    let touched: Vec<Value> = rest(Method::PATCH, &path, Some(body)).await?;
    touched.first().map(|_| ()).ok_or_else(not_found)
}

async fn all() -> Reply<Vec<Association>> {
    rest(Method::GET, ASSOCIATIONS, None).await
}

pub async fn dashboard() -> Reply<Dashboard> {
    let (associations, cities) = futures::try_join!(all(), cities())?;
    let count = |status| associations.iter().filter(|a| a.status == status).count() as i64;
    Ok(Dashboard {
        published_associations: count(AssociationStatus::Published),
        pending_associations: count(AssociationStatus::Pending),
        archived_associations: count(AssociationStatus::Archived),
        cities: cities.len() as i64,
        ..Default::default()
    })
}

pub async fn audit_logs() -> Reply<Vec<AuditEntry>> {
    #[derive(Deserialize)]
    struct Row {
        admin_id: Option<Uuid>,
        #[serde(flatten)]
        entry: AuditEntry,
    }
    let path = "/audit_logs?select=*&order=created_at.desc&limit=200";
    let rows = rest::<Vec<Row>>(Method::GET, path, None);
    let (rows, associations, cities) = futures::try_join!(rows, all(), cities())?;
    let names: BTreeMap<Uuid, String> = associations
        .into_iter()
        .map(|a| (a.id, a.name))
        .chain(cities.into_iter().map(|c| (c.id, c.name)))
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| AuditEntry {
            admin_email: row.admin_id.map(|_| "Administrateur".into()),
            entity_name: row.entry.entity_id.and_then(|id| names.get(&id).cloned()),
            ..row.entry
        })
        .collect())
}

pub async fn associations(
    query: &AssociationQuery,
    status: Option<AssociationStatus>,
) -> Reply<Page<Association>> {
    let mut found = all().await?;
    found.retain(|a| status.is_none_or(|s| a.status == s) && query.matches(a));
    found.sort_by_cached_key(|a| search_key(&a.name));
    Ok(Page {
        total: found.len() as i64,
        page: query.page(),
        per_page: query.per_page(),
        items: found
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.per_page() as usize)
            .collect(),
    })
}

pub async fn association(id: Uuid) -> Reply<Association> {
    let path = format!("{ASSOCIATIONS}&id=eq.{id}");
    let found: Vec<Association> = rest(Method::GET, &path, None).await?;
    found.into_iter().next().ok_or_else(not_found)
}

fn field_error(field: &str, message: &str) -> ApiError {
    ApiError::invalid(BTreeMap::from([(field.to_owned(), message.to_owned())]))
}

fn slug_taken(error: &ApiError) -> bool {
    error.code == "conflict" && error.message.contains("slug")
}

async fn write(id: Option<Uuid>, input: &AssociationInput, slug: &str) -> Reply<Uuid> {
    let input = AssociationInput {
        slug: Some(slug.to_owned()),
        ..input.clone()
    };
    let body = json!({ "association_id": id, "input": input });
    rest(Method::POST, "/rpc/save_association", Some(body)).await
}

pub async fn save_association(id: Option<Uuid>, input: AssociationInput) -> Reply<()> {
    let base = input
        .slug
        .clone()
        .unwrap_or_else(|| distrup_domain::text::slugify(&input.name));
    let mut saved = write(id, &input, &base).await;
    // Adresse déduite du nom et déjà prise : on la complète avec la ville.
    if input.slug.is_none() && saved.as_ref().is_err_and(slug_taken) {
        let cities = cities().await?;
        if let Some(city) = cities.iter().find(|c| c.id == input.city_id) {
            saved = write(id, &input, &format!("{base}-{}", city.slug)).await;
        }
    }
    match saved {
        Err(error) if slug_taken(&error) => Err(field_error(
            "slug",
            "Cette adresse est déjà utilisée par une autre fiche.",
        )),
        other => other.map(|_| ()),
    }
}

pub async fn archive_association(id: Uuid) -> Reply<()> {
    let body = json!({ "status": "archived", "updated_at": super::time::now() });
    patch("associations", id, body).await
}

pub async fn cities() -> Reply<Vec<City>> {
    rest(Method::GET, CITIES, None).await
}

pub async fn save_city(id: Option<Uuid>, input: CityInput) -> Reply<()> {
    let body = json!(input);
    // Sans adresse choisie, c'est le nom qui fait doublon.
    let same = distrup_domain::text::slugify(&input.name) == input.slug;
    let saved = match id {
        Some(id) => patch("cities", id, body).await,
        None => rest::<Value>(Method::POST, "/cities?select=id", Some(body))
            .await
            .map(|_| ()),
    };
    match saved {
        Err(error) if slug_taken(&error) => Err(if same {
            field_error("name", "Cette ville existe déjà.")
        } else {
            field_error("slug", "Une autre ville utilise déjà cette adresse.")
        }),
        other => other,
    }
}
