//! Shared repository conformance suite (test-support only).
//!
//! # Purpose
//!
//! One suite, run by every outgoing adapter against its real
//! storage, asserting the [`NoteRepository`](domain::NoteRepository) contract
//! semantics: `get_note` absence is `None`, update of a
//! missing note is
//! [`RepositoryError::NotFound`](domain::RepositoryError::NotFound),
//! delete reports whether a row was removed, listing is
//! newest first. This catches semantic drift between the
//! SQLite and PostgreSQL adapters — the main risk of
//! swappable persistence.
//!
//! # Boundaries
//!
//! Depends on `domain` only; never on a concrete adapter.
//! Adapters dev-depend on this crate and call
//! [`run_note_repository_conformance`] from their integration
//! tests with a factory that returns a fresh, migrated,
//! empty repository. Production code must not depend on this
//! crate.
//!
//! # Removal
//!
//! Part of the removable notes slice. When the slice goes,
//! replace the suite with one for your own repositories —
//! keep the pattern.

mod note_repository_suite;

pub use note_repository_suite::run_note_repository_conformance;
