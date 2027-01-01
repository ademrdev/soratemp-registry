//! The shared repository conformance suite against real
//! SQLite (in-memory). The PostgreSQL adapter runs the same
//! suite; see `outgoing-conformance`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use application::MigrationRunner as _;
use outgoing_sqlite_relora::SqliteNoteRepository;

#[tokio::test]
async fn sqlite_repository_conforms_to_the_contract() {
    outgoing_conformance::run_note_repository_conformance(|| async {
        let repository = SqliteNoteRepository::connect(":memory:").await.unwrap();
        repository.migrator().migrate().await.unwrap();
        repository
    })
    .await;
}
