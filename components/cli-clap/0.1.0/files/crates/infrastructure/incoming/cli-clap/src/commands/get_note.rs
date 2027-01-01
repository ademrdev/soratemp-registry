//! `notes get <id>`: show one note.

use application::dtos::GetNoteQuery;
use application::{Actor, NotesUseCases};
use domain::{NoteId, NoteRepository};

use crate::types::{CliError, format_note};

/// Shows one note.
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
    let id = NoteId::new(id).map_err(application::AppError::from)?;
    let note = use_cases
        .get_note
        .execute(actor, GetNoteQuery { id })
        .await?;
    Ok(format_note(&note))
}
