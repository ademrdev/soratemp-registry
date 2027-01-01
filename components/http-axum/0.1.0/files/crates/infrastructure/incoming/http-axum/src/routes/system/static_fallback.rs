//! The static fallback: web assets and the SPA shell.

use axum::extract::State;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use domain::NoteRepository;

use crate::assets;
use crate::middlewares::CorrelationId;
use crate::types::AppState;

/// Everything else: static web assets and the SPA shell,
/// under the serving rules in [`crate::assets`].
pub async fn static_fallback<R: NoteRepository>(
    State(state): State<AppState<R>>,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    assets::serve(
        state.assets.as_ref(),
        &method,
        uri.path(),
        &headers,
        correlation.0,
    )
}
