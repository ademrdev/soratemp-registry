//! `POST /api/notes`: create a note.

use application::dtos::CreateNoteCommand;
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use domain::NoteRepository;

use super::validate_input;
use crate::middlewares::{AuthenticatedActor, CorrelationId};
use crate::types::{ApiJson, AppState, CreateNoteRequest, NoteDto, ProblemResponse};

/// Creates a note, 201 with `Location`.
///
/// # Errors
///
/// 422 `validation_failed` with field errors, or a mapped
/// application error.
pub async fn create_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    ApiJson(request): ApiJson<CreateNoteRequest>,
) -> Result<(StatusCode, HeaderMap, Json<NoteDto>), ProblemResponse> {
    validate_input(&request.title, &request.body, correlation.0.clone())?;
    let result = state
        .use_cases
        .create_note
        .execute(
            &actor,
            CreateNoteCommand {
                title: request.title,
                body: request.body,
            },
        )
        .await
        .map_err(|error| ProblemResponse::from_app_error(error, correlation.0))?;
    let mut headers = HeaderMap::new();
    if let Ok(location) = HeaderValue::from_str(&format!("/api/notes/{}", result.note.id)) {
        headers.insert(header::LOCATION, location);
    }
    Ok((
        StatusCode::CREATED,
        headers,
        Json(NoteDto::from(&result.note)),
    ))
}
