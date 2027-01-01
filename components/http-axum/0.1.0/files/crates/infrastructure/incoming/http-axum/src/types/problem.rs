//! RFC 9457 `application/problem+json` error responses.
//!
//! One error shape for the whole API, with stable machine-readable
//! codes. Internal errors return a generic detail; the real error
//! is logged once, here at the boundary, with the correlation ID
//! (rule 6). Nothing driver- or storage-shaped reaches the client.

use application::AppError;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use domain::InvalidNote;

use super::{FieldErrorDto, ProblemDto};

/// An error response in problem+json shape, ready to return from
/// a handler or extractor rejection.
#[derive(Debug)]
pub struct ProblemResponse {
    status: StatusCode,
    code: &'static str,
    detail: String,
    errors: Option<Vec<FieldErrorDto>>,
    correlation_id: String,
    /// Detail for the log line only; never serialised. Holds the
    /// real error for 500s, whose client detail stays generic.
    log_detail: Option<String>,
}

impl ProblemResponse {
    /// Builds a problem response from its parts.
    fn new(
        status: StatusCode,
        code: &'static str,
        detail: impl Into<String>,
        correlation_id: String,
    ) -> Self {
        Self {
            status,
            code,
            detail: detail.into(),
            errors: None,
            correlation_id,
            log_detail: None,
        }
    }

    /// 404, code `not_found`.
    #[must_use]
    pub fn not_found(correlation_id: String) -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "the requested resource was not found",
            correlation_id,
        )
    }

    /// 401, code `unauthorized`. Returned by the authentication
    /// extractor seam when a project adds auth and the request
    /// carries no valid credentials.
    #[must_use]
    pub fn unauthorized(correlation_id: String) -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "authentication is required",
            correlation_id,
        )
    }

    /// 422, code `validation_failed`, with per-field errors.
    #[must_use]
    pub fn validation(errors: Vec<FieldErrorDto>, correlation_id: String) -> Self {
        let mut problem = Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "request validation failed",
            correlation_id,
        );
        problem.errors = Some(errors);
        problem
    }

    /// 400, code `bad_request`, for malformed request bodies.
    #[must_use]
    pub fn bad_request(detail: impl Into<String>, correlation_id: String) -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "bad_request",
            detail,
            correlation_id,
        )
    }

    /// 415, code `unsupported_media_type`.
    #[must_use]
    pub fn unsupported_media_type(correlation_id: String) -> Self {
        Self::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
            "expected a JSON request body",
            correlation_id,
        )
    }

    /// 503, code `not_ready`, for the readiness endpoint while
    /// storage is down or migrations are pending.
    #[must_use]
    pub fn not_ready(correlation_id: String) -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            "service is not ready",
            correlation_id,
        )
    }

    /// Maps an application error to its pinned status and
    /// code. Exhaustive, no wildcard: a new `AppError`
    /// variant breaks compilation here until a status/code
    /// decision is made. This table is the contract; tests
    /// pin every row.
    #[must_use]
    pub fn from_app_error(error: AppError, correlation_id: String) -> Self {
        match error {
            AppError::Invalid(invalid) => {
                Self::validation(vec![field_error(&invalid)], correlation_id)
            }
            AppError::NotFound { .. } => Self::not_found(correlation_id),
            AppError::AlreadyExists { entity, .. } => Self::new(
                StatusCode::CONFLICT,
                "already_exists",
                format!("the {entity} already exists"),
                correlation_id,
            ),
            AppError::Conflict { entity } => Self::new(
                StatusCode::CONFLICT,
                "conflict",
                format!("the request conflicts with the current {entity} state"),
                correlation_id,
            ),
            AppError::MissingReference { field } => Self::validation(
                vec![FieldErrorDto {
                    field: field.to_owned(),
                    message: format!("referenced {field} does not exist"),
                }],
                correlation_id,
            ),
            AppError::Unauthorized => Self::unauthorized(correlation_id),
            AppError::Unavailable { retryable, .. } => {
                let mut problem = Self::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "unavailable",
                    if retryable {
                        "a dependency is unavailable; retry later"
                    } else {
                        "a dependency is unavailable"
                    },
                    correlation_id,
                );
                problem.log_detail = Some(error_chain(&error));
                problem
            }
            AppError::UnknownOutcome { .. } => {
                let mut problem = Self::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "unknown_outcome",
                    "the outcome is unknown; check before retrying",
                    correlation_id,
                );
                problem.log_detail = Some(error_chain(&error));
                problem
            }
            AppError::Internal { .. } => {
                let mut problem = Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "an internal error occurred",
                    correlation_id,
                );
                problem.log_detail = Some(error_chain(&error));
                problem
            }
        }
    }

    /// The HTTP status this problem will be returned with.
    #[must_use]
    pub const fn status(&self) -> StatusCode {
        self.status
    }

    /// The stable machine-readable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }
}

