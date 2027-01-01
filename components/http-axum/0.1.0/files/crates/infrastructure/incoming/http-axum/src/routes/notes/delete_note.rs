//! `DELETE /api/notes/{id}`: delete a note.

use application::dtos::DeleteNoteCommand;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use domain::NoteRepository;

use super::parse_id;
use crate::middlewares::{AuthenticatedActor, CorrelationId};
use crate::types::{AppState, ProblemResponse};

/// Deletes a note, 204 on success.
///
/// # Errors
///
/// 404 `not_found` when the note does not exist.
pub async fn delete_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    Path(id): Path<String>,
) -> Result<StatusCode, ProblemResponse> {
    let id = parse_id(&id, correlation.0.clone())?;
    state
        .use_cases
        .delete_note
        .execute(&actor, DeleteNoteCommand { id })
        .await
        .map_err(|error| ProblemResponse::from_app_error(error, correlation.0))?;
    Ok(StatusCode::NO_CONTENT)
}
