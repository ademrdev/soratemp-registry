//! The port-contract error for [`super::MigrationRunner`].

use domain::BoxError;
use thiserror::Error;

/// Failure to apply or inspect migrations.
///
/// `Display` is sanitised (no connection strings, SQL or data
/// values); the boxed source is for operator logs only.
#[derive(Debug, Error)]
pub enum MigrationError {
    /// The database could not be reached or a migration could
    /// not be applied.
    #[error("migration unavailable")]
    Unavailable {
        /// Whether retrying may succeed (for example after the
        /// database becomes reachable).
        retryable: bool,
        /// Underlying adapter error, for logs only.
        #[source]
        source: BoxError,
    },

    /// The schema state is invalid (for example an
    /// already-applied migration was edited) or the embedded
    /// migrations are defective. Permanent until fixed.
    #[error("migration state is invalid")]
    InvalidState {
        /// Underlying adapter error, for logs only.
        #[source]
        source: BoxError,
    },
}

impl MigrationError {
    /// Whether retrying may succeed.
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Unavailable {
                retryable: true,
                ..
            }
        )
    }
}
