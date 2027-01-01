//! Website binary: the composition root.
//!
//! Wiring only — config, tracing, runtime, and calling the
//! incoming adapter's serve function. No transport types appear
//! here; all behaviour lives in the crates, and this file only
//! decides which implementations meet. Adapters receive typed
//! values, never the config crate.
//!
//! Soratemp components wire themselves in at the anchors below:
//! incoming/outgoing adapter imports and one match arm per
//! database adapter. Until a database component is added, the
//! binary loads its configuration and exits with an error
//! naming the missing piece.
//!
//! Exit codes: 2 for invalid configuration (every problem
//! listed on stderr), 1 for other startup/runtime failures,
//! 0 on clean shutdown. The server never migrates on startup;
//! readiness reports not-ready while migrations are pending.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use anyhow::Context as _;
use config::{AppConfig, DatabaseConfig};
// soratemp:anchor hexagonal:website-imports

#[tokio::main]
async fn main() {
    config::load_dotenv();
    let app_config = match AppConfig::from_env() {
        Ok(app_config) => app_config,
        Err(error) => {
            // Clean exit with every problem listed (rule 7).
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    init_tracing(&app_config.log_level);

    if let Err(error) = run(app_config).await {
        tracing::error!(error = %error, "website failed");
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

/// Initialises structured JSON logging to stdout, filtered by
/// the configured level. Secrets never reach the logs:
/// configuration values are not logged, and secret types
/// redact themselves.
fn init_tracing(log_level: &str) {
    let filter = tracing_subscriber::EnvFilter::try_new(log_level)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();
}

/// Opens the selected adapter and serves until shutdown.
// Until a database component inserts its arm at the anchor,
// nothing here awaits yet.
#[allow(clippy::unused_async)]
async fn run(app_config: AppConfig) -> anyhow::Result<()> {
    let bind_addr = app_config.bind_addr;
    // The allowlisted public configuration; database arms map it
    // into the incoming adapter's typed values. The adapter
    // never sees `config`.
    let public = app_config.public.clone();
    // Referenced here so the skeleton compiles before any
    // database arm exists; arms below use both values.
    let _ = (bind_addr, &public);

    let result = match &app_config.database {
        // soratemp:anchor hexagonal:website-database-arms
        DatabaseConfig::Unconfigured => Err(anyhow::anyhow!(
            "no database adapter is configured; add one with \
             `soratemp add sqlite-relora` (or postgres-relora) and set \
             APP_DATABASE_KIND"
        )),
    };
    result.context("website failed to start")
}
