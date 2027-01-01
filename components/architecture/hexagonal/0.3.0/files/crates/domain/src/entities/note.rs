//! The example `Note` entity.

use crate::errors::InvalidNote;
use crate::events::NoteCreated;
use crate::values::{NoteBody, NoteId, NoteTitle};

/// A stored note, as the domain sees it.
///
/// Timestamps are Unix seconds (UTC). Adapters convert to and
/// from their storage representation (for example `TIMESTAMPTZ`)
/// and incoming adapters format them for display (for example
/// RFC 3339). Construct through [`Note::reconstitute`] when the
/// values come from storage, so the timestamp invariant is
/// checked at the boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The note identifier.
    pub id: NoteId,
    /// The note title.
    pub title: NoteTitle,
    /// The note body.
    pub body: NoteBody,
    /// Creation time, Unix seconds.
    pub created_at_unix: i64,
    /// Last update time, Unix seconds. Never before
    /// `created_at_unix` in a note built by
    /// [`Note::reconstitute`].
    pub updated_at_unix: i64,
}

impl Note {
    /// Rebuilds a note from stored parts, checking the one
    /// invariant the value objects cannot: a note cannot have
    /// been updated before it was created.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidNote::UpdatedBeforeCreated`] when
    /// `updated_at_unix` is earlier than `created_at_unix`.
    /// Adapters map that to
    /// [`RepositoryError::Corrupt`](crate::repositories::RepositoryError::Corrupt):
    /// stored data that cannot form a valid domain object.
    pub fn reconstitute(
        id: NoteId,
        title: NoteTitle,
        body: NoteBody,
        created_at_unix: i64,
        updated_at_unix: i64,
    ) -> Result<Self, InvalidNote> {
        if updated_at_unix < created_at_unix {
            return Err(InvalidNote::UpdatedBeforeCreated {
                created_at_unix,
                updated_at_unix,
            });
        }
        Ok(Self {
            id,
            title,
            body,
            created_at_unix,
            updated_at_unix,
        })
    }

    /// The domain event recording that this note was created.
    ///
    /// The create use case returns it in its result so a future
    /// publisher or audit log has a typed fact to consume,
    /// instead of re-deriving one from the stored note.
    #[must_use]
    pub fn created_event(&self) -> NoteCreated {
        NoteCreated {
            note_id: self.id,
            title: self.title.clone(),
            created_at_unix: self.created_at_unix,
        }
    }

    /// Whether the note has been edited since creation.
    #[must_use]
    pub const fn is_edited(&self) -> bool {
        self.updated_at_unix > self.created_at_unix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(created_at_unix: i64, updated_at_unix: i64) -> Result<Note, InvalidNote> {
        Note::reconstitute(
            NoteId::new(7).unwrap(),
            NoteTitle::new("Title").unwrap(),
            NoteBody::new("Body").unwrap(),
            created_at_unix,
            updated_at_unix,
        )
    }

    #[test]
    fn reconstitute_accepts_equal_and_later_update_times() {
        assert!(note(100, 100).is_ok());
        assert!(note(100, 200).unwrap().is_edited());
        assert!(!note(100, 100).unwrap().is_edited());
    }

    #[test]
    fn reconstitute_rejects_update_before_creation() {
        assert_eq!(
            note(200, 100),
            Err(InvalidNote::UpdatedBeforeCreated {
                created_at_unix: 200,
                updated_at_unix: 100,
            })
        );
    }

    #[test]
    fn created_event_carries_identity_title_and_time() {
        let event = note(100, 100).unwrap().created_event();
        assert_eq!(event.note_id.get(), 7);
        assert_eq!(event.title.as_str(), "Title");
        assert_eq!(event.created_at_unix, 100);
    }
}
