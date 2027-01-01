//! `notes create`: create a note.

use application::dtos::CreateNoteCommand;
use application::{Actor, NotesUseCases};
use domain::NoteRepository;

use crate::types::{CliError, format_note};

/// Creates a note and renders it.
///
/// # Errors
///
/// Returns [`CliError`] on validation or storage failure.
pub async fn run<R: NoteRepository>(
    use_cases: &NotesUseCases<R>,
    actor: &Actor,
    title: String,
    body: String,
) -> Result<String, CliError> {
    let result = use_cases
        .create_note
        .execute(actor, CreateNoteCommand { title, body })
        .await?;
    Ok(format_note(&result.note))
}
