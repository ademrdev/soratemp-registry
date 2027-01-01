//! Cross-cutting request handling, one middleware/extractor
//! per file: correlation IDs and the authentication seam.

mod auth;
mod correlation;

pub use auth::AuthenticatedActor;
pub use correlation::{CorrelationId, correlation_middleware};
