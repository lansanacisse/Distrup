//! Opérations d'administration, sur l'API Rust ou sur Supabase.

use super::{API_URL, Reply, directory::query_string, http, not_found, supabase};
use distrup_domain::AssociationStatus;
use distrup_shared::{
    AdminSession, Association, AssociationInput, AssociationQuery, AuditEntry, CityInput, Created,
    Dashboard, LoginInput, Page, Report, ReviewInput, Suggestion,
};
use gloo_net::http::Method;
use uuid::Uuid;

/// Session en cours, ou erreur `unauthorized`.
pub async fn session() -> Reply<AdminSession> {
    let Some(api) = API_URL else {
        return supabase::session().await;
    };
    let session: AdminSession = http::get(api, "/admin/session").await?;
    http::set_csrf(Some(session.csrf_token.clone()));
    Ok(session)
}

pub async fn login(input: LoginInput) -> Reply<AdminSession> {
    let Some(api) = API_URL else {
        return supabase::login(input).await;
    };
    let session: AdminSession = http::exchange(api, Method::POST, "/admin/login", &input).await?;
    http::set_csrf(Some(session.csrf_token.clone()));
    Ok(session)
}

pub async fn logout() -> Reply<()> {
    let Some(api) = API_URL else {
        supabase::logout().await;
        return Ok(());
    };
    http::submit(api, Method::POST, "/admin/logout", &()).await?;
    http::set_csrf(None);
    Ok(())
}

pub async fn dashboard() -> Reply<Dashboard> {
    match API_URL {
        Some(api) => http::get(api, "/admin/dashboard").await,
        None => supabase::dashboard().await,
    }
}

pub async fn audit_logs() -> Reply<Vec<AuditEntry>> {
    match API_URL {
        Some(api) => http::get(api, "/admin/audit-logs").await,
        None => supabase::audit_logs().await,
    }
}

pub async fn suggestions() -> Reply<Vec<Suggestion>> {
    match API_URL {
        Some(api) => http::get(api, "/admin/suggestions").await,
        None => Err(not_found()),
    }
}

/// Sans l'API, les propositions et les signalements arrivent par e-mail :
/// l'administration ne les propose pas. Renvoie l'identifiant du brouillon créé.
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
        None => Err(not_found()),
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
        None => Err(not_found()),
    }
}

pub async fn reports() -> Reply<Vec<Report>> {
    match API_URL {
        Some(api) => http::get(api, "/admin/reports").await,
        None => Err(not_found()),
    }
}

pub async fn resolve_report(id: Uuid) -> Reply<()> {
    match API_URL {
        Some(api) => {
            let path = format!("/admin/reports/{id}/resolve");
            http::submit(api, Method::POST, &path, &()).await
        }
        None => Err(not_found()),
    }
}

pub async fn associations(
    query: AssociationQuery,
    status: Option<AssociationStatus>,
) -> Reply<Page<Association>> {
    let Some(api) = API_URL else {
        return supabase::associations(&query, status).await;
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
        None => supabase::association(id).await,
    }
}

/// Crée la fiche si `id` est absent, la remplace sinon.
pub async fn save_association(id: Option<Uuid>, input: AssociationInput) -> Reply<()> {
    let Some(api) = API_URL else {
        return supabase::save_association(id, input).await;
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
        None => supabase::archive_association(id).await,
    }
}

pub async fn cities() -> Reply<Vec<distrup_shared::City>> {
    match API_URL {
        Some(api) => http::get(api, "/cities").await,
        None => supabase::cities().await,
    }
}

pub async fn save_city(id: Option<Uuid>, input: CityInput) -> Reply<()> {
    let Some(api) = API_URL else {
        return supabase::save_city(id, input).await;
    };
    match id {
        Some(id) => http::submit(api, Method::PUT, &format!("/admin/cities/{id}"), &input).await,
        None => http::submit(api, Method::POST, "/admin/cities", &input).await,
    }
}
