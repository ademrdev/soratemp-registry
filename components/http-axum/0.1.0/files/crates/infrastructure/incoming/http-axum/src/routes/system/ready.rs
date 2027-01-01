//! `GET /ready`: readiness.

use axum::Json;
use axum::extract::{Extension, State};
use domain::NoteRepository;

use crate::middlewares::CorrelationId;
use crate::types::{AppState, ProblemResponse};

/// Readiness: 200 when storage answers and no migrations are
/// pending, otherwise 503 problem+json. The website
/// observes; it never migrates on startup. The specific
/// reason is logged by the readiness check's caller chain,
/// not exposed to clients.
///
/// # Errors
///
/// 503 `not_ready` problem response when not ready.
pub async fn ready<R: NoteRepository>(
    State(state): State<AppState<R>>,
    Extension(correlation): Extension<CorrelationId>,
) -> Result<Json<serde_json::Value>, ProblemResponse> {
    state
        .readiness
        .check_readiness()
        .await
        .map_err(|_| ProblemResponse::not_ready(correlation.0))?;
    Ok(Json(serde_json::json!({ "status": "ready" })))
}
