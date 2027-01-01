//! `migrate`: apply pending migrations, explicitly.

use application::MigrationRunner;

use crate::types::CliError;

/// Applies pending migrations and reports what ran.
/// Idempotent: nothing pending is a success.
///
/// # Errors
///
/// Returns [`CliError::Migration`] when migrations cannot be
/// applied.
pub async fn run(migrations: &dyn MigrationRunner) -> Result<String, CliError> {
    let report = migrations.migrate().await?;
    if report.applied.is_empty() {
        Ok("no pending migrations".to_owned())
    } else {
        Ok(report
            .applied
            .iter()
            .map(|migration| format!("applied {migration}"))
            .collect::<Vec<_>>()
            .join("\n"))
    }
}