/// Maps a domain validation error to the request field it came
/// from, so clients can highlight the right input.
#[must_use]
pub fn field_error(error: &InvalidNote) -> FieldErrorDto {
    let field = match error {
        InvalidNote::InvalidNoteId(_) => "id",
        InvalidNote::TitleEmpty | InvalidNote::TitleTooLong { .. } => "title",
        InvalidNote::BodyTooLong { .. } => "body",
        InvalidNote::UpdatedBeforeCreated { .. } => "updated_at",
    };
    FieldErrorDto {
        field: field.to_owned(),
        message: error.to_string(),
    }
}

/// Renders an error and its source chain for the log line.
/// Log-only: source text can carry driver detail and must
/// never reach the client.
fn error_chain(error: &AppError) -> String {
    use std::error::Error as _;
    let mut rendered = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        rendered.push_str(": ");
        rendered.push_str(&cause.to_string());
        source = cause.source();
    }
    rendered
}

impl IntoResponse for ProblemResponse {
    fn into_response(self) -> Response {
        // Log once, at the boundary, with the correlation ID.
        // Server errors carry the real detail in the log only;
        // client errors are expected traffic, logged quietly.
        let log_detail = self.log_detail.as_deref().unwrap_or(&self.detail);
        if self.status.is_server_error() {
            tracing::error!(
                status = self.status.as_u16(),
                code = self.code,
                correlation_id = %self.correlation_id,
                detail = %log_detail,
                "request failed"
            );
        } else if self.status == StatusCode::NOT_FOUND {
            tracing::info!(
                status = self.status.as_u16(),
                code = self.code,
                correlation_id = %self.correlation_id,
                "request not found"
            );
        } else {
            tracing::warn!(
                status = self.status.as_u16(),
                code = self.code,
                correlation_id = %self.correlation_id,
                detail = %log_detail,
                "request rejected"
            );
        }

        let dto = ProblemDto {
            type_: "about:blank".to_owned(),
            title: self.status.canonical_reason().unwrap_or("Error").to_owned(),
            status: self.status.as_u16(),
            detail: self.detail,
            code: self.code.to_owned(),
            correlation_id: self.correlation_id,
            errors: self.errors,
        };
        let body =
            serde_json::to_string(&dto).unwrap_or_else(|_| "{\"code\":\"internal\"}".to_owned());
        Response::builder()
            .status(self.status)
            .header(header::CONTENT_TYPE, "application/problem+json")
            .body(axum::body::Body::from(body))
            .unwrap_or_else(|_| {
                // Building a response from a status, one header and
                // a string body cannot realistically fail; stay
                // panic-free anyway.
                let mut response = Response::new(axum::body::Body::empty());
                *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                response
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, thiserror::Error)]
    #[error("storage detail")]
    struct Source;

    #[test]
    fn app_error_mapping_table_is_pinned() {
        let cases = [
            (
                AppError::Invalid(InvalidNote::TitleEmpty),
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
            ),
            (
                AppError::NotFound {
                    entity: "note",
                    id: "1".to_owned(),
                },
                StatusCode::NOT_FOUND,
                "not_found",
            ),
            (
                AppError::AlreadyExists {
                    entity: "note",
                    field: "id",
                },
                StatusCode::CONFLICT,
                "already_exists",
            ),
            (
                AppError::Conflict { entity: "note" },
                StatusCode::CONFLICT,
                "conflict",
            ),
            (
                AppError::MissingReference { field: "author_id" },
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
            ),
            (
                AppError::Unauthorized,
                StatusCode::UNAUTHORIZED,
                "unauthorized",
            ),
            (
                AppError::Unavailable {
                    retryable: true,
                    source: Box::new(Source),
                },
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
            ),
            (
                AppError::Unavailable {
                    retryable: false,
                    source: Box::new(Source),
                },
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
            ),
            (
                AppError::UnknownOutcome {
                    source: Box::new(Source),
                },
                StatusCode::SERVICE_UNAVAILABLE,
                "unknown_outcome",
            ),
            (
                AppError::Internal {
                    source: Box::new(Source),
                },
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
            ),
        ];
        for (error, status, code) in cases {
            let problem = ProblemResponse::from_app_error(error, "corr".to_owned());
            assert_eq!(problem.status(), status);
            assert_eq!(problem.code(), code);
        }
    }

    #[test]
    fn domain_errors_name_their_field() {
        assert_eq!(field_error(&InvalidNote::TitleEmpty).field, "title");
        assert_eq!(
            field_error(&InvalidNote::BodyTooLong {
                max: 10_000,
                actual: 10_001
            })
            .field,
            "body"
        );
        assert_eq!(field_error(&InvalidNote::InvalidNoteId(0)).field, "id");
    }

    #[test]
    fn internal_detail_is_generic_and_source_stays_in_the_log() {
        let problem = ProblemResponse::from_app_error(
            AppError::Internal {
                source: Box::new(Source),
            },
            "corr".to_owned(),
        );
        assert_eq!(problem.detail, "an internal error occurred");
        assert!(
            problem
                .log_detail
                .as_deref()
                .is_some_and(|detail| detail.contains("storage detail"))
        );
    }
}
