//! The `InvalidNote` invariant error.

use thiserror::Error;

/// A domain rule was violated while constructing a note value
/// object or reconstituting a note from stored parts.
///
/// Variants are deliberately field-shaped so incoming adapters
/// can map them to per-field validation errors without parsing
/// messages.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidNote {
    /// Note identifiers are positive; zero and negatives are
    /// invalid.
    #[error("note id must be positive, got {0}")]
    InvalidNoteId(i64),

    /// A note title was empty after trimming whitespace.
    #[error("note title must not be empty")]
    TitleEmpty,

    /// A note title exceeded the maximum length, in characters.
    #[error("note title must be at most {max} characters, got {actual}")]
    TitleTooLong {
        /// Maximum allowed length, in characters.
        max: usize,
        /// Actual length after trimming, in characters.
        actual: usize,
    },

    /// A note body exceeded the maximum length, in characters.
    #[error("note body must be at most {max} characters, got {actual}")]
    BodyTooLong {
        /// Maximum allowed length, in characters.
        max: usize,
        /// Actual length, in characters.
        actual: usize,
    },

    /// A stored note was updated before it was created, which
    /// no sequence of domain operations can produce.
    #[error("note updated_at ({updated_at_unix}) is before created_at ({created_at_unix})")]
    UpdatedBeforeCreated {
        /// Creation time, Unix seconds.
        created_at_unix: i64,
        /// Last update time, Unix seconds.
        updated_at_unix: i64,
    },
}
