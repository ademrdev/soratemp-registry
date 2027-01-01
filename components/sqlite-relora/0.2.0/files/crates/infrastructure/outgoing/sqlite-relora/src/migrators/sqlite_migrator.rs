//! `SqliteMigrator`: embedded migrations plus readiness,
//! over the same pool as the repository.
//!
//! Migrations are explicit and forward-only in operation:
//! this type applies them only when
//! [`MigrationRunner::migrate`] is called (the CLI `migrate`
//! command). Readiness merely observes.

use application::{
    MigrationError, MigrationReport, MigrationRunner, MigrationStatus, ReadinessCheck,
    ReadinessError,
};
use domain::BoxFuture;
use relora::migrate::Migrator;
use relora::sqlite::Database;

use crate::errors::map_migration_error;

/// Embedded migrations plus readiness, over a SQLite pool.
#[derive(Debug, Clone)]
pub struct SqliteMigrator {
    db: Database,
}

impl SqliteMigrator {
    /// Wraps an already-open Relora database handle (shared
    /// with the repository by the composition root).
    #[must_use]
    pub fn from_database(db: Database) -> Self {
        Self { db }
    }

    /// Builds the Relora migrator from the embedded migration
    /// files in this crate's `migrations/` directory. The
    /// path is relative to this crate's manifest directory,
    /// so it is unaffected by the `src/` grouping.
    fn migrator() -> Result<Migrator, MigrationError> {
        Migrator::embedded(relora::migrations!("./migrations")).map_err(map_migration_error)
    }
}

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl MigrationRunner for SqliteMigrator {
    fn migrate<'a>(&'a self) -> BoxFuture<'a, Result<MigrationReport, MigrationError>> {
        Box::pin(async move {
            let report = Self::migrator()?
                .run_sqlite(self.db.pool())
                .await
                .map_err(map_migration_error)?;
            Ok(MigrationReport {
                applied: report
                    .applied
                    .iter()
                    .map(|migration| format!("{}_{}", migration.version, migration.name))
                    .collect(),
            })
        })
    }

    fn migration_status<'a>(&'a self) -> BoxFuture<'a, Result<MigrationStatus, MigrationError>> {
        Box::pin(async move {
            let status = Self::migrator()?
                .status_sqlite(self.db.pool())
                .await
                .map_err(map_migration_error)?;
            Ok(MigrationStatus {
                applied: status
                    .applied
                    .iter()
                    .map(|migration| format!("{}_{}", migration.version, migration.name))
                    .collect(),
                pending: status
                    .pending
                    .iter()
                    .map(relora::migrate::Migration::id)
                    .collect(),
            })
        })
    }
}

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl ReadinessCheck for SqliteMigrator {
    fn check_readiness<'a>(&'a self) -> BoxFuture<'a, Result<(), ReadinessError>> {
        Box::pin(async move {
            // Ready means: storage answers and no migrations
            // pending. The website reports not-ready instead
            // of migrating.
            let status =
                self.migration_status()
                    .await
                    .map_err(|error| ReadinessError::Unavailable {
                        retryable: error.is_retryable(),
                        source: Box::new(error),
                    })?;
            if status.pending.is_empty() {
                Ok(())
            } else {
                Err(ReadinessError::MigrationsPending)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SqliteNoteRepository;

    #[tokio::test]
    async fn migrations_are_idempotent_and_status_reports() {
        let repository = SqliteNoteRepository::connect(":memory:").await.unwrap();
        let migrator = repository.migrator();

        let before = migrator.migration_status().await.unwrap();
        assert_eq!(before.applied, Vec::<String>::new());
        assert_eq!(before.pending, vec!["20261231050000_create_notes"]);
        assert!(
            matches!(
                migrator.check_readiness().await,
                Err(ReadinessError::MigrationsPending)
            ),
            "pending = not ready"
        );

        let first = migrator.migrate().await.unwrap();
        assert_eq!(first.applied, vec!["20261231050000_create_notes"]);

        let second = migrator.migrate().await.unwrap();
        assert_eq!(
            second.applied,
            Vec::<String>::new(),
            "re-running applies nothing"
        );

        let after = migrator.migration_status().await.unwrap();
        assert_eq!(after.applied, vec!["20261231050000_create_notes"]);
        assert_eq!(after.pending, Vec::<String>::new());
        migrator.check_readiness().await.unwrap();
    }
}
