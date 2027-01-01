//! The `NoteId` value object.

use std::fmt;

use crate::errors::InvalidNote;

/// A note identifier. Always positive: the database generates
/// ids starting from 1, so zero or negative values can only be
/// caller mistakes and are rejected at construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NoteId(i64);

impl NoteId {
    /// Creates a note id from a raw value.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidNote::InvalidNoteId`] when `value` is
    /// not positive.
    pub fn new(value: i64) -> Result<Self, InvalidNote> {
        if value > 0 {
            Ok(Self(value))
        } else {
            Err(InvalidNote::InvalidNoteId(value))
        }
    }

    /// The raw identifier value, for adapters that must store
    /// or serialise it.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl fmt::Display for NoteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_id_accepts_positive_values() {
        assert_eq!(NoteId::new(1).unwrap().get(), 1);
        assert_eq!(NoteId::new(i64::MAX).unwrap().get(), i64::MAX);
    }

    #[test]
    fn note_id_rejects_zero_and_negatives() {
        assert_eq!(NoteId::new(0), Err(InvalidNote::InvalidNoteId(0)));
        assert_eq!(NoteId::new(-7), Err(InvalidNote::InvalidNoteId(-7)));
    }
}
