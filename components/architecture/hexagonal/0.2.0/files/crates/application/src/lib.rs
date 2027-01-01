//! Use cases and DTOs: the application core of the hexagon.
//!
//! # Purpose
//!
//! - [`use_cases`]: one use case per file
//!   ([`use_cases::CreateNote`], [`use_cases::ListNotes`],
//!   [`use_cases::GetNote`], [`use_cases::UpdateNote`],
//!   [`use_cases::DeleteNote`]). A use-case struct is the
//!   driving port — there is no trait per use case and no
//!   application `services/` layer; shared orchestration would
//!   justify one only when it genuinely appears.
//! - [`dtos`]: commands, queries and results in application
//!   terms, distinct from wire DTOs in driving adapters.
//! - [`Actor`]: the explicit principal every command carries.
//!   The template ships no authentication system, but the seam
//!   is real: when a project adds auth, the incoming adapter
//!   resolves the actor and use cases can authorise against it
//!   without signature changes.
//! - [`ports`]: operational ports only
//!   ([`ports::MigrationRunner`], [`ports::ReadinessCheck`]) —
//!   the documented exception to "ports live in domain",
//!   because migration/readiness are infrastructure concerns,
//!   not business capabilities. Business repositories and
//!   ports live in the domain crate.
//! - [`AppError`]: the one error use cases return and driving
//!   adapters match on, adding entity/id/field context to
//!   domain and repository errors.
//!
//! # Boundaries
//!
//! Depends on `domain` only (plus `thiserror`). This crate
//! reads no environment variables, performs no I/O of its own,
//! and names no transport, storage or framework type. Each
//! repository/port call a use case makes is atomic (one call,
//! one transaction in the adapter); a use case that must write
//! across repositories atomically needs a Unit of Work port —
//! see the project documentation for the sanctioned pattern.
//!
//! # Removal
//!
//! The notes use cases and DTOs are a removable example slice.
//! Replace them with your own use cases; keep ports only where
//! they earn their place through testing, isolation or
//! replaceability (rule 1, KISS).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod actor;
pub mod dtos;
mod error;
pub mod ports;
pub mod use_cases;

pub use actor::Actor;
pub use error::AppError;
pub use ports::{
    MigrationError, MigrationReport, MigrationRunner, MigrationStatus, ReadinessCheck,
    ReadinessError,
};
pub use use_cases::{CreateNote, DeleteNote, GetNote, ListNotes, NotesUseCases, UpdateNote};
