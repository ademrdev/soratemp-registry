//! Driven ports that act on the outside world: sending email,
//! charging a card, publishing a message, generating a file.
//!
//! The split from [`crate::repositories`] is a placement rule,
//! not a mechanism difference: if it stores and retrieves
//! domain objects (database, file storage, search index, cache
//! of domain objects) it is a repository; if it performs an
//! action in the outside world it is a port. Both are traits
//! owned by the domain, implemented by outgoing adapters, with
//! plain `fn` methods returning [`crate::BoxFuture`] and their
//! port-contract error type in a sibling file beside the trait
//! (for example `ports/email_sender.rs` next to
//! `ports/email_sender_error.rs`).
//!
//! The example notes slice needs no such port, so this module
//! is intentionally empty. Operational ports (migration,
//! readiness) are the documented exception: they live in the
//! application crate, because they are infrastructure concerns,
//! not business capabilities.
