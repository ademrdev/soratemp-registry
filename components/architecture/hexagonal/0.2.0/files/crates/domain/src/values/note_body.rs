//! The `NoteBody` value object.

use std::fmt;

use crate::errors::InvalidNote;

/// Maximum note body length, in characters.
const MAX_BODY_CHARS: usize = 10_000;

/// A note body: at most 10,000 characters, possibly empty.
///
/// Unlike the title, the body is stored verbatim; whitespace in
/// a body is content, not noise.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NoteBody(String);

impl NoteBody {
    /// Creates a body from raw text.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidNote::BodyTooLong`] when the body
    /// exceeds 10,000 characters.
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidNote> {
        let value = value.into();
        let actual = value.chars().count();
        if actual > MAX_BODY_CHARS {
            return Err(InvalidNote::BodyTooLong {
                max: MAX_BODY_CHARS,
                actual,
            });
        }
        Ok(Self(value))
    }

    /// The body text, verbatim.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the body, returning the owned text. For
    /// adapters that store it without cloning.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for NoteBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_may_be_empty_and_is_verbatim() {
        assert_eq!(NoteBody::new("").unwrap().as_str(), "");
        assert_eq!(NoteBody::new("  spaced  ").unwrap().as_str(), "  spaced  ");
    }

    #[test]
    fn body_length_boundary() {
        assert!(NoteBody::new("a".repeat(10_000)).is_ok());
        assert_eq!(
            NoteBody::new("a".repeat(10_001)),
            Err(InvalidNote::BodyTooLong {
                max: 10_000,
                actual: 10_001
            })
        );
    }
}
