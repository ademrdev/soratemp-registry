//! Pure domain types, rules and driven-port contracts.
//!
//! # Purpose
//!
//! The innermost hexagon layer, grouped one thing per file:
//! - [`entities`]: entities with identity.
//! - [`values`]: validated value objects. If a value of one of
//!   these types exists, it satisfies the domain rules.
//! - [`events`]: domain events.
//! - [`errors`]: business-invariant errors, returned by
//!   entities and value objects only.
//! - [`repositories`]: repository contracts — driven ports that
//!   store and retrieve domain objects — with their
//!   port-contract error beside the trait.
//! - [`ports`]: driven ports that act on the outside world
//!   (email, payments, publishing).
//! - [`services`]: domain services for pure rules spanning
//!   entities; see the module docs for when to add one.
//!
//! Generated without the example slice
//! (`architecture/hexagonal` option `example = false`), so the
//! modules start empty: add your first entity, value objects
//! and repository contract here.
//!
//! # Boundaries
//!
//! This crate depends on nothing but `thiserror` (add it back
//! to `Cargo.toml` when your first error type needs it; it is
//! omitted while unused). No database, HTTP, configuration,
//! serialisation or ORM types appear here, and it performs no
//! I/O. Timestamps are plain Unix seconds so the domain needs
//! no date/time library; adapters convert at their boundary.
//!
//! Repository and port traits are async without `async-trait`:
//! methods are plain functions returning [`BoxFuture`], a
//! std-only alias defined here and exported from the crate root.
//! The lifetime is explicit in every signature, implementations
//! write `Box::pin(async move { ... })`, and the traits stay
//! dyn-compatible so composition roots can swap adapters at
//! runtime.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod entities;
pub mod errors;
pub mod events;
pub mod ports;
pub mod repositories;
pub mod services;
pub mod values;

use std::future::Future;
use std::pin::Pin;

/// The future type returned by every repository and port method.
///
/// Std-only on purpose: the domain needs no `futures` dependency
/// and no `async-trait` macro, and the explicit `'a` lifetime
/// keeps borrowing visible in port signatures instead of hiding
/// it in generated code.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A boxed error source, kept for trusted logs only.
///
/// Port-contract errors carry the adapter's underlying error in
/// this form via `#[source]`; its text must never reach the
/// wire, where it could embed driver detail or data values.
pub type BoxError = Box<dyn std::error::Error + Send + Sync + 'static>;
