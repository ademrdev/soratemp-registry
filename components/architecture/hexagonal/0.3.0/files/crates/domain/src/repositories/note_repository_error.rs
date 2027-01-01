//! The port-contract error for repository traits.

use thiserror::Error;

use crate::BoxError;

/// Failure vocabulary of repository ports.
///
/// Defined by the port owner (the domain), produced by outgoing
/// adapters, consumed by the application. Adapters translate
/// every driver/ORM error into this type: no driver type,
/// SQLSTATE, constraint name or driver message crosses the port
/// as a type or in `Display`. The boxed `#[source]` is for
/// trusted logs only and must never be serialised to the wire.
///
/// Deliberately not `#[non_exhaustive]`: inside the workspace,
/// a new variant must break compilation in the application and
/// driving-adapter mappings, forcing a status/exit-code
/// decision. It is also not `Clone`/`PartialEq` (boxed source);
/// match on variants, or use [`RepositoryError::is_retryable`].
#[derive(Debug, Error)]
pub enum RepositoryError {
    /// A known unique/primary-key constraint was violated: the
    /// thing already exists. Permanent; do not retry as-is.
    #[error("already exists")]
    AlreadyExists {
        /// Underlying adapter error, for logs only.
        #[source]
        source: Option<BoxError>,
    },

    /// Optimistic-locking or state conflict: the stored state
    /// changed under the caller. Reload and re-decide before
    /// retrying.
    #[error("conflict with current state")]
    Conflict {
        /// Underlying adapter error, for logs only.
        #[source]
        source: Option<BoxError>,
    },

    /// A known foreign key to a caller-supplied reference does
    /// not exist. `field` is the domain field name, never a
    /// column or constraint name.
    #[error("missing reference: {field}")]
    MissingReference {
        /// Domain field whose reference is missing.
        field: &'static str,
        /// Underlying adapter error, for logs only.
        #[source]
        source: Option<BoxError>,
    },

    /// A must-exist write (update/delete of a row the caller
    /// already holds) found no row. Never returned by `get_*`
    /// lookups, which return `Option` instead.
    #[error("not found")]
    NotFound,

    /// The store could not complete the operation.
    /// `retryable` is classified by the adapter at mapping
    /// time, where the cause is known: pool/lock timeouts,
    /// serialization failures, deadlocks and connection loss
    /// are retryable; a query timeout is not.
    #[error("repository unavailable")]
    Unavailable {
        /// Whether retrying the whole operation may succeed.
        retryable: bool,
        /// Underlying adapter error, for logs only.
        #[source]
        source: BoxError,
    },

    /// The outcome is unknown (for example cancellation racing
    /// a commit). Reconcile by re-reading; do not blind-retry a
    /// non-idempotent command.
    #[error("repository outcome unknown: {operation}")]
    UnknownOutcome {
        /// The operation whose outcome is unknown, in domain
        /// terms (for example `create_note`).
        operation: &'static str,
        /// Underlying adapter error, for logs only.
        #[source]
        source: Option<BoxError>,
    },

    /// Stored data cannot be reconstituted into a valid domain
    /// object. Permanent; alert — the database was written
    /// outside the application or has drifted.
    #[error("stored data is corrupt")]
    Corrupt {
        /// Underlying adapter error, for logs only.
        #[source]
        source: BoxError,
    },

    /// Bug, misconfiguration, schema drift or an unknown
    /// constraint. Permanent; alert. Unknown constraints map
    /// here, never to a guessed business answer.
    #[error("unexpected repository failure")]
    Unexpected {
        /// Underlying adapter error, for logs only.
        #[source]
        source: BoxError,
    },
}

impl RepositoryError {
    /// Whether retrying the whole operation may succeed.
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

    /// A retryable [`RepositoryError::Unavailable`] wrapping
    /// `source`.
    pub fn unavailable_retryable(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::Unavailable {
            retryable: true,
            source: Box::new(source),
        }
    }

    /// A [`RepositoryError::Corrupt`] wrapping `source`.
    pub fn corrupt(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::Corrupt {
            source: Box::new(source),
        }
    }

    /// A [`RepositoryError::Unexpected`] wrapping `source`.
    pub fn unexpected(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::Unexpected {
            source: Box::new(source),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

    #[derive(Debug, Error)]
    #[error("driver detail with a secret value")]
    struct DriverError;

    #[test]
    fn display_is_sanitised_and_source_is_kept_for_logs() {
        let error = RepositoryError::unavailable_retryable(DriverError);
        assert_eq!(error.to_string(), "repository unavailable");
        assert!(!error.to_string().contains("secret"));
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("driver detail with a secret value")
        );
        assert!(error.is_retryable());
    }

    #[test]
    fn non_retryable_variants_are_not_retryable() {
        assert!(!RepositoryError::NotFound.is_retryable());
        assert!(
            !RepositoryError::Unavailable {
                retryable: false,
                source: Box::new(DriverError),
            }
            .is_retryable()
        );
        assert!(
            !RepositoryError::UnknownOutcome {
                operation: "create_note",
                source: None,
            }
            .is_retryable()
        );
    }
}
