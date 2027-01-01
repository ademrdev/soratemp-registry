//! CLI binary: the composition root for operator commands.
//!
//! Wiring only — config, runtime, and calling the CLI
//! adapter's `parse_args`/`run` functions. No clap types
//! appear here. This binary is how migrations and seeding
//! happen in a deployed environment: explicitly, never
//! automatically.
//!
//! Soratemp database components wire themselves in at the
//! anchors below: one import and one match arm per database
//! adapter (both may coexist, selected by
//! `APP_DATABASE_KIND`). Until one is added, the binary
//! parses its arguments, loads its configuration and exits
//! with an error naming the missing piece.
//!
//! Exit codes: 0 success, 1 runtime failure, 2 usage error
//! (clap) or invalid configuration (every problem listed).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

// Database arms inserted at the anchor below use `Context`;
// the skeleton alone does not, hence the allow.
#[allow(unused_imports)]
use anyhow::Context as _;
use application::{MigrationRunner, NotesUseCases};
use config::{AppConfig, DatabaseConfig};
use domain::NoteRepository;
use incoming_cli_clap::Cli;
// soratemp:anchor cli-clap:cli-imports

#[tokio::main]
async fn main() {
    // Usage errors exit 2 here, before any configuration or
    // database work happens.
    let cli = incoming_cli_clap::parse_args();

    config::load_dotenv();
    let app_config = match AppConfig::from_env() {
        Ok(app_config) => app_config,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    // Seeding is a development convenience, never a
    // production act.
    let allow_seed = app_config.public.environment != "production";

    match run(cli, &app_config, allow_seed).await {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("error: {error:#}");
            std::process::exit(1);
        }
    }
}

/// Opens the selected adapter and runs the command against
/// it.
async fn run(cli: Cli, app_config: &AppConfig, allow_seed: bool) -> anyhow::Result<String> {
    // Referenced here so the skeleton compiles before any
    // database arm exists; arms below use both values.
    let _ = (&cli, allow_seed);

    match &app_config.database {
        // soratemp:anchor cli-clap:cli-database-arms
        DatabaseConfig::Unconfigured => Err(anyhow::anyhow!(
            "no database adapter is configured; add one with \
             `soratemp add sqlite-relora` (or postgres-relora) and set \
             APP_DATABASE_KIND"
        )),
    }
}

/// Runs the command over wired use cases and a migrator,
/// mapping the CLI adapter's typed error into the binary's
/// `anyhow` boundary while preserving its message.
///
/// Called by the database arms inserted at the anchor in
/// [`run`]; unused in the skeleton alone, hence the allow.
#[allow(dead_code)]
async fn run_with<R: NoteRepository>(
    cli: Cli,
    repository: R,
    migrator: &dyn MigrationRunner,
    allow_seed: bool,
) -> anyhow::Result<String> {
    let use_cases = NotesUseCases::new(repository);
    incoming_cli_clap::run(cli, &use_cases, migrator, allow_seed)
        .await
        .map_err(anyhow::Error::from)
}
