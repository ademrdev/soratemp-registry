//! `GET /health`: liveness.

use axum::Json;

/// Liveness: always 200 while the process runs; dependency
/// health is `/ready`'s job.
pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}
