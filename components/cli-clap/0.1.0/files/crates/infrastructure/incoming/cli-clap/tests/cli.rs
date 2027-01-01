//! CLI behaviour through `run`, against in-memory fakes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::sync::Mutex;

use application::{
    AppError, MigrationError, MigrationReport, MigrationRunner, MigrationStatus, NotesUseCases,
};
use clap::Parser as _;
use domain::{BoxFuture, InvalidNote, NewNote, Note, NoteId, NoteRepository, RepositoryError};
use incoming_cli_clap::{Cli, CliError, run};

/// Minimal in-memory fake repository for CLI behaviour tests.
#[derive(Debug, Default)]
struct FakeRepository {
    notes: Mutex<Vec<Note>>,
}

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl NoteRepository for FakeRepository {
    fn create_note<'a>(&'a self, input: NewNote) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            let mut notes = self.notes.lock().unwrap();
            let id = i64::try_from(notes.len()).unwrap() + 1;
            let note = Note {
                id: NoteId::new(id).unwrap(),
                title: input.title,
                body: input.body,
                created_at_unix: 1_700_000_000,
                updated_at_unix: 1_700_000_000,
            };
            notes.push(note.clone());
            Ok(note)
        })
    }

    fn list_notes<'a>(&'a self) -> BoxFuture<'a, Result<Vec<Note>, RepositoryError>> {
        Box::pin(async move { Ok(self.notes.lock().unwrap().clone()) })
    }

    fn get_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<Option<Note>, RepositoryError>> {
        Box::pin(async move {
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
            let mut notes = self.notes.lock().unwrap();
            let note = notes
                .iter_mut()
                .find(|note| note.id == id)
                .ok_or(RepositoryError::NotFound)?;
            note.title = input.title;
            note.body = input.body;
            Ok(note.clone())
        })
    }

    fn delete_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<bool, RepositoryError>> {
        Box::pin(async move {
            let mut notes = self.notes.lock().unwrap();
            let before = notes.len();
            notes.retain(|note| note.id != id);
            Ok(notes.len() != before)
        })
    }
}

/// Fake migrator with one pending migration that applies once.
#[derive(Debug, Default)]
struct FakeMigrator {
    applied: Mutex<bool>,
}

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl MigrationRunner for FakeMigrator {
    fn migrate<'a>(&'a self) -> BoxFuture<'a, Result<MigrationReport, MigrationError>> {
        Box::pin(async move {
            let mut applied = self.applied.lock().unwrap();
            if *applied {
                Ok(MigrationReport::default())
            } else {
                *applied = true;
                Ok(MigrationReport {
                    applied: vec!["20261231050000_create_notes".to_owned()],
                })
            }
        })
    }

    fn migration_status<'a>(&'a self) -> BoxFuture<'a, Result<MigrationStatus, MigrationError>> {
        Box::pin(async move {
            if *self.applied.lock().unwrap() {
                Ok(MigrationStatus {
                    applied: vec!["20261231050000_create_notes".to_owned()],
                    pending: Vec::new(),
                })
            } else {
                Ok(MigrationStatus {
                    applied: Vec::new(),
                    pending: vec!["20261231050000_create_notes".to_owned()],
                })
            }
        })
    }
}

fn parse(args: &[&str]) -> Cli {
    Cli::try_parse_from(args).unwrap()
}

#[tokio::test]
async fn notes_flow_through_run() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let migrator = FakeMigrator::default();

    let out = run(
        parse(&["cli", "notes", "list"]),
        &use_cases,
        &migrator,
        true,
    )
    .await
    .unwrap();
    assert_eq!(out, "no notes");

    let out = run(
        parse(&[
            "cli", "notes", "create", "--title", "Hello", "--body", "World",
        ]),
        &use_cases,
        &migrator,
        true,
    )
    .await
    .unwrap();
    assert!(out.contains("title: Hello"), "{out}");

    let out = run(
        parse(&["cli", "notes", "list"]),
        &use_cases,
        &migrator,
        true,
    )
    .await
    .unwrap();
    assert_eq!(out, "1\tHello");

    let out = run(
        parse(&["cli", "notes", "delete", "1"]),
        &use_cases,
        &migrator,
        true,
    )
    .await
    .unwrap();
    assert_eq!(out, "deleted note 1");
}

#[tokio::test]
async fn migrate_reports_applied_then_nothing_pending() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let migrator = FakeMigrator::default();

    let out = run(
        parse(&["cli", "migrate", "status"]),
        &use_cases,
        &migrator,
        true,
    )
    .await
    .unwrap();
    assert_eq!(out, "pending 20261231050000_create_notes");

    let out = run(parse(&["cli", "migrate"]), &use_cases, &migrator, true)
        .await
        .unwrap();
    assert_eq!(out, "applied 20261231050000_create_notes");

    let out = run(parse(&["cli", "migrate"]), &use_cases, &migrator, true)
        .await
        .unwrap();
    assert_eq!(out, "no pending migrations");
}

#[tokio::test]
async fn seed_refuses_when_not_allowed() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let migrator = FakeMigrator::default();
    let err = run(parse(&["cli", "seed"]), &use_cases, &migrator, false)
        .await
        .unwrap_err();
    assert!(matches!(err, CliError::SeedRefused));
    assert_eq!(err.exit_code(), 1);
}

#[tokio::test]
async fn seed_inserts_once_then_skips() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let migrator = FakeMigrator::default();
    let out = run(parse(&["cli", "seed"]), &use_cases, &migrator, true)
        .await
        .unwrap();
    assert_eq!(out, "seeded 2 notes");
    let out = run(parse(&["cli", "seed"]), &use_cases, &migrator, true)
        .await
        .unwrap();
    assert_eq!(out, "seed skipped: notes already exist");
}

#[tokio::test]
async fn invalid_title_is_an_application_validation_error() {
    let use_cases = NotesUseCases::new(FakeRepository::default());
    let migrator = FakeMigrator::default();
    let err = run(
        parse(&["cli", "notes", "create", "--title", "   "]),
        &use_cases,
        &migrator,
        true,
    )
    .await
    .unwrap_err();
    assert!(matches!(
        err,
        CliError::Application(AppError::Invalid(InvalidNote::TitleEmpty))
    ));
    assert_eq!(err.to_string(), "note title must not be empty");
}
