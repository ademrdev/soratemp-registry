//! `AppError`: the application error vocabulary.

use domain::{BoxError, InvalidNote, RepositoryError};
use thiserror::Error;

/// Failure of an application use case, as incoming adapters
/// see it.
///
/// This is the only error driving adapters match on. It adds
/// the context a repository error cannot know (which entity,
/// which id, which field) and converts `None` lookups into
/// [`AppError::NotFound`] where the use case decides absence
/// is an error. Exhaustive on purpose — no
/// `#[non_exhaustive]` — so a new variant breaks the HTTP/CLI
/// mappings until a status/exit-code decision is made.
///
/// `Display` is sanitised; boxed sources are for trusted logs
/// at the driving-adapter boundary, never for the wire.
#[derive(Debug, Error)]
pub enum AppError {
    /// Input violated a domain rule.
    #[error(transparent)]
    Invalid(#[from] InvalidNote),

    /// The addressed entity does not exist.
    #[error("{entity} not found")]
    NotFound {
        /// Entity kind, for example `note`.
        entity: &'static str,
        /// The id that was addressed, as text.
        id: String,
    },

    /// The entity already exists (known uniqueness conflict).
    #[error("{entity} already exists")]
    AlreadyExists {
        /// Entity kind, for example `note`.
        entity: &'static str,
        /// Field whose value conflicts, in domain terms.
        field: &'static str,
    },

    /// The operation conflicts with the current stored state.
    /// Reload and re-decide before retrying.
    #[error("{entity} conflict")]
    Conflict {
        /// Entity kind, for example `note`.
        entity: &'static str,
    },

    /// A caller-supplied reference does not exist.
    #[error("missing reference: {field}")]
    MissingReference {
        /// Domain field whose reference is missing.
        field: &'static str,
    },

    /// The actor is not authenticated. No use case returns
    /// this yet; it exists so the HTTP auth seam and future
    /// authorisation checks have a typed error to return.
    #[error("unauthorized")]
    Unauthorized,

    /// A dependency could not complete the operation.
    #[error("dependency unavailable")]
    Unavailable {
        /// Whether retrying the whole command may succeed.
        retryable: bool,
        /// Underlying repository error, for logs only.
        #[source]
        source: BoxError,
    },

    /// The outcome is unknown. Reconcile by re-reading before
    /// retrying a non-idempotent command.
    #[error("outcome unknown")]
    UnknownOutcome {
        /// Underlying repository error, for logs only.
        #[source]
        source: BoxError,
    },

    /// Internal failure: corrupt stored data, an unexpected
    /// repository failure, or another port's unclassified
    /// error. Driving adapters render a generic 500/exit 1 and
    /// log the source chain once, at the boundary.
    #[error("internal error")]
    Internal {
        /// Underlying error, for logs only.
        #[source]
        source: BoxError,
    },
}

impl AppError {
    /// Converts a repository error, adding the context only
    /// the use case knows.
    ///
    /// This is a context-carrying helper, not a blind
    /// `#[from]`: a transparent conversion would leak the port
    /// taxonomy to driving adapters and lose entity/id/field.
    /// `id` is the addressed entity id when there is one;
    /// `field` names the conflicting field for
    /// [`AppError::AlreadyExists`].
    #[must_use]
    pub fn from_repository(
        error: RepositoryError,
        entity: &'static str,
        id: Option<String>,
        field: &'static str,
    ) -> Self {
        match error {
            RepositoryError::AlreadyExists { .. } => Self::AlreadyExists { entity, field },
            RepositoryError::Conflict { .. } => Self::Conflict { entity },
            RepositoryError::MissingReference { field, .. } => Self::MissingReference { field },
            RepositoryError::NotFound => Self::NotFound {
                entity,
                id: id.unwrap_or_default(),
            },
            RepositoryError::Unavailable { retryable, source } => {
                Self::Unavailable { retryable, source }
            }
            RepositoryError::UnknownOutcome { operation, source } => Self::UnknownOutcome {
                source: Box::new(RepositoryError::UnknownOutcome { operation, source }),
            },
            // Corrupt and Unexpected are internal failures:
            // keep the whole repository error as the source so
            // the log chain preserves the classification.
            error @ (RepositoryError::Corrupt { .. } | RepositoryError::Unexpected { .. }) => {
                Self::Internal {
                    source: Box::new(error),
                }
            }
        }
    }

    /// Whether retrying the whole command may succeed.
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

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

    #[derive(Debug, Error)]
    #[error("driver detail")]
    struct DriverError;

    #[test]
    fn repository_errors_gain_entity_context() {
        let error = AppError::from_repository(
            RepositoryError::NotFound,
            "note",
            Some("42".to_owned()),
            "id",
        );
        assert!(matches!(
            error,
            AppError::NotFound {
                entity: "note",
                ref id,
            } if id == "42"
        ));

        let error = AppError::from_repository(
            RepositoryError::AlreadyExists { source: None },
            "note",
            None,
            "title",
        );
        assert!(matches!(
            error,
            AppError::AlreadyExists {
                entity: "note",
                field: "title",
            }
        ));

        let error = AppError::from_repository(
            RepositoryError::MissingReference {
                field: "author_id",
                source: None,
            },
            "note",
            None,
            "id",
        );
        assert!(matches!(
            error,
            AppError::MissingReference { field: "author_id" }
        ));
    }

    #[test]
    fn unavailable_keeps_retryable_flag_and_source() {
        let error = AppError::from_repository(
            RepositoryError::unavailable_retryable(DriverError),
            "note",
            None,
            "id",
        );
        assert!(error.is_retryable());
        assert_eq!(error.to_string(), "dependency unavailable");
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("driver detail")
        );
    }

    #[test]
    fn corrupt_and_unexpected_become_internal_with_source_chain() {
        for repository_error in [
            RepositoryError::corrupt(DriverError),
            RepositoryError::unexpected(DriverError),
        ] {
            let error = AppError::from_repository(repository_error, "note", None, "id");
            assert!(matches!(error, AppError::Internal { .. }));
            assert_eq!(error.to_string(), "internal error");
            assert!(error.source().is_some());
            assert!(!error.is_retryable());
        }
    }

    #[test]
    fn unknown_outcome_is_not_blindly_retryable() {
        let error = AppError::from_repository(
            RepositoryError::UnknownOutcome {
                operation: "create_note",
                source: None,
            },
            "note",
            None,
            "id",
        );
        assert!(matches!(error, AppError::UnknownOutcome { .. }));
        assert!(!error.is_retryable());
    }
}
