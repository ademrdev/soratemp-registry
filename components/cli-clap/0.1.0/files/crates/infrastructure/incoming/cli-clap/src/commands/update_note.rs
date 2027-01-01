//! `notes update <id>`: replace a note's title and body.

use application::dtos::UpdateNoteCommand;
use application::{Actor, NotesUseCases};
use domain::{NoteId, NoteRepository};

use crate::types::{CliError, format_note};

/// Replaces a note and renders the stored result.
///
/// # Errors
///
/// Returns [`CliError`] when the id is invalid, validation
/// fails, the note does not exist, or storage fails.
pub async fn run<R: NoteRepository>(
    use_cases: &NotesUseCases<R>,
    actor: &Actor,
    id: i64,
    title: String,
    body: String,
) -> Result<String, CliError> {
    let id = NoteId::new(id).map_err(application::AppError::from)?;
    let note = use_cases
        .update_note
        .execute(actor, UpdateNoteCommand { id, title, body })
        .await?;
    Ok(format_note(&note))
}
