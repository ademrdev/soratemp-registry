//! Unknown `/api/*` paths.

use axum::extract::Extension;

use crate::middlewares::CorrelationId;
use crate::types::ProblemResponse;

/// Unknown API paths: 404 problem+json, never HTML.
pub async fn api_not_found(Extension(correlation): Extension<CorrelationId>) -> ProblemResponse {
    ProblemResponse::not_found(correlation.0)
}
