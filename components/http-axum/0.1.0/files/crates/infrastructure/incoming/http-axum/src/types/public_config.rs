//! `PublicConfig`: the typed public-configuration values the
//! composition root passes into this adapter.
//!
//! This adapter never depends on the `config` crate and never
//! reads the environment: the binary maps its allowlisted
//! public configuration into these plain values. Adding a
//! field here is a deliberate decision to publish it via
//! `GET /api/config`.

/// Allowlisted public configuration values for
/// `GET /api/config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicConfig {
    /// Public application name.
    pub app_name: String,
    /// Environment name, for example `development` or
    /// `production`.
    pub environment: String,
}

impl PublicConfig {
    /// Builds the values from the composition root's
    /// allowlisted public configuration.
    #[must_use]
    pub fn new(app_name: impl Into<String>, environment: impl Into<String>) -> Self {
        Self {
            app_name: app_name.into(),
            environment: environment.into(),
        }
    }
}
