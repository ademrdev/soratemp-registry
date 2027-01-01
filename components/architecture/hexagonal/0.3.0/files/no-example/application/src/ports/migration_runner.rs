//! The `MigrationRunner` operational port.

use domain::BoxFuture;

use crate::ports::{MigrationError, MigrationReport, MigrationStatus};

/// Explicit, forward-only schema migrations.
///
/// Migrations run only when an operator asks (the CLI
/// `migrate` command), never automatically on website
/// startup. The website observes via
/// [`ReadinessCheck`](crate::ports::ReadinessCheck) and
/// reports not-ready while migrations are pending; it does
/// not mutate the schema.
// Explicit lifetimes are deliberate in port signatures: no
// hidden lifetimes, and IDE completion shows the borrowing.
#[allow(clippy::elidable_lifetime_names)]
pub trait MigrationRunner: Send + Sync {
    /// Applies every pending migration, in version order.
    /// Idempotent: running again with nothing pending applies
    /// nothing and succeeds.
    ///
    /// # Errors
    ///
    /// Returns [`MigrationError`] when a migration cannot be
    /// applied or the schema state is invalid.
    fn migrate<'a>(&'a self) -> BoxFuture<'a, Result<MigrationReport, MigrationError>>;

    /// Reports applied and pending migrations without
    /// changing anything.
    ///
    /// # Errors
    ///
    /// Returns [`MigrationError`] when the schema state cannot
    /// be read.
    fn migration_status<'a>(&'a self) -> BoxFuture<'a, Result<MigrationStatus, MigrationError>>;
}
