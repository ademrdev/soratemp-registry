//! `AppError`: the application error vocabulary.

use domain::BoxError;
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
    /// Input violated a domain rule. Carries the domain
    /// invariant error's message as text; when your first
    /// domain error type lands, prefer a typed variant per
    /// error (or `#[from]`) over this text form.
    #[error("{message}")]
    Invalid {
        /// Sanitised description of the violated rule.
        message: String,
    },

    /// The addressed entity does not exist.
    #[error("{entity} not found")]
    NotFound {
        /// Entity kind, for example `widget`.
        entity: &'static str,
        /// The id that was addressed, as text.
        id: String,
    },

    /// The entity already exists (known uniqueness conflict).
    #[error("{entity} already exists")]
    AlreadyExists {
        /// Entity kind, for example `widget`.
        entity: &'static str,
        /// Field whose value conflicts, in domain terms.
        field: &'static str,
    },

    /// The operation conflicts with the current stored state.
    /// Reload and re-decide before retrying.
    #[error("{entity} conflict")]
    Conflict {
        /// Entity kind, for example `widget`.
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
    fn not_found_carries_entity_and_id() {
        let error = AppError::NotFound {
            entity: "widget",
            id: "42".to_owned(),
        };
        assert_eq!(error.to_string(), "widget not found");
        assert!(!error.is_retryable());
    }

    #[test]
    fn unavailable_keeps_retryable_flag_and_source() {
        let error = AppError::Unavailable {
            retryable: true,
            source: Box::new(DriverError),
        };
        assert!(error.is_retryable());
        assert_eq!(error.to_string(), "dependency unavailable");
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("driver detail")
        );
    }

    #[test]
    fn internal_keeps_source_chain() {
        let error = AppError::Internal {
            source: Box::new(DriverError),
        };
        assert_eq!(error.to_string(), "internal error");
        assert!(error.source().is_some());
        assert!(!error.is_retryable());
    }
}
