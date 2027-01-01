//! PostgreSQL outgoing adapter, built on Relora.
//!
//! # Purpose
//!
//! Implements the domain [`NoteRepository`](domain::NoteRepository)
//! contract ([`PostgresNoteRepository`]) and the application
//! operational ports (`MigrationRunner` and `ReadinessCheck`,
//! via [`PostgresMigrator`]) over PostgreSQL. Internals are grouped
//! one thing per file: `repositories/` (contract
//! implementations), `records/` (Relora models), `migrators/`
//! (operational ports), `errors/` (startup error and the
//! Relora-to-port error mapping). Migrations live in this
//! crate's `migrations/` directory and are embedded in the
//! binary at compile time. This is the tested alternative to
//! the default SQLite adapter: choose it when the project
//! needs concurrent writers, multiple instances, or
//! managed-database operations.
//!
//! # Boundaries
//!
//! Relora models and driver errors stay inside this crate.
//! The repository converts rows to domain types and maps
//! Relora errors into the domain
//! [`RepositoryError`](domain::RepositoryError) via a free
//! function (the orphan rule forbids a `From` impl between
//! two foreign types); nothing storage-shaped leaks inwards.
//! The adapter receives its connection string from the
//! composition root (sourced from `DATABASE_URL`, a secret)
//! and reads no environment itself.
//!
//! # Removal
//!
//! To remove PostgreSQL: delete this crate, its workspace
//! member and dependency entries, the `postgres` feature
//! wiring, the `DATABASE_URL` variable, the PostgreSQL arms
//! in the binaries, and the PostgreSQL service from CI. See
//! the checklist in the root README.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod errors;
mod migrators;
mod records;
mod repositories;

pub use errors::AdapterError;
pub use migrators::PostgresMigrator;
pub use repositories::PostgresNoteRepository;
