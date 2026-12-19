//! Serveur et commandes d'administration.

use anyhow::{Context, bail};
use distrup_api::{AppState, router, services};
use distrup_config::Config;
use distrup_database::PgPool;
use distrup_domain::AdminRole;
use std::{io::IsTerminal, net::SocketAddr};

const USAGE: &str = "Usage :
  distrup-api serve                        applique les migrations et lance l'API
  distrup-api migrate                      applique les migrations
  distrup-api create-admin <email> [rôle]  crée un compte (rôle : admin ou moderator) ;
                                           le mot de passe est lu sur l'entrée standard
  distrup-api seed-demo                    ajoute les associations fictives";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let command = match args.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            return Ok(());
        }
        ["serve"] | ["migrate"] | ["seed-demo"] | ["create-admin", _] => args,
        ["create-admin", _, role] => {
            role.parse::<AdminRole>()?;
            args
        }
        _ => bail!("commande inconnue\n{USAGE}"),
    };

    let config = Config::from_env()?;
    let pool = distrup_database::connect(&config.database_url)
        .await
        .context("connexion à PostgreSQL impossible")?;
    distrup_database::migrate(&pool).await?;

    match command.as_slice() {
        ["serve"] => serve(AppState::new(pool, config)).await?,
        ["create-admin", email] => create_admin(&pool, email, AdminRole::Admin).await?,
        ["create-admin", email, role] => create_admin(&pool, email, role.parse()?).await?,
        ["seed-demo"] => {
            let added = services::demo::seed(&pool).await?;
            println!("{added} association(s) fictive(s) ajoutée(s).");
        }
        _ => println!("Migrations appliquées."),
    }
    Ok(())
}

async fn create_admin(pool: &PgPool, email: &str, role: AdminRole) -> anyhow::Result<()> {
    // Lu sur l'entrée standard : un argument resterait dans l'historique.
    if std::io::stdin().is_terminal() {
        eprintln!("Mot de passe (visible à la saisie), puis Entrée :");
    }
    let mut password = String::new();
    std::io::stdin().read_line(&mut password)?;
    let password = password.trim_end_matches(['\r', '\n']);
    services::auth::create_admin(pool, email, password, role).await?;
    println!("Compte « {role} » créé pour {email}.");
    Ok(())
}

async fn serve(state: AppState) -> anyhow::Result<()> {
    let address = state.config().bind_addr;
    tokio::spawn(services::maintenance::run_forever(state.pool().clone()));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .with_context(|| format!("impossible d'écouter sur {address}"))?;
    tracing::info!(%address, "API démarrée");
    axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

async fn shutdown() {
    let interrupt = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}
