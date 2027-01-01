//! `PostgresMigrator`: embedded migrations plus readiness,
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
use relora::Database;
use relora::migrate::Migrator;

use crate::errors::map_migration_error;

/// Embedded migrations plus readiness, over a PostgreSQL pool.
#[derive(Debug, Clone)]
pub struct PostgresMigrator {
    db: Database,
}

impl PostgresMigrator {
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
impl MigrationRunner for PostgresMigrator {
    fn migrate<'a>(&'a self) -> BoxFuture<'a, Result<MigrationReport, MigrationError>> {
        Box::pin(async move {
            let report = Self::migrator()?
                .run(self.db.pool())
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
                .status(self.db.pool())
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
impl ReadinessCheck for PostgresMigrator {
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
    use crate::PostgresNoteRepository;

    /// Integration test against a real PostgreSQL. Ignored by
    /// default; CI's database job runs it explicitly with
    /// `DATABASE_URL` pointing at a throwaway database
    /// (`cargo nextest run -p outgoing-postgres-relora
    /// --run-ignored only`). Migrations are idempotent, so
    /// re-running against the same database is safe.
    #[tokio::test]
    #[ignore = "requires DATABASE_URL pointing at a real PostgreSQL"]
    async fn migrations_are_idempotent_against_real_postgres() {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let repository = PostgresNoteRepository::connect(&url).await.unwrap();
        let migrator = repository.migrator();

        migrator.migrate().await.unwrap();
        let second_run = migrator.migrate().await.unwrap();
        assert_eq!(
            second_run.applied,
            Vec::<String>::new(),
            "migrations idempotent"
        );

        let status = migrator.migration_status().await.unwrap();
        assert_eq!(status.pending, Vec::<String>::new());
        migrator.check_readiness().await.unwrap();
    }
}
