//! `migrate status`: applied versus pending migrations.

use application::MigrationRunner;

use crate::types::CliError;

/// Reports applied and pending migrations without applying
/// any.
///
/// # Errors
///
/// Returns [`CliError::Migration`] when the schema state
/// cannot be read.
pub async fn run(migrations: &dyn MigrationRunner) -> Result<String, CliError> {
    let status = migrations.migration_status().await?;
    let mut lines: Vec<String> = status
        .applied
        .iter()
        .map(|migration| format!("applied {migration}"))
        .collect();
    lines.extend(
        status
            .pending
            .iter()
            .map(|migration| format!("pending {migration}")),
    );
    if lines.is_empty() {
        lines.push("no migrations".to_owned());
    }
    Ok(lines.join("\n"))
}
