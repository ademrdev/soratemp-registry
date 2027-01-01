//! Mapping Relora errors into port-contract errors.
//!
//! Free functions, not `From` impls: both the Relora error
//! and the port error are foreign types in this crate, so the
//! orphan rule forbids the impl. Classification happens here,
//! at mapping time, because only the adapter knows the cause.
//! Known constraints map to specific variants; unknown
//! constraints map to `Unexpected`, so schema drift can never
//! masquerade as an expected business answer. The Relora
//! error is boxed as the `#[source]` for trusted logs; its
//! text never crosses the port in `Display`.

use application::MigrationError;
use domain::RepositoryError;
use relora::core::{ConstraintKind, ConstraintViolation};

/// Maps a Relora error into the repository port-contract
/// error. `operation` names the repository operation in
/// domain terms (for example `create_note`) for the
/// unknown-outcome variant.
pub(crate) fn map_relora_error(error: relora::Error, operation: &'static str) -> RepositoryError {
    let known_unique = matches!(
        &error,
        relora::Error::Constraint(violation)
            if violation.kind == ConstraintKind::Unique && is_known_primary_key(violation)
    );
    match &error {
        relora::Error::NotFound { .. } => RepositoryError::NotFound,
        relora::Error::Conflict { .. } => RepositoryError::Conflict {
            source: Some(Box::new(error)),
        },
        relora::Error::Constraint(_) if known_unique => RepositoryError::AlreadyExists {
            source: Some(Box::new(error)),
        },
        // Retryable: the whole operation may succeed on retry.
        relora::Error::PoolTimeout
        | relora::Error::LockTimeout
        | relora::Error::SerializationFailure
        | relora::Error::Deadlock => RepositoryError::Unavailable {
            retryable: true,
            source: Box::new(error),
        },
        // A query timeout would presumably time out again.
        relora::Error::QueryTimeout => RepositoryError::Unavailable {
            retryable: false,
            source: Box::new(error),
        },
        relora::Error::UnknownOutcome { .. } => RepositoryError::UnknownOutcome {
            operation,
            source: Some(Box::new(error)),
        },
        relora::Error::MultipleRows { .. } | relora::Error::Decode { .. } => {
            RepositoryError::Corrupt {
                source: Box::new(error),
            }
        }
        relora::Error::Database(details) => {
            if is_retryable_sqlstate(details.sqlstate.as_deref()) {
                RepositoryError::Unavailable {
                    retryable: true,
                    source: Box::new(error),
                }
            } else {
                RepositoryError::Unexpected {
                    source: Box::new(error),
                }
            }
        }
        // Every other constraint is unknown (see
        // `is_known_primary_key`) and falls through here:
        // Unexpected, never a guessed business answer.
        // InvalidQuery / InvalidConfig / Encode are bugs or
        // misconfiguration (config should fail at startup).
        // The wildcard also covers future Relora variants
        // (`relora::Error` is `#[non_exhaustive]`): a new
        // variant degrades to Unexpected, never to a wrong
        // business answer.
        _ => RepositoryError::Unexpected {
            source: Box::new(error),
        },
    }
}

/// Whether a constraint violation is the one known
/// constraint in the notes schema: the `notes.id` primary
/// key. There are no foreign keys or check constraints, so
/// every other constraint is unknown and maps to
/// `Unexpected` — when a project adds a caller-supplied
/// reference, map its known foreign key to
/// `MissingReference { field }` in `map_relora_error`,
/// naming the domain field, never the column or constraint.
fn is_known_primary_key(violation: &ConstraintViolation) -> bool {
    violation.table.as_deref() == Some("notes")
        && (violation.column.as_deref() == Some("id")
            || violation
                .constraint
                .as_deref()
                .is_some_and(|name| name.contains("pkey") || name.contains("primary")))
}

/// Whether a SQLSTATE class means the operation may succeed
/// on retry: connection exceptions (08), insufficient
/// resources (53), cannot-connect-now (57P03), and the
/// transaction-abort codes if they surface unwrapped.
fn is_retryable_sqlstate(sqlstate: Option<&str>) -> bool {
    match sqlstate {
        Some(code) => {
            code.starts_with("08")
                || code.starts_with("53")
                || matches!(code, "57P03" | "40001" | "40P01" | "55P03")
        }
        None => false,
    }
}

