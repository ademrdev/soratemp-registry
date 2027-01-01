//! The `MigrationReport` value returned by applying
//! migrations.

/// Outcome of applying pending migrations.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationReport {
    /// Identifiers (`<version>_<name>`) of migrations applied
    /// by this run, in application order. Empty when the
    /// schema was already up to date, which is what makes
    /// re-running safe.
    pub applied: Vec<String>,
}
