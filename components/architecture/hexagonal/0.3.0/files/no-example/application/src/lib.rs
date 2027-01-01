//! Use cases and DTOs: the application core of the hexagon.
//!
//! # Purpose
//!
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
//! Generated without the example slice
//! (`architecture/hexagonal` option `example = false`), so
//! there are no use cases or DTOs yet: add `use_cases/` (one
//! use case per file; the use-case struct is the driving port
//! — no trait per use case, no application `services/` layer)
//! and `dtos/` (commands, queries and results in application
//! terms, distinct from wire DTOs in driving adapters) with
//! your first feature.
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
mod error;
pub mod ports;

pub use actor::Actor;
pub use error::AppError;
pub use ports::{
    MigrationError, MigrationReport, MigrationRunner, MigrationStatus, ReadinessCheck,
    ReadinessError,
};
