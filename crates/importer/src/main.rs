use anyhow::{Context, bail};
use distrup_config::Config;
use distrup_importer::{Options, convert::Export, run};
use std::process::ExitCode;

const USAGE: &str = "Usage : distrup-import <fichier.json> [options]
  --dry-run            contrôle et affiche le bilan sans rien enregistrer
  --publish-verified   publie les fiches is_verified (par défaut : en attente)
  --report <fichier>   écrit aussi le bilan dans un fichier JSON

Le fichier vient de `npm run export` ou de legacy/foodcampus/firebase/data/.";

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    let mut options = Options::default();
    let (mut file, mut report) = (None, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dry-run" => options.dry_run = true,
            "--publish-verified" => options.publish_verified = true,
            "--report" => report = Some(args.next().context("--report attend un fichier")?),
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            path if file.is_none() && !path.starts_with('-') => file = Some(path.to_owned()),
            other => bail!("argument inattendu : {other}\n{USAGE}"),
        }
    }
    let file = file.context(USAGE)?;
    let raw = std::fs::read_to_string(&file).with_context(|| format!("lecture de {file}"))?;
    let export: Export = serde_json::from_str(&raw).with_context(|| format!("{file} illisible"))?;

    let config = Config::from_env()?;
    let pool = distrup_database::connect(&config.database_url).await?;
    distrup_database::migrate(&pool).await?;
    let summary = run(&pool, &export, options).await?;

    let json = serde_json::to_string_pretty(&summary)?;
    println!("{json}");
    if let Some(path) = report {
        std::fs::write(&path, json).with_context(|| format!("écriture de {path}"))?;
    }
    Ok(if summary.rejected.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
