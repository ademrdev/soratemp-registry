//! `seed`: development-only sample data.

use application::dtos::{CreateNoteCommand, ListNotesQuery};
use application::{Actor, NotesUseCases};
use domain::NoteRepository;

use crate::types::CliError;

/// Inserts sample notes when allowed and no notes exist yet.
/// `allow_seed` is decided by the composition root (false in
/// production); this adapter never reads the environment.
///
/// # Errors
///
/// Returns [`CliError::SeedRefused`] when seeding is not
/// allowed, or a use-case error on storage failure.
pub async fn run<R: NoteRepository>(
    use_cases: &NotesUseCases<R>,
    actor: &Actor,
    allow_seed: bool,
) -> Result<String, CliError> {
    if !allow_seed {
        return Err(CliError::SeedRefused);
    }
    let existing = use_cases.list_notes.execute(actor, ListNotesQuery).await?;
    if !existing.notes.is_empty() {
        return Ok("seed skipped: notes already exist".to_owned());
    }
    let samples = [
        (
            "Welcome",
            "This is a seeded example note. Delete it freely.",
        ),
        (
            "How this template works",
            "Notes flow domain -> application -> adapters. \
             Replace this slice with your own feature.",
        ),
    ];
    for (title, body) in samples {
        use_cases
            .create_note
            .execute(
                actor,
                CreateNoteCommand {
                    title: title.to_owned(),
                    body: body.to_owned(),
                },
            )
            .await?;
    }
    Ok(format!("seeded {} notes", samples.len()))
}
