//! The `MigrationStatus` value returned by inspecting
//! migrations.

/// Applied versus pending migrations, without applying
/// anything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationStatus {
    /// Identifiers of migrations already applied, in version
    /// order.
    pub applied: Vec<String>,
    /// Identifiers of migrations not yet applied, in version
    /// order.
    pub pending: Vec<String>,
}
