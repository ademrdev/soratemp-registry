//! Use-case behaviour against an in-memory fake repository:
//! the isolation the hexagonal structure exists for. The fake
//! implements the domain repository contract (including
//! must-exist `NotFound` on update) with no database.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::sync::Mutex;

use application::dtos::{
    CreateNoteCommand, DeleteNoteCommand, GetNoteQuery, ListNotesQuery, UpdateNoteCommand,
};
use application::{Actor, AppError, NotesUseCases};
use domain::{BoxFuture, InvalidNote, NewNote, Note, NoteId, NoteRepository, RepositoryError};

/// In-memory fake repository.
#[derive(Debug, Default)]
struct FakeRepository {
    notes: Mutex<Vec<Note>>,
    next_id: Mutex<i64>,
    fail: bool,
}

impl FakeRepository {
    fn failing() -> Self {
        Self {
            fail: true,
            ..Self::default()
        }
    }

    fn guard(&self) -> Result<(), RepositoryError> {
        if self.fail {
            Err(RepositoryError::unavailable_retryable(FakeFailure))
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("fake storage failure")]
struct FakeFailure;

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl NoteRepository for FakeRepository {
    fn create_note<'a>(&'a self, input: NewNote) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            self.guard()?;
            let mut next_id = self.next_id.lock().unwrap();
            *next_id += 1;
            let note = Note {
                id: NoteId::new(*next_id).unwrap(),
                title: input.title,
                body: input.body,
                created_at_unix: 1_700_000_000 + *next_id,
                updated_at_unix: 1_700_000_000 + *next_id,
            };
            self.notes.lock().unwrap().push(note.clone());
            Ok(note)
        })
    }

    fn list_notes<'a>(&'a self) -> BoxFuture<'a, Result<Vec<Note>, RepositoryError>> {
        Box::pin(async move {
            self.guard()?;
            let mut notes = self.notes.lock().unwrap().clone();
            notes.sort_by_key(|note| std::cmp::Reverse((note.created_at_unix, note.id.get())));
            Ok(notes)
        })
    }

    fn get_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<Option<Note>, RepositoryError>> {
        Box::pin(async move {
            self.guard()?;
            Ok(self
                .notes
                .lock()
                .unwrap()
                .iter()
                .find(|note| note.id == id)
                .cloned())
        })
    }

    fn update_note<'a>(
        &'a self,
        id: NoteId,
        input: NewNote,
    ) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            self.guard()?;
            let mut notes = self.notes.lock().unwrap();
            let note = notes
                .iter_mut()
                .find(|note| note.id == id)
                .ok_or(RepositoryError::NotFound)?;
            note.title = input.title;
            note.body = input.body;
            note.updated_at_unix += 1;
            Ok(note.clone())
        })
    }

    fn delete_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<bool, RepositoryError>> {
        Box::pin(async move {
            self.guard()?;
            let mut notes = self.notes.lock().unwrap();
            let before = notes.len();
            notes.retain(|note| note.id != id);
            Ok(notes.len() != before)
        })
    }
}

fn command(title: &str) -> CreateNoteCommand {
    CreateNoteCommand {
        title: title.to_owned(),
        body: "body".to_owned(),
    }
}

#[tokio::test]
async fn create_then_get_round_trip_with_event() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let actor = Actor::anonymous();
    let created = use_cases
        .create_note
        .execute(&actor, command("First"))
        .await
        .unwrap();
    assert_eq!(created.event.note_id.get(), created.note.id);
    assert_eq!(created.event.title.as_str(), "First");

    let fetched = use_cases
        .get_note
        .execute(
            &actor,
            GetNoteQuery {
                id: NoteId::new(created.note.id).unwrap(),
            },
        )
        .await
        .unwrap();
    assert_eq!(fetched, created.note);
}

#[tokio::test]
async fn list_is_newest_first() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let actor = Actor::anonymous();
    use_cases
        .create_note
        .execute(&actor, command("Old"))
        .await
        .unwrap();
    use_cases
        .create_note
        .execute(&actor, command("New"))
        .await
        .unwrap();
    let listed = use_cases
        .list_notes
        .execute(&actor, ListNotesQuery)
        .await
        .unwrap();
    let titles: Vec<&str> = listed
        .notes
        .iter()
        .map(|note| note.title.as_str())
        .collect();
    assert_eq!(titles, vec!["New", "Old"]);
}

#[tokio::test]
async fn invalid_input_is_rejected_by_the_use_case() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let error = use_cases
        .create_note
        .execute(&Actor::anonymous(), command("   "))
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::Invalid(InvalidNote::TitleEmpty)));
}

#[tokio::test]
async fn get_missing_note_is_not_found_with_context() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let error = use_cases
        .get_note
        .execute(
            &Actor::anonymous(),
            GetNoteQuery {
                id: NoteId::new(99).unwrap(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        AppError::NotFound { entity: "note", ref id } if id == "99"
    ));
}

#[tokio::test]
async fn update_and_delete_missing_note_are_not_found() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let actor = Actor::anonymous();
    let missing = NoteId::new(99).unwrap();
    let error = use_cases
        .update_note
        .execute(
            &actor,
            UpdateNoteCommand {
                id: missing,
                title: "X".to_owned(),
                body: String::new(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::NotFound { .. }));
    let error = use_cases
        .delete_note
        .execute(&actor, DeleteNoteCommand { id: missing })
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::NotFound { .. }));
}

#[tokio::test]
async fn update_then_delete() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let actor = Actor::anonymous();
    let created = use_cases
        .create_note
        .execute(&actor, command("Before"))
        .await
        .unwrap();
    let id = NoteId::new(created.note.id).unwrap();
    let updated = use_cases
        .update_note
        .execute(
            &actor,
            UpdateNoteCommand {
                id,
                title: "After".to_owned(),
                body: "new".to_owned(),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.title, "After");
    let deleted = use_cases
        .delete_note
        .execute(&actor, DeleteNoteCommand { id })
        .await
        .unwrap();
    assert_eq!(deleted.id, id);
    let listed = use_cases
        .list_notes
        .execute(&actor, ListNotesQuery)
        .await
        .unwrap();
    assert_eq!(listed.notes, Vec::new());
}

#[tokio::test]
async fn storage_failure_maps_to_retryable_unavailable() {
    let use_cases = NotesUseCases::new(FakeRepository::failing());
    let error = use_cases
        .list_notes
        .execute(&Actor::anonymous(), ListNotesQuery)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        AppError::Unavailable {
            retryable: true,
            ..
        }
    ));
    assert!(error.is_retryable());
}
