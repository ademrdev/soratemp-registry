//! The list-notes use case.

use std::sync::Arc;

use domain::NoteRepository;

use crate::dtos::{ListNotesQuery, ListNotesResult, NoteResult};
use crate::{Actor, AppError};

/// Lists notes, newest first. The driving port for listing.
#[derive(Debug)]
pub struct ListNotes<R> {
    repository: Arc<R>,
}

impl<R: NoteRepository> ListNotes<R> {
    /// Creates the use case over a shared repository.
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    /// Lists notes for `actor`, newest first.
    ///
    /// # Errors
    ///
    /// Returns a mapped repository error when storage fails.
    pub async fn execute(
        &self,
        actor: &Actor,
        _query: ListNotesQuery,
    ) -> Result<ListNotesResult, AppError> {
        let _ = actor;
        let notes = self
            .repository
            .list_notes()
            .await
            .map_err(|error| AppError::from_repository(error, "note", None, "id"))?;
        Ok(ListNotesResult {
            notes: notes.into_iter().map(NoteResult::from).collect(),
        })
    }
}
