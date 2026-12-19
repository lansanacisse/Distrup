use crate::middleware::rate_limit::RateLimiter;
use distrup_config::Config;
use distrup_database::PgPool;
use std::{sync::Arc, time::Duration};

/// Dépendances partagées par les requêtes.
#[derive(Clone)]
pub struct AppState {
    pub(crate) pool: PgPool,
    pub(crate) config: Arc<Config>,
    pub(crate) limits: Arc<Limits>,
}

/// Les campus partagent souvent une seule adresse IP : les seuils laissent
/// passer plusieurs contributions légitimes tout en bloquant les robots.
pub(crate) struct Limits {
    pub global: RateLimiter,
    pub forms: RateLimiter,
    pub login: RateLimiter,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self {
            pool,
            config: Arc::new(config),
            limits: Arc::new(Limits {
                global: RateLimiter::new(300, Duration::from_secs(60)),
                forms: RateLimiter::new(5, Duration::from_secs(600)),
                login: RateLimiter::new(5, Duration::from_secs(900)),
            }),
        }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub fn config(&self) -> &Config {
        &self.config
    }
}
