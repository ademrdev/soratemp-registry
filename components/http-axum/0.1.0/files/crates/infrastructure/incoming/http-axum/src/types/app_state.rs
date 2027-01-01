//! `AppState`: shared handler state.

use std::sync::Arc;

use application::{NotesUseCases, ReadinessCheck};

use super::PublicConfig;
use crate::assets::AssetProvider;

/// Shared handler state. Cheap to clone: every field is an
/// `Arc` or a small value. Holds use cases, never
/// repositories or pools — handlers cannot bypass the
/// application layer.
pub struct AppState<R> {
    /// The notes use cases.
    pub(crate) use_cases: Arc<NotesUseCases<R>>,
    /// Allowlisted public configuration for `GET /api/config`.
    pub(crate) public_config: PublicConfig,
    /// Readiness probe for `GET /ready`.
    pub(crate) readiness: Arc<dyn ReadinessCheck>,
    /// Static asset source for the web build.
    pub(crate) assets: Arc<dyn AssetProvider>,
}

impl<R> Clone for AppState<R> {
    fn clone(&self) -> Self {
        Self {
            use_cases: Arc::clone(&self.use_cases),
            public_config: self.public_config.clone(),
            readiness: Arc::clone(&self.readiness),
            assets: Arc::clone(&self.assets),
        }
    }
}

impl<R> std::fmt::Debug for AppState<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("public_config", &self.public_config)
            .finish_non_exhaustive()
    }
}
