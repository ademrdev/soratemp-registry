//! `GET /api/notes`: list notes, newest first.

use application::dtos::ListNotesQuery;
use axum::Json;
use axum::extract::State;
use domain::NoteRepository;

use crate::middlewares::{AuthenticatedActor, CorrelationId};
use crate::types::{AppState, NoteDto, ProblemResponse};

/// Lists notes, newest first.
///
/// # Errors
///
/// A mapped application error (503 `unavailable` on storage
/// failure).
pub async fn list_notes<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
) -> Result<Json<Vec<NoteDto>>, ProblemResponse> {
    let result = state
        .use_cases
        .list_notes
        .execute(&actor, ListNotesQuery)
        .await
        .map_err(|error| ProblemResponse::from_app_error(error, correlation.0))?;
    Ok(Json(result.notes.iter().map(NoteDto::from).collect()))
}
