//! Correlation ID propagation.
//!
//! Every request gets a correlation ID: the caller's
//! `x-correlation-id` header when it is sane, otherwise a fresh
//! UUID. The ID is stored in request extensions (handlers and
//! problem responses read it from there), echoed in the response
//! header, and attached to the per-request tracing span, so one
//! ID ties together the client-visible error and the server logs.

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument as _;

/// The correlation ID for the current request, in extensions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrelationId(pub String);

impl CorrelationId {
    /// Reads the ID from request extensions, generating one when
    /// the middleware did not run (defensive; the router always
    /// installs it). Problem responses must never lack an ID.
    #[must_use]
    pub fn from_extensions(extensions: &axum::http::Extensions) -> Self {
        extensions
            .get::<Self>()
            .cloned()
            .unwrap_or_else(|| Self(uuid::Uuid::new_v4().to_string()))
    }
}

/// Whether a caller-supplied correlation ID is safe to propagate:
/// bounded length, printable ASCII, no whitespace. Anything else
/// is replaced rather than reflected into headers and logs.
fn is_sane(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && byte != b'"')
}

/// Middleware: assigns the correlation ID, opens the request span,
/// and echoes the ID in the response header.
pub async fn correlation_middleware(mut request: Request, next: Next) -> Response {
    let correlation_id = request
        .headers()
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| is_sane(value))
        .map_or_else(|| uuid::Uuid::new_v4().to_string(), ToOwned::to_owned);

    let span = tracing::info_span!(
        "http_request",
        method = %request.method(),
        path = %request.uri().path(),
        correlation_id = %correlation_id,
    );
    request
        .extensions_mut()
        .insert(CorrelationId(correlation_id.clone()));

    let mut response = next.run(request).instrument(span).await;
    if let Ok(header) = HeaderValue::from_str(&correlation_id) {
        response.headers_mut().insert("x-correlation-id", header);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sane_ids_are_bounded_printable_ascii() {
        assert!(is_sane("abc-123_XYZ"));
        assert!(!is_sane(""));
        assert!(!is_sane("has space"));
        assert!(!is_sane("quote\"inside"));
        assert!(!is_sane(&"a".repeat(129)));
        assert!(is_sane(&"a".repeat(128)));
    }
}
