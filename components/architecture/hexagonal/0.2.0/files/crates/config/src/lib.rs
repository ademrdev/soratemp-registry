//! Environment-variable configuration, loaded into typed structs.
//!
//! # Purpose
//!
//! [`AppConfig::from_env`] is the single place the process reads
//! its environment. It validates everything up front and reports
//! **all** problems at once ([`ConfigError`]), so a misconfigured
//! deployment fails fast with a complete list instead of one
//! surprise at a time. Safe defaults exist for local development
//! only (bind `127.0.0.1:3000`); secrets and production values
//! have no defaults.
//!
//! Variables use an `APP_` prefix, except `DATABASE_URL` and
//! `PORT`, which follow ecosystem/platform convention. See
//! `.env.example` for the documented list.
//!
//! Database backends are Soratemp components: each one inserts
//! its [`DatabaseConfig`] variant and loader arm at the anchors
//! in this crate. Until one is added, `APP_DATABASE_KIND` has no
//! valid value and startup fails with that problem listed.
//!
//! # Boundaries
//!
//! Only the binaries (composition roots) use this crate. Domain
//! and application never read the environment; adapters receive
//! typed settings from the binary. Secrets are wrapped in
//! [`SecretString`], whose `Debug` is redacted, and the only
//! configuration exposed over HTTP is the allowlisted
//! [`PublicConfig`] — never this struct serialised wholesale.
//!
//! # Removal
//!
//! Not part of the notes example. Keep it; extend [`AppConfig`]
//! as the project grows settings. Revisit the hand-rolled loader
//! only if a project grows dozens of nested settings.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod loader;
mod secret;

use std::net::SocketAddr;

pub use loader::load_dotenv;
pub use secret::SecretString;

/// Which database backend the composition root should wire.
///
/// Each database component inserts one variant at the anchor
/// below. A project normally keeps one backend; keeping both
/// (selected by `APP_DATABASE_KIND`) also works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseConfig {
    // soratemp:anchor hexagonal:database-variants
    /// No database component has been added yet. The loader
    /// never returns this; it exists so the composition root
    /// compiles and can name the missing piece at startup.
    Unconfigured,
}

/// Configuration that is safe to expose to the browser.
///
/// Served by the HTTP adapter because a static frontend build
/// cannot know per-deployment values. Allowlisted by
/// construction: adding a field here is a deliberate decision
/// to publish it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicConfig {
    /// Public application name (`APP_NAME`).
    pub app_name: String,
    /// Environment name (`APP_ENV`), for example `development`
    /// or `production`.
    pub environment: String,
}

/// Fully validated application configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    /// Address the website binary binds to (`APP_BIND_ADDR`,
    /// with `PORT` overriding the port part when set).
    pub bind_addr: SocketAddr,
    /// Database backend selection and its settings.
    pub database: DatabaseConfig,
    /// Log level name (`APP_LOG_LEVEL`): one of `trace`,
    /// `debug`, `info`, `warn`, `error`, `off`.
    pub log_level: String,
    /// The allowlisted public subset.
    pub public: PublicConfig,
}

/// Configuration was invalid. Carries every problem found, so
/// the operator can fix them all in one pass.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid configuration:\n{}", format_problems(.problems))]
pub struct ConfigError {
    /// One human-readable problem per entry, each naming the
    /// offending variable.
    pub problems: Vec<String>,
}

/// Renders the problem list as indented bullet lines.
fn format_problems(problems: &[String]) -> String {
    problems
        .iter()
        .map(|problem| format!("  - {problem}"))
        .collect::<Vec<_>>()
        .join("\n")
}
