//! `PUT /api/notes/{id}`: replace a note.

use application::dtos::UpdateNoteCommand;
use axum::Json;
use axum::extract::{Path, State};
use domain::NoteRepository;

use super::{parse_id, validate_input};
use crate::middlewares::{AuthenticatedActor, CorrelationId};
use crate::types::{ApiJson, AppState, NoteDto, ProblemResponse, UpdateNoteRequest};

/// Replaces a note's title and body.
///
/// # Errors
///
/// 422 `validation_failed` with field errors, 404
/// `not_found` when the note does not exist, or a mapped
/// application error.
pub async fn update_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    Path(id): Path<String>,
    ApiJson(request): ApiJson<UpdateNoteRequest>,
) -> Result<Json<NoteDto>, ProblemResponse> {
    let id = parse_id(&id, correlation.0.clone())?;
    validate_input(&request.title, &request.body, correlation.0.clone())?;
    let note = state
        .use_cases
        .update_note
        .execute(
            &actor,
            UpdateNoteCommand {
                id,
                title: request.title,
                body: request.body,
            },
        )
        .await
        .map_err(|error| ProblemResponse::from_app_error(error, correlation.0))?;
    Ok(Json(NoteDto::from(&note)))
}
