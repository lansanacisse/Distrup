//! Configuration lue dans les variables d'environnement.
//!
//! Aucune valeur secrète n'a de valeur par défaut : un oubli arrête le
//! démarrage au lieu d'ouvrir une faille.

use std::{fmt, net::SocketAddr, str::FromStr};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("la variable {0} est obligatoire")]
    Missing(&'static str),
    #[error("la variable {0} est invalide : {1}")]
    Invalid(&'static str, String),
}

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    /// Origines de navigateur acceptées, par exemple `https://distrup.example`.
    pub allowed_origins: Vec<String>,
    /// À désactiver uniquement pour développer en HTTP.
    pub secure_cookies: bool,
    /// Vrai si un proxy de confiance (Caddy) renseigne `X-Forwarded-For`.
    pub trust_proxy: bool,
}

// `database_url` contient un mot de passe : ne jamais l'afficher.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("bind_addr", &self.bind_addr)
            .field("allowed_origins", &self.allowed_origins)
            .field("secure_cookies", &self.secure_cookies)
            .field("trust_proxy", &self.trust_proxy)
            .finish_non_exhaustive()
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |key: &str| {
            get(key)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        Ok(Self {
            database_url: get("DATABASE_URL").ok_or(ConfigError::Missing("DATABASE_URL"))?,
            bind_addr: parse("BIND_ADDR", get("BIND_ADDR"), || {
                SocketAddr::from(([127, 0, 0, 1], 3000))
            })?,
            allowed_origins: get("ALLOWED_ORIGINS")
                .unwrap_or_default()
                .split(',')
                .map(|origin| origin.trim().trim_end_matches('/').to_owned())
                .filter(|origin| !origin.is_empty())
                .collect(),
            secure_cookies: parse("SECURE_COOKIES", get("SECURE_COOKIES"), || true)?,
            trust_proxy: parse("TRUST_PROXY", get("TRUST_PROXY"), || false)?,
        })
    }
}

fn parse<T: FromStr<Err: fmt::Display>>(
    key: &'static str,
    value: Option<String>,
    default: impl FnOnce() -> T,
) -> Result<T, ConfigError> {
    match value {
        None => Ok(default()),
        Some(value) => value
            .parse()
            .map_err(|e: T::Err| ConfigError::Invalid(key, e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        Config::from_lookup(|key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn database_url_is_required() {
        assert_eq!(load(&[]).unwrap_err(), ConfigError::Missing("DATABASE_URL"));
    }

    #[test]
    fn defaults_are_safe() {
        let config = load(&[("DATABASE_URL", "postgres://x")]).unwrap();
        assert!(config.secure_cookies);
        assert!(!config.trust_proxy);
        assert!(config.bind_addr.ip().is_loopback());
        assert!(config.allowed_origins.is_empty());
    }

    #[test]
    fn invalid_values_are_reported() {
        let error = load(&[("DATABASE_URL", "x"), ("SECURE_COOKIES", "oui")]).unwrap_err();
        assert!(matches!(error, ConfigError::Invalid("SECURE_COOKIES", _)));
    }

    #[test]
    fn debug_hides_the_database_url() {
        let config = load(&[("DATABASE_URL", "postgres://u:motdepasse@h")]).unwrap();
        assert!(!format!("{config:?}").contains("motdepasse"));
    }
}
