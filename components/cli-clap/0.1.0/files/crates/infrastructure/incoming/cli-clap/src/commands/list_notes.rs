//! `notes list`: list notes, newest first.

use application::dtos::ListNotesQuery;
use application::{Actor, NotesUseCases};
use domain::NoteRepository;

use crate::types::CliError;

/// Lists notes as `id<TAB>title` lines, or `no notes`.
///
/// # Errors
///
/// Returns [`CliError`] on storage failure.
pub async fn run<R: NoteRepository>(
    use_cases: &NotesUseCases<R>,
    actor: &Actor,
) -> Result<String, CliError> {
    let result = use_cases.list_notes.execute(actor, ListNotesQuery).await?;
    if result.notes.is_empty() {
        Ok("no notes".to_owned())
    } else {
        Ok(result
            .notes
            .iter()
            .map(|note| format!("{}\t{}", note.id, note.title))
            .collect::<Vec<_>>()
            .join("\n"))
    }
}
