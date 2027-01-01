//! Shared repository conformance suites (test-support only).
//!
//! # Purpose
//!
//! One suite per repository contract, run by every outgoing
//! adapter against its real storage, asserting the contract
//! semantics (absence is `None`, update of a missing row is
//! `NotFound`, delete reports whether a row was removed,
//! listing order, and so on). This catches semantic drift
//! between adapters — the main risk of swappable persistence.
//!
//! Generated without the example slice
//! (`architecture/hexagonal` option `example = false`), so no
//! suite ships yet: add one module per repository contract
//! here when your first outgoing adapter lands, and call it
//! from the adapter's integration tests with a factory that
//! returns a fresh, migrated, empty repository.
//!
//! # Boundaries
//!
//! Depends on `domain` only (add the dependency back when the
//! first suite needs it); never on a concrete adapter.
//! Adapters dev-depend on this crate. Production code must
//! not depend on this crate.
