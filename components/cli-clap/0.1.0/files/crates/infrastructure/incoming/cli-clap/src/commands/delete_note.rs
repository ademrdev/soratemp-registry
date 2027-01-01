//! `notes delete <id>`: delete a note.

use application::dtos::DeleteNoteCommand;
use application::{Actor, NotesUseCases};
use domain::{NoteId, NoteRepository};

use crate::types::CliError;

/// Deletes a note.
///
/// # Errors
///
/// Returns [`CliError`] when the id is invalid, the note
/// does not exist, or storage fails.
pub async fn run<R: NoteRepository>(
    use_cases: &NotesUseCases<R>,
    actor: &Actor,
    id: i64,
) -> Result<String, CliError> {
    let note_id = NoteId::new(id).map_err(application::AppError::from)?;
    use_cases
        .delete_note
        .execute(actor, DeleteNoteCommand { id: note_id })
        .await?;
    Ok(format!("deleted note {id}"))
}
