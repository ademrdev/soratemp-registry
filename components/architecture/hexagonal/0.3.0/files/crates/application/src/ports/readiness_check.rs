//! The `ReadinessCheck` operational port.

use domain::BoxFuture;

use crate::ports::ReadinessError;

/// Whether the service may take traffic.
///
/// The website binary exposes this as `GET /ready`. For the
/// database adapters, ready means storage answers and no
/// migrations are pending.
// Explicit lifetimes are deliberate in port signatures: no
// hidden lifetimes, and IDE completion shows the borrowing.
#[allow(clippy::elidable_lifetime_names)]
pub trait ReadinessCheck: Send + Sync {
    /// Succeeds when the service is ready.
    ///
    /// # Errors
    ///
    /// Returns [`ReadinessError`] when not ready, for any
    /// reason (storage down, migrations pending, ...).
    fn check_readiness<'a>(&'a self) -> BoxFuture<'a, Result<(), ReadinessError>>;
}
