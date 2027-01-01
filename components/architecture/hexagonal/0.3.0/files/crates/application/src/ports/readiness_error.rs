//! The port-contract error for [`super::ReadinessCheck`].

use domain::BoxError;
use thiserror::Error;

/// Why the service may not take traffic.
///
/// `Display` is sanitised; the boxed source is for operator
/// logs only. Driving adapters render every variant as the
/// same not-ready response — the distinction is for logs and
/// operators, not clients.
#[derive(Debug, Error)]
pub enum ReadinessError {
    /// Migrations are pending. The website reports not-ready;
    /// it never migrates on startup. An operator runs the CLI
    /// `migrate` command.
    #[error("migrations are pending")]
    MigrationsPending,

    /// Storage did not answer or its state could not be read.
    #[error("storage unavailable")]
    Unavailable {
        /// Whether the check may succeed on retry.
        retryable: bool,
        /// Underlying adapter error, for logs only.
        #[source]
        source: BoxError,
    },
}
