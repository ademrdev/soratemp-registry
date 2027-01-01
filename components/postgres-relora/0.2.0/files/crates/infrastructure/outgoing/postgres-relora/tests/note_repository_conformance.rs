//! The shared repository conformance suite against real
//! PostgreSQL — the same suite the SQLite adapter runs; see
//! `outgoing-conformance`.
//!
//! Ignored by default; CI's database job runs it explicitly
//! with `DATABASE_URL` pointing at a throwaway database
//! (`cargo nextest run -p outgoing-postgres-relora
//! --run-ignored only`), matching the crate's existing
//! real-database test convention.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use application::MigrationRunner as _;
use domain::NoteRepository as _;
use outgoing_postgres_relora::PostgresNoteRepository;

#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a real PostgreSQL"]
async fn postgres_repository_conforms_to_the_contract() {
    outgoing_conformance::run_note_repository_conformance(|| async {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let repository = PostgresNoteRepository::connect(&url).await.unwrap();
        repository.migrator().migrate().await.unwrap();
        // The suite requires empty storage; a shared database
        // may hold notes from an earlier run, so remove them
        // through the contract itself.
        for note in repository.list_notes().await.unwrap() {
            repository.delete_note(note.id).await.unwrap();
        }
        repository
    })
    .await;
}
