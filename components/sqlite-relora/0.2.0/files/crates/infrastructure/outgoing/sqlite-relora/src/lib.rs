//! SQLite outgoing adapter, built on Relora.
//!
//! # Purpose
//!
//! Implements the domain [`NoteRepository`](domain::NoteRepository) contract
//! ([`SqliteNoteRepository`]) and the application operational
//! ports ([`SqliteMigrator`]: `MigrationRunner` +
//! `ReadinessCheck`) over a SQLite database. Internals are
//! grouped one thing per file: `repositories/` (contract
//! implementations), `records/` (Relora models), `migrators/`
//! (operational ports), `errors/` (startup error and the
//! Relora-to-port error mapping). Migrations live in this
//! crate's `migrations/` directory and are embedded in the
//! binary at compile time. This is the template's default
//! backend: it runs with no external service.
//!
//! # Boundaries
//!
//! Relora models and driver errors stay inside this crate.
//! The repository converts rows to domain types and maps
//! Relora errors into the domain
//! [`RepositoryError`](domain::RepositoryError) via a free
//! function (the orphan rule forbids a `From` impl between
//! two foreign types); nothing storage-shaped leaks inwards.
//! The adapter receives its database path from the composition
//! root and reads no environment itself.
//!
//! SQLite operational notes: run a single instance against
//! one file on a persistent volume, and back the file up (for
//! example with Litestream). If the project outgrows that,
//! keep the PostgreSQL adapter instead.
//!
//! # Removal
//!
//! To remove SQLite: delete this crate, its workspace member
//! and dependency entries, the `sqlite` feature wiring, the
//! `APP_SQLITE_PATH` variable, and the SQLite arms in the
//! binaries. See the component description in the Soratemp registry.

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
pub use migrators::SqliteMigrator;
pub use repositories::SqliteNoteRepository;
