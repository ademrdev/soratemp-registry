//! The `NoteTitle` value object.

use std::fmt;

use crate::errors::InvalidNote;

/// Maximum note title length, in characters (after trimming).
const MAX_TITLE_CHARS: usize = 200;

/// A note title: trimmed, between 1 and 200 characters.
///
/// The stored value is the trimmed one, so titles never carry
/// leading or trailing whitespace into storage or display.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NoteTitle(String);

impl NoteTitle {
    /// Creates a title, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidNote::TitleEmpty`] when nothing remains
    /// after trimming, or [`InvalidNote::TitleTooLong`] when
    /// the trimmed title exceeds 200 characters.
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidNote> {
        let trimmed = value.into().trim().to_owned();
        let actual = trimmed.chars().count();
        if actual == 0 {
            return Err(InvalidNote::TitleEmpty);
        }
        if actual > MAX_TITLE_CHARS {
            return Err(InvalidNote::TitleTooLong {
                max: MAX_TITLE_CHARS,
                actual,
            });
        }
        Ok(Self(trimmed))
    }

    /// The trimmed title text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the title, returning the owned text. For
    /// adapters that store it without cloning.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for NoteTitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_trimmed() {
        assert_eq!(NoteTitle::new("  hello \n").unwrap().as_str(), "hello");
    }

    #[test]
    fn title_rejects_empty_and_whitespace_only() {
        assert_eq!(NoteTitle::new(""), Err(InvalidNote::TitleEmpty));
        assert_eq!(NoteTitle::new("   \t\n"), Err(InvalidNote::TitleEmpty));
    }

    #[test]
    fn title_length_boundaries_are_in_characters() {
        assert!(NoteTitle::new("a".repeat(200)).is_ok());
        assert_eq!(
            NoteTitle::new("a".repeat(201)),
            Err(InvalidNote::TitleTooLong {
                max: 200,
                actual: 201
            })
        );
        // Multi-byte characters count once, not per byte.
        assert!(NoteTitle::new("é".repeat(200)).is_ok());
    }
}
