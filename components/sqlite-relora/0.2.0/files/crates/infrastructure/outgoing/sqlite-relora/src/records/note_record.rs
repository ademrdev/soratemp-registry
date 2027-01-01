//! The Relora model for the `notes` table and its conversion
//! to and from domain types.

use domain::{NewNote, Note, NoteBody, NoteId, NoteTitle, RepositoryError};
use jiff::Timestamp;
use relora::Model;

/// One row of the `notes` table.
///
/// `created_at`/`updated_at` are managed columns: excluded
/// from the generated `NewNoteRecord`/`UpdateNoteRecord`,
/// stamped by Relora (client-side on SQLite) and bumped on
/// every update.
#[derive(Debug, Clone, PartialEq, Eq, Model)]
#[relora(table = "notes")]
pub struct NoteRecord {
    /// Generated primary key.
    #[relora(primary_key, generated)]
    pub id: i64,
    /// Note title text (domain-validated before it reaches
    /// here).
    pub title: String,
    /// Note body text (domain-validated before it reaches
    /// here).
    pub body: String,
    /// Creation timestamp, stored as RFC 3339 UTC text.
    #[relora(created_at)]
    pub created_at: Timestamp,
    /// Last-update timestamp, stored as RFC 3339 UTC text.
    #[relora(updated_at)]
    pub updated_at: Timestamp,
}

impl NoteRecord {
    /// Converts a stored row into a domain [`Note`].
    ///
    /// Stored values were domain-validated on the way in, so a
    /// conversion failure means the database was written
    /// outside the application; that is reported as
    /// [`RepositoryError::Corrupt`] rather than leaking an
    /// invalid domain value.
    pub fn into_domain(self) -> Result<Note, RepositoryError> {
        let id = NoteId::new(self.id).map_err(RepositoryError::corrupt)?;
        let title = NoteTitle::new(self.title).map_err(RepositoryError::corrupt)?;
        let body = NoteBody::new(self.body).map_err(RepositoryError::corrupt)?;
        Note::reconstitute(
            id,
            title,
            body,
            self.created_at.as_second(),
            self.updated_at.as_second(),
        )
        .map_err(RepositoryError::corrupt)
    }
}

/// Builds the insert shape from validated domain input.
pub fn new_record(input: NewNote) -> NewNoteRecord {
    NewNoteRecord {
        title: input.title.into_string(),
        body: input.body.into_string(),
    }
}

/// Builds the partial-update shape from validated domain
/// input. Both fields are always set: the contract replaces
/// the whole note.
pub fn update_record(input: NewNote) -> UpdateNoteRecord {
    UpdateNoteRecord {
        title: Some(input.title.into_string()),
        body: Some(input.body.into_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> NoteRecord {
        NoteRecord {
            id: 7,
            title: "Title".to_owned(),
            body: "Body".to_owned(),
            created_at: Timestamp::from_second(1_700_000_000).unwrap(),
            updated_at: Timestamp::from_second(1_700_000_100).unwrap(),
        }
    }

    #[test]
    fn record_converts_to_domain_with_unix_timestamps() {
        let note = record().into_domain().unwrap();
        assert_eq!(note.id.get(), 7);
        assert_eq!(note.title.as_str(), "Title");
        assert_eq!(note.created_at_unix, 1_700_000_000);
        assert_eq!(note.updated_at_unix, 1_700_000_100);
    }

    #[test]
    fn invalid_stored_values_are_corrupt_not_invalid_domain() {
        let mut bad = record();
        bad.title = "   ".to_owned();
        assert!(matches!(
            bad.into_domain(),
            Err(RepositoryError::Corrupt { .. })
        ));
    }

    #[test]
    fn stored_update_before_creation_is_corrupt() {
        let mut bad = record();
        bad.updated_at = Timestamp::from_second(1_600_000_000).unwrap();
        assert!(matches!(
            bad.into_domain(),
            Err(RepositoryError::Corrupt { .. })
        ));
    }
}
