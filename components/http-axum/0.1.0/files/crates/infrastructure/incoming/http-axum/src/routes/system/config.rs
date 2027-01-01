//! `GET /api/config`: allowlisted public configuration.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, header};
use domain::NoteRepository;

use crate::types::{AppState, PublicConfigDto};

/// The allowlisted public configuration. `no-cache` because
/// it varies per deployment; the static frontend fetches it
/// at runtime.
pub async fn config<R: NoteRepository>(
    State(state): State<AppState<R>>,
) -> (HeaderMap, Json<PublicConfigDto>) {
    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    (headers, Json(PublicConfigDto::from(&state.public_config)))
}
