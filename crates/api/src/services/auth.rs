//! Mots de passe, sessions et jetons CSRF.

use crate::error::{AppError, AppResult};
use anyhow::ensure;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use distrup_database::{
    PgPool,
    repositories::{
        admins::{self, Admin},
        audit,
    },
};
use distrup_domain::{AdminRole, validation::is_email};
use distrup_shared::LoginInput;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;
use uuid::Uuid;

pub(crate) const SESSION_COOKIE: &str = "distrup_session";
pub(crate) const SESSION_HOURS: i32 = 8;
const MIN_PASSWORD: usize = 12;
/// Au-delà, hacher coûterait trop cher au serveur.
const MAX_PASSWORD: usize = 200;

/// Empreinte sans mot de passe connu, vérifiée quand le compte n'existe pas :
/// le temps de réponse ne révèle pas quels e-mails sont enregistrés.
static DECOY_HASH: LazyLock<String> =
    LazyLock::new(|| hash_password("leurre").expect("Argon2 avec ses réglages par défaut"));

fn hash_password(password: &str) -> anyhow::Result<String> {
    match Argon2::default().hash_password(password.as_bytes()) {
        Ok(hash) => Ok(hash.to_string()),
        Err(error) => anyhow::bail!("hachage impossible : {error}"),
    }
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn new_token() -> AppResult<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(AppError::internal)?;
    Ok(hex(&bytes))
}

/// Empreinte du jeton, seule forme conservée en base.
pub(crate) fn token_hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

/// Jeton CSRF dérivé de la session : rien de plus à stocker, et il ne permet
/// pas de retrouver le jeton de session.
pub(crate) fn csrf_token(token: &str) -> String {
    hex(&Sha256::digest(format!("csrf:{token}").as_bytes()))
}

pub(crate) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// Ouvre une session et renvoie son jeton.
pub(crate) async fn login(pool: &PgPool, input: LoginInput) -> AppResult<(Admin, String)> {
    if input.password.len() > MAX_PASSWORD {
        return Err(AppError::Unauthorized);
    }
    let (admin, hash) = match admins::find_credentials(pool, &input.email).await? {
        Some((admin, hash)) => (Some(admin), Some(hash)),
        None => (None, None),
    };
    // Argon2 occupe volontairement le processeur : hors des fils de Tokio.
    let valid = tokio::task::spawn_blocking(move || {
        verify_password(&input.password, hash.as_ref().unwrap_or(&DECOY_HASH))
    })
    .await
    .map_err(AppError::internal)?;
    let Some(admin) = admin.filter(|_| valid) else {
        tracing::warn!("échec de connexion administrateur");
        return Err(AppError::Unauthorized);
    };

    let token = new_token()?;
    let mut tx = pool.begin().await?;
    admins::open_session(&mut tx, admin.id, &token_hash(&token), SESSION_HOURS).await?;
    audit::record(
        &mut tx,
        Some(admin.id),
        "login",
        "admin_user",
        Some(admin.id),
    )
    .await?;
    tx.commit().await?;
    Ok((admin, token))
}

pub(crate) async fn logout(pool: &PgPool, admin: &Admin, token: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    admins::close_session(&mut tx, &token_hash(token)).await?;
    audit::record(
        &mut tx,
        Some(admin.id),
        "logout",
        "admin_user",
        Some(admin.id),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Crée un compte depuis la ligne de commande.
pub async fn create_admin(
    pool: &PgPool,
    email: &str,
    password: &str,
    role: AdminRole,
) -> anyhow::Result<Uuid> {
    let email = email.trim().to_lowercase();
    ensure!(is_email(&email), "adresse e-mail invalide");
    ensure!(
        password.chars().count() >= MIN_PASSWORD && password.len() <= MAX_PASSWORD,
        "le mot de passe doit avoir entre {MIN_PASSWORD} et {MAX_PASSWORD} caractères"
    );
    let hash = hash_password(password)?;
    let mut tx = pool.begin().await?;
    let id = admins::insert(&mut tx, &email, &hash, role).await?;
    audit::record(&mut tx, None, "create", "admin_user", Some(id)).await?;
    tx.commit().await?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_use_argon2id() {
        let hash = hash_password("correct horse battery").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("correct horse battery", &hash));
        assert!(!verify_password("Correct horse battery", &hash));
        assert!(!verify_password("x", "pas une empreinte"));
    }

    #[test]
    fn tokens_are_random_and_distinct_from_csrf() {
        let (a, b) = (new_token().unwrap(), new_token().unwrap());
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
        assert_ne!(csrf_token(&a), a);
        assert_ne!(csrf_token(&a), hex(&token_hash(&a)));
    }

    #[test]
    fn comparison() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
        assert!(!constant_time_eq(b"", b"abc"));
    }
}
