//! The authentication seam.
//!
//! # This extractor is THE authentication point
//!
//! The template ships no authentication system: no accounts, no
//! sessions, no OAuth. [`AuthenticatedActor`] currently yields
//! [`Actor::anonymous`] for every request, and handlers pass the
//! actor into application commands, which is exactly where future
//! authorisation checks belong.
//!
//! When a project adds auth, implement it here and only here:
//! resolve the session cookie (see `docs/guides/authentication.md` for
//! the sanctioned pattern: server-side sessions, `HttpOnly` /
//! `Secure` / `SameSite` cookies, Argon2id password hashing, no
//! JWTs in `localStorage`), and return the 401 problem response
//! when credentials are absent or invalid:
//!
//! ```ignore
//! let correlation_id = CorrelationId::from_extensions(&parts.extensions);
//! let Some(session) = resolve_session(&parts.headers).await else {
//!     return Err(ProblemResponse::unauthorized(correlation_id.0));
//! };
//! Ok(Self(Actor::new(session.user_id)))
//! ```
//!
//! Handlers and the application layer need no changes: they
//! already receive an explicit actor on every command.

use application::Actor;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use super::correlation::CorrelationId;
use crate::types::ProblemResponse;

/// The authenticated actor for the current request.
///
/// Extracting this in a handler is how a route declares it needs
/// an actor; today every request is anonymous.
#[derive(Debug, Clone)]
pub struct AuthenticatedActor(pub Actor);

impl<S> FromRequestParts<S> for AuthenticatedActor
where
    S: Send + Sync,
{
    type Rejection = ProblemResponse;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        // Authentication point: resolve credentials from
        // `parts.headers` here. Until a project adds auth, every
        // request is anonymous. The correlation ID is read so the
        // future 401 carries it, like every problem response.
        // (When session resolution becomes async, make this an
        // `async fn` again.)
        let _correlation_id = CorrelationId::from_extensions(&parts.extensions);
        std::future::ready(Ok(Self(Actor::anonymous())))
    }
}
