//! `SqliteNoteRepository`: the domain `NoteRepository`
//! contract over SQLite via Relora.

use std::path::Path;

use domain::{BoxFuture, NewNote, Note, NoteId, NoteRepository, RepositoryError};
use relora::sqlite::Database;

use crate::errors::{AdapterError, map_relora_error};
use crate::migrators::SqliteMigrator;
use crate::records::{NoteRecord, new_record, update_record};

/// Note storage over SQLite via Relora.
#[derive(Debug, Clone)]
pub struct SqliteNoteRepository {
    db: Database,
}

impl SqliteNoteRepository {
    /// Opens (creating if needed) the SQLite database at
    /// `path`. Parent directories are created. The special
    /// path `:memory:` opens a private in-memory database,
    /// which is useful in tests and vanishes when the pool
    /// closes.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError`] when the directory cannot be
    /// created or the database cannot be opened.
    pub async fn connect(path: &str) -> Result<Self, AdapterError> {
        let db = if path == ":memory:" {
            Database::in_memory().await?
        } else {
            if let Some(parent) = Path::new(path)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent)?;
            }
            Database::connect_path(path, relora::sqlite::DatabaseOptions::default()).await?
        };
        Ok(Self { db })
    }

    /// Wraps an already-open Relora database handle.
    #[must_use]
    pub fn from_database(db: Database) -> Self {
        Self { db }
    }

    /// A migrator sharing this repository's connection pool,
    /// so the composition root opens the database exactly
    /// once.
    #[must_use]
    pub fn migrator(&self) -> SqliteMigrator {
        SqliteMigrator::from_database(self.db.clone())
    }
}

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl NoteRepository for SqliteNoteRepository {
    fn create_note<'a>(&'a self, input: NewNote) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            let record = NoteRecord::insert(&self.db, new_record(input))
                .await
                .map_err(|error| map_relora_error(error, "create_note"))?;
            record.into_domain()
        })
    }

    fn list_notes<'a>(&'a self) -> BoxFuture<'a, Result<Vec<Note>, RepositoryError>> {
        Box::pin(async move {
            // `fetch_stream` rather than `fetch_all`: the
            // stream is explicitly `Send`, which the
            // `BoxFuture` contract requires.
            let mut stream = NoteRecord::query()
                .order_by(NoteRecord::CREATED_AT.desc())
                .order_by(NoteRecord::ID.desc())
                .fetch_stream(&self.db)
                .map_err(|error| map_relora_error(error, "list_notes"))?;
            let mut notes = Vec::new();
            while let Some(record) = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await
            {
                let record = record.map_err(|error| map_relora_error(error, "list_notes"))?;
                notes.push(record.into_domain()?);
            }
            Ok(notes)
        })
    }

    fn get_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<Option<Note>, RepositoryError>> {
        Box::pin(async move {
            // Optional fetch: absence is `None`, never an
            // error, per the contract.
            let record = NoteRecord::find(&self.db, id.get())
                .await
                .map_err(|error| map_relora_error(error, "get_note"))?;
            record.map(NoteRecord::into_domain).transpose()
        })
    }

    fn update_note<'a>(
        &'a self,
        id: NoteId,
        input: NewNote,
    ) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            let record = NoteRecord::update(&self.db, id.get(), update_record(input))
                .await
                .map_err(|error| match map_relora_error(error, "update_note") {
                    // No version column: a conflict here means
                    // the row is gone, which the contract
                    // calls NotFound (must-exist write).
                    RepositoryError::Conflict { .. } => RepositoryError::NotFound,
                    other => other,
                })?;
            record.into_domain()
        })
    }

    fn delete_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<bool, RepositoryError>> {
        Box::pin(async move {
            match NoteRecord::delete_by_id(&self.db, id.get()).await {
                Ok(_) => Ok(true),
                Err(error) => match map_relora_error(error, "delete_note") {
                    // Deleting a missing note reports `false`,
                    // never an error, per the contract.
                    RepositoryError::Conflict { .. } | RepositoryError::NotFound => Ok(false),
                    other => Err(other),
                },
            }
        })
    }
}
