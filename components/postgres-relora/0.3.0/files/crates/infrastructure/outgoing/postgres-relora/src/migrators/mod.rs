//! Operational-port implementations (migration, readiness),
//! one per file.

mod postgres_migrator;

pub use postgres_migrator::PostgresMigrator;
