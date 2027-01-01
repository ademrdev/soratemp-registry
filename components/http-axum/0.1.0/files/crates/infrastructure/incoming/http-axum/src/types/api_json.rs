//! `ApiJson`: the JSON body extractor whose rejections are
//! problem responses.

use axum::Json;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;

use super::{FieldErrorDto, ProblemResponse};
use crate::middlewares::CorrelationId;

/// JSON body extractor whose rejections are problem
/// responses.
///
/// Axum's default `Json` rejection is plain text; the API
/// contract is one error shape, so every failure mode is
/// mapped here: malformed JSON is 400 `bad_request`,
/// well-formed JSON that does not fit the DTO is 422
/// `validation_failed`, and a missing JSON content type is
/// 415 `unsupported_media_type`.
#[derive(Debug)]
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ProblemResponse;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let correlation_id = CorrelationId::from_extensions(request.extensions()).0;
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(match rejection.status() {
                StatusCode::UNPROCESSABLE_ENTITY => ProblemResponse::validation(
                    vec![FieldErrorDto {
                        field: "body".to_owned(),
                        message: rejection.body_text(),
                    }],
                    correlation_id,
                ),
                StatusCode::UNSUPPORTED_MEDIA_TYPE => {
                    ProblemResponse::unsupported_media_type(correlation_id)
                }
                _ => ProblemResponse::bad_request(rejection.body_text(), correlation_id),
            }),
        }
    }
}
