//! Route registration, grouped by resource: `notes/` (one
//! file per operation, named like the use case and repository
//! method) and `system/` (health, readiness, public config,
//! fallbacks).

pub mod notes;
pub mod system;

use axum::Router;
use axum::routing::{any, get, post};
use domain::NoteRepository;
use tower_http::compression::CompressionLayer;

use crate::middlewares::correlation_middleware;
use crate::types::AppState;

/// Builds the full HTTP router over `state`: API,
/// health/readiness, and the static fallback.
pub fn router<R: NoteRepository + 'static>(state: AppState<R>) -> Router {
    Router::new()
        .route("/health", get(system::health))
        .route("/ready", get(system::ready::<R>))
        .route("/api/config", get(system::config::<R>))
        .route(
            "/api/notes",
            post(notes::create_note::<R>).get(notes::list_notes::<R>),
        )
        .route(
            "/api/notes/{id}",
            get(notes::get_note::<R>)
                .put(notes::update_note::<R>)
                .delete(notes::delete_note::<R>),
        )
        // Unknown API paths are JSON 404s, never the SPA shell.
        .route("/api", any(system::api_not_found))
        .route("/api/{*rest}", any(system::api_not_found))
        // Compression for the API routes above only. Static
        // files are precompressed; stacking middleware on them
        // would double-compress. `route_layer` applies to the
        // routes registered so far, not the fallback added
        // after it.
        .route_layer(CompressionLayer::new())
        .fallback(system::static_fallback::<R>)
        .with_state(state)
        .layer(axum::middleware::from_fn(correlation_middleware))
}
