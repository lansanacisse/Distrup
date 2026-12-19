//! Limitation du nombre de requêtes par adresse IP, en mémoire.
//!
//! Suffisant pour un serveur unique. Avec plusieurs instances, le compteur
//! devrait être partagé (Redis ou le proxy).

use crate::{error::AppError, state::AppState};
use axum::{
    extract::{ConnectInfo, Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr, SocketAddr},
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

const MAX_TRACKED: usize = 50_000;

/// Fenêtre fixe : au plus `max` requêtes par `window` et par client.
pub struct RateLimiter {
    max: u32,
    window: Duration,
    hits: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

impl RateLimiter {
    pub fn new(max: u32, window: Duration) -> Self {
        Self {
            max,
            window,
            hits: Mutex::default(),
        }
    }

    pub fn allow(&self, ip: IpAddr) -> bool {
        self.allow_at(ip, Instant::now())
    }

    fn allow_at(&self, ip: IpAddr, now: Instant) -> bool {
        let mut hits = self.hits.lock().unwrap_or_else(PoisonError::into_inner);
        if hits.len() >= MAX_TRACKED {
            hits.retain(|_, (start, _)| now.duration_since(*start) < self.window);
            // Toujours saturé : mieux vaut oublier que refuser tout le monde.
            if hits.len() >= MAX_TRACKED {
                hits.clear();
            }
        }
        let (start, count) = hits.entry(ip).or_insert((now, 0));
        if now.duration_since(*start) >= self.window {
            (*start, *count) = (now, 0);
        }
        *count = count.saturating_add(1);
        *count <= self.max
    }
}

/// Adresse du client. `X-Forwarded-For` n'est lu que derrière un proxy de
/// confiance, et seule sa dernière valeur (ajoutée par ce proxy) compte :
/// les précédentes peuvent être inventées par le client.
fn client_ip(peer: Option<IpAddr>, headers: &HeaderMap, trust_proxy: bool) -> IpAddr {
    let forwarded = trust_proxy
        .then(|| headers.get_all("x-forwarded-for").iter().next_back())
        .flatten()
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.rsplit(',').next())
        .and_then(|value| value.trim().parse().ok());
    match forwarded
        .or(peer)
        .unwrap_or(IpAddr::V6(Ipv6Addr::UNSPECIFIED))
        .to_canonical()
    {
        // Un abonné IPv6 dispose d'un /64 entier : on le compte comme un seul.
        IpAddr::V6(ip) => IpAddr::V6((u128::from(ip) & (u128::MAX << 64)).into()),
        ip => ip,
    }
}

async fn limit(
    limiter: &RateLimiter,
    state: &AppState,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip());
    let ip = client_ip(peer, request.headers(), state.config.trust_proxy);
    if !limiter.allow(ip) {
        tracing::warn!(path = request.uri().path(), "limite de requêtes atteinte");
        return Err(AppError::TooManyRequests);
    }
    Ok(next.run(request).await)
}

pub async fn global(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    limit(&state.limits.global, &state, request, next).await
}

pub async fn forms(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    limit(&state.limits.forms, &state, request, next).await
}

pub async fn login(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    limit(&state.limits.login, &state, request, next).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1));
    const B: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 2));

    #[test]
    fn blocks_then_recovers() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));
        let start = Instant::now();
        assert!(limiter.allow_at(A, start));
        assert!(limiter.allow_at(A, start));
        assert!(!limiter.allow_at(A, start));
        assert!(limiter.allow_at(B, start));
        assert!(limiter.allow_at(A, start + Duration::from_secs(60)));
    }

    #[test]
    fn forwarded_header_needs_a_trusted_proxy() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "203.0.113.9, 192.0.2.2".parse().unwrap());
        assert_eq!(client_ip(Some(A), &headers, false), A);
        assert_eq!(client_ip(Some(A), &headers, true), B);
    }

    #[test]
    fn ipv6_clients_are_grouped_by_network() {
        let ip = |text: &str| client_ip(text.parse().ok(), &HeaderMap::new(), false);
        assert_eq!(ip("2001:db8:1:2::1"), ip("2001:db8:1:2:ffff::9"));
        assert_ne!(ip("2001:db8:1:2::1"), ip("2001:db8:1:3::1"));
    }
}
