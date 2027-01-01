//! The create-note use case.

use std::sync::Arc;

use domain::{NewNote, NoteRepository};

use crate::dtos::{CreateNoteCommand, CreateNoteResult, NoteResult};
use crate::{Actor, AppError};

/// Creates a note. The driving port for note creation.
#[derive(Debug)]
pub struct CreateNote<R> {
    repository: Arc<R>,
}

impl<R: NoteRepository> CreateNote<R> {
    /// Creates the use case over a shared repository.
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    /// Creates a note for `actor`, returning the stored note
    /// and the `NoteCreated` domain event.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Invalid`] when the title/body
    /// violate domain rules, or a mapped repository error
    /// ([`AppError::AlreadyExists`], [`AppError::Unavailable`],
    /// ...) when storage fails.
    pub async fn execute(
        &self,
        actor: &Actor,
        command: CreateNoteCommand,
    ) -> Result<CreateNoteResult, AppError> {
        // Authorisation point: check `actor` here when the
        // project gains per-user rules. The template allows
        // everyone.
        let _ = actor;
        let input = NewNote::new(command.title, command.body)?;
        let note = self
            .repository
            .create_note(input)
            .await
            .map_err(|error| AppError::from_repository(error, "note", None, "id"))?;
        let event = note.created_event();
        Ok(CreateNoteResult {
            note: NoteResult::from(note),
            event,
        })
    }
}
