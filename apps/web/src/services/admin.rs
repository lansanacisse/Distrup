//! Opérations d'administration, sur l'API ou sur l'aperçu en mémoire.

use super::{API_URL, Reply, admin_demo as demo, directory::query_string, http};
use distrup_domain::{AdminRole, AssociationStatus};
use distrup_shared::{
    AdminSession, Association, AssociationInput, AssociationQuery, AuditEntry, CityInput, Created,
    Dashboard, LoginInput, Page, Report, ReviewInput, Suggestion,
};
use gloo_net::http::Method;
use uuid::Uuid;

/// Session en cours, ou erreur `unauthorized`.
pub async fn session() -> Reply<AdminSession> {
    let Some(api) = API_URL else {
        // L'aperçu n'a pas de compte : il n'y a rien à protéger.
        return Ok(AdminSession {
            email: "aperçu".into(),
            role: AdminRole::Admin,
            csrf_token: String::new(),
        });
    };
    let session: AdminSession = http::get(api, "/admin/session").await?;
    http::set_csrf(Some(session.csrf_token.clone()));
    Ok(session)
}

pub async fn login(input: LoginInput) -> Reply<AdminSession> {
    let Some(api) = API_URL else {
        return session().await;
    };
    let session: AdminSession = http::exchange(api, Method::POST, "/admin/login", &input).await?;
    http::set_csrf(Some(session.csrf_token.clone()));
    Ok(session)
}

pub async fn logout() -> Reply<()> {
    if let Some(api) = API_URL {
        http::submit(api, Method::POST, "/admin/logout", &()).await?;
        http::set_csrf(None);
    }
    Ok(())
}

pub async fn dashboard() -> Reply<Dashboard> {
    match API_URL {
        Some(api) => http::get(api, "/admin/dashboard").await,
        None => Ok(demo::dashboard()),
    }
}

pub async fn audit_logs() -> Reply<Vec<AuditEntry>> {
    match API_URL {
        Some(api) => http::get(api, "/admin/audit-logs").await,
        None => Ok(demo::audit_logs()),
    }
}

pub async fn suggestions() -> Reply<Vec<Suggestion>> {
    match API_URL {
        Some(api) => http::get(api, "/admin/suggestions").await,
        None => Ok(demo::suggestions()),
    }
}

/// Renvoie l'identifiant du brouillon créé.
pub async fn approve(id: Uuid, city_id: Option<Uuid>) -> Reply<Uuid> {
    let review = ReviewInput {
        city_id,
        comment: None,
    };
    match API_URL {
        Some(api) => {
            let path = format!("/admin/suggestions/{id}/approve");
            let created: Created = http::exchange(api, Method::POST, &path, &review).await?;
            Ok(created.id)
        }
        None => demo::approve(id, city_id),
    }
}

pub async fn reject(id: Uuid, comment: Option<String>) -> Reply<()> {
    let review = ReviewInput {
        city_id: None,
        comment,
    };
    match API_URL {
        Some(api) => {
            let path = format!("/admin/suggestions/{id}/reject");
            http::submit(api, Method::POST, &path, &review).await
        }
        None => demo::reject(id),
    }
}

pub async fn reports() -> Reply<Vec<Report>> {
    match API_URL {
        Some(api) => http::get(api, "/admin/reports").await,
        None => Ok(demo::reports()),
    }
}

pub async fn resolve_report(id: Uuid) -> Reply<()> {
    match API_URL {
        Some(api) => {
            let path = format!("/admin/reports/{id}/resolve");
            http::submit(api, Method::POST, &path, &()).await
        }
        None => demo::resolve_report(id),
    }
}

pub async fn associations(
    query: AssociationQuery,
    status: Option<AssociationStatus>,
) -> Reply<Page<Association>> {
    let Some(api) = API_URL else {
        return Ok(demo::associations(&query, status));
    };
    let mut path = format!("/admin/associations?{}", query_string(&query));
    if let Some(status) = status {
        path.push_str(&format!("&status={status}"));
    }
    http::get(api, &path).await
}

pub async fn association(id: Uuid) -> Reply<Association> {
    match API_URL {
        Some(api) => http::get(api, &format!("/admin/associations/{id}")).await,
        None => demo::association(id),
    }
}

/// Crée la fiche si `id` est absent, la remplace sinon.
pub async fn save_association(id: Option<Uuid>, input: AssociationInput) -> Reply<()> {
    let Some(api) = API_URL else {
        return demo::save_association(id, input);
    };
    match id {
        Some(id) => {
            let path = format!("/admin/associations/{id}");
            http::submit(api, Method::PUT, &path, &input).await
        }
        None => http::submit(api, Method::POST, "/admin/associations", &input).await,
    }
}

pub async fn archive_association(id: Uuid) -> Reply<()> {
    match API_URL {
        Some(api) => {
            let path = format!("/admin/associations/{id}");
            http::submit(api, Method::DELETE, &path, &()).await
        }
        None => demo::archive_association(id),
    }
}

/// Villes, y compris celles ajoutées pendant l'aperçu.
pub async fn cities() -> Reply<Vec<distrup_shared::City>> {
    match API_URL {
        Some(api) => http::get(api, "/cities").await,
        None => Ok(demo::cities()),
    }
}

pub async fn save_city(id: Option<Uuid>, input: CityInput) -> Reply<()> {
    let Some(api) = API_URL else {
        return demo::save_city(id, input);
    };
    match id {
        Some(id) => http::submit(api, Method::PUT, &format!("/admin/cities/{id}"), &input).await,
        None => http::submit(api, Method::POST, "/admin/cities", &input).await,
    }
}
