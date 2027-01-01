//! The `CliError` runtime failure type.

use application::{AppError, MigrationError};
use thiserror::Error;

/// A CLI runtime failure. The binary prints it to stderr and
/// exits with [`CliError::exit_code`].
#[derive(Debug, Error)]
pub enum CliError {
    /// A use case failed (including domain validation, which
    /// the use case reports as `AppError::Invalid`).
    #[error(transparent)]
    Application(#[from] AppError),

    /// Migrations could not be applied or inspected.
    #[error("migration failed: {0}")]
    Migration(#[from] MigrationError),

    /// Seeding was attempted where it is not allowed.
    #[error("seeding is disabled in this environment")]
    SeedRefused,
}

impl CliError {
    /// Process exit code for this failure: 1 for every
    /// runtime failure. (Usage errors exit 2 via clap before
    /// `run`; invalid configuration exits 2 in the binary.)
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        1
    }
}
