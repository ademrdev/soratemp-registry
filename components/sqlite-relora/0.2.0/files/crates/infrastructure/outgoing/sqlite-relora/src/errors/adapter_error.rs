//! The `AdapterError` startup error.

use thiserror::Error;

/// Failure to open the database at startup.
///
/// Distinct from the port-contract errors: connecting happens
/// in the composition root, where a detailed, human-readable
/// startup error is exactly what the operator needs. Relora's
/// error display never includes connection strings or data
/// values.
#[derive(Debug, Error)]
pub enum AdapterError {
    /// Relora could not open the database.
    #[error(transparent)]
    Relora(#[from] relora::Error),

    /// The database file's parent directory could not be
    /// created.
    #[error("could not create database directory: {0}")]
    Io(#[from] std::io::Error),

    /// The embedded migrations are invalid. This is a
    /// build-time defect in the shipped migration files, not
    /// a runtime state.
    #[error("embedded migrations are invalid: {0}")]
    Migrations(#[from] relora::migrate::Error),
}