/// Maps a Relora migration error into the operational port
/// error. Migration failures are operator-facing: the source
/// is kept for logs, the display stays sanitised.
pub(crate) fn map_migration_error(error: relora::migrate::Error) -> MigrationError {
    MigrationError::Unavailable {
        retryable: false,
        source: Box::new(error),
    }
}

#[cfg(test)]
mod tests {
    use relora::core::DatabaseError;

    use super::*;

    fn constraint(
        kind: ConstraintKind,
        table: Option<&str>,
        column: Option<&str>,
    ) -> relora::Error {
        relora::Error::Constraint(Box::new(ConstraintViolation {
            kind,
            constraint: None,
            table: table.map(ToOwned::to_owned),
            column: column.map(ToOwned::to_owned),
            sqlstate: "23505".to_owned(),
        }))
    }

    #[test]
    fn known_primary_key_unique_is_already_exists() {
        let mapped = map_relora_error(
            constraint(ConstraintKind::Unique, Some("notes"), Some("id")),
            "create_note",
        );
        assert!(matches!(mapped, RepositoryError::AlreadyExists { .. }));
    }

    #[test]
    fn unknown_constraints_are_unexpected_not_business_answers() {
        for error in [
            constraint(ConstraintKind::Unique, Some("notes"), Some("title")),
            constraint(ConstraintKind::ForeignKey, Some("notes"), Some("author_id")),
            constraint(ConstraintKind::Check, Some("notes"), None),
            constraint(ConstraintKind::NotNull, Some("notes"), Some("title")),
        ] {
            assert!(matches!(
                map_relora_error(error, "create_note"),
                RepositoryError::Unexpected { .. }
            ));
        }
    }

    #[test]
    fn transient_failures_are_retryable_unavailable() {
        for error in [
            relora::Error::PoolTimeout,
            relora::Error::LockTimeout,
            relora::Error::SerializationFailure,
            relora::Error::Deadlock,
        ] {
            let mapped = map_relora_error(error, "list_notes");
            assert!(mapped.is_retryable(), "{mapped:?}");
        }
    }

    #[test]
    fn query_timeout_is_unavailable_but_not_retryable() {
        let mapped = map_relora_error(relora::Error::QueryTimeout, "list_notes");
        assert!(matches!(
            mapped,
            RepositoryError::Unavailable {
                retryable: false,
                ..
            }
        ));
    }

    #[test]
    fn decode_and_multiple_rows_are_corrupt() {
        for error in [
            relora::Error::decode("title", "expected text"),
            relora::Error::MultipleRows {
                table: "notes".to_owned(),
            },
        ] {
            assert!(matches!(
                map_relora_error(error, "get_note"),
                RepositoryError::Corrupt { .. }
            ));
        }
    }

    #[test]
    fn unknown_outcome_keeps_the_operation_name() {
        let mapped = map_relora_error(
            relora::Error::UnknownOutcome {
                operation: "execute query".to_owned(),
            },
            "create_note",
        );
        assert!(matches!(
            mapped,
            RepositoryError::UnknownOutcome {
                operation: "create_note",
                ..
            }
        ));
        assert!(!mapped.is_retryable());
    }

    #[test]
    fn database_error_retryability_comes_from_sqlstate_class() {
        let database = |sqlstate: Option<&str>| {
            relora::Error::Database(Box::new(DatabaseError {
                operation: "fetch models".to_owned(),
                sqlstate: sqlstate.map(ToOwned::to_owned),
                constraint: None,
                table: None,
                column: None,
                source: None,
            }))
        };
        assert!(map_relora_error(database(Some("08006")), "get_note").is_retryable());
        assert!(map_relora_error(database(Some("53300")), "get_note").is_retryable());
        assert!(matches!(
            map_relora_error(database(Some("42P01")), "get_note"),
            RepositoryError::Unexpected { .. }
        ));
        assert!(matches!(
            map_relora_error(database(None), "get_note"),
            RepositoryError::Unexpected { .. }
        ));
    }

    #[test]
    fn invalid_query_is_unexpected() {
        assert!(matches!(
            map_relora_error(relora::Error::invalid_query("no fields"), "update_note"),
            RepositoryError::Unexpected { .. }
        ));
    }
}
