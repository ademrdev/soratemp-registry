//! The note-repository conformance suite.

// This crate is test-support: assertions are its entire
// purpose, and a failed assertion must fail the adapter's
// test run with a readable message. The production panic
// lints therefore do not apply here (rule 7 exempts tests).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::future::Future;

use domain::{NewNote, NoteId, NoteRepository, RepositoryError};

/// Runs the full [`NoteRepository`] contract suite.
///
/// `factory` must return a repository over fresh, migrated,
/// empty storage (for a shared database, the factory empties
/// the notes table first). The suite creates, reads, updates
/// and deletes its own notes and leaves storage empty.
///
/// # Panics
///
/// Panics with a descriptive message on the first contract
/// violation — that is the point: the calling adapter test
/// fails.
pub async fn run_note_repository_conformance<R, F, Fut>(factory: F)
where
    R: NoteRepository,
    F: FnOnce() -> Fut,
    Fut: Future<Output = R>,
{
    let repository = factory().await;
    let missing = NoteId::new(999_999).unwrap();

    // Empty storage: list is empty, get of a missing id is
    // None (absence is a normal answer, not NotFound).
    assert_eq!(
        repository.list_notes().await.unwrap(),
        Vec::new(),
        "fresh repository must list no notes"
    );
    assert!(
        repository.get_note(missing).await.unwrap().is_none(),
        "get_note of a missing id must be None"
    );

    // Create returns generated id and timestamps; get reads
    // back the same note.
    let first = repository
        .create_note(NewNote::new("First", "body").unwrap())
        .await
        .unwrap();
    assert!(first.id.get() > 0, "generated id must be positive");
    assert!(first.created_at_unix > 0, "created_at must be stamped");
    assert!(
        first.updated_at_unix >= first.created_at_unix,
        "updated_at must not precede created_at"
    );
    let fetched = repository.get_note(first.id).await.unwrap().unwrap();
    assert_eq!(fetched, first, "get_note must round-trip the note");

    // Listing is newest first (id descending breaks
    // same-second ties).
    let second = repository
        .create_note(NewNote::new("Second", "").unwrap())
        .await
        .unwrap();
    assert!(second.id.get() > first.id.get());
    let listed = repository.list_notes().await.unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].id, second.id, "newest note first");
    assert_eq!(listed[1].id, first.id);

    // Title trimming is a domain rule the adapter must not
    // undo: stored title is the trimmed one.
    let trimmed = repository
        .create_note(NewNote::new("  Trimmed  ", "body").unwrap())
        .await
        .unwrap();
    assert_eq!(trimmed.title.as_str(), "Trimmed");
    assert!(repository.delete_note(trimmed.id).await.unwrap());

    // Update replaces title/body and returns the stored note.
    let updated = repository
        .update_note(first.id, NewNote::new("Renamed", "new body").unwrap())
        .await
        .unwrap();
    assert_eq!(updated.title.as_str(), "Renamed");
    assert_eq!(updated.body.as_str(), "new body");
    assert_eq!(updated.created_at_unix, first.created_at_unix);
    assert!(updated.updated_at_unix >= first.updated_at_unix);

    // Update is a must-exist write: missing id is NotFound.
    let error = repository
        .update_note(missing, NewNote::new("Nope", "").unwrap())
        .await
        .unwrap_err();
    assert!(
        matches!(error, RepositoryError::NotFound),
        "update of a missing note must be NotFound, got {error:?}"
    );

    // Delete reports whether a row was removed; deleting
    // again is false, not an error. Get after delete is None.
    assert!(repository.delete_note(first.id).await.unwrap());
    assert!(
        !repository.delete_note(first.id).await.unwrap(),
        "second delete must report false"
    );
    assert!(repository.get_note(first.id).await.unwrap().is_none());

    // Leave storage empty for the next run against a shared
    // database.
    assert!(repository.delete_note(second.id).await.unwrap());
    assert_eq!(repository.list_notes().await.unwrap(), Vec::new());
}
