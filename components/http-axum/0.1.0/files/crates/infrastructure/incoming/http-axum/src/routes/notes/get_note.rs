//! `GET /api/notes/{id}`: fetch one note.

use application::dtos::GetNoteQuery;
use axum::Json;
use axum::extract::{Path, State};
use domain::NoteRepository;

use super::parse_id;
use crate::middlewares::{AuthenticatedActor, CorrelationId};
use crate::types::{AppState, NoteDto, ProblemResponse};

/// Fetches one note.
///
/// # Errors
///
/// 404 `not_found` when the note does not exist.
pub async fn get_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    Path(id): Path<String>,
) -> Result<Json<NoteDto>, ProblemResponse> {
    let id = parse_id(&id, correlation.0.clone())?;
    let note = state
        .use_cases
        .get_note
        .execute(&actor, GetNoteQuery { id })
        .await
        .map_err(|error| ProblemResponse::from_app_error(error, correlation.0))?;
    Ok(Json(NoteDto::from(&note)))
}
