//! The `NoteDto` wire shape.

use application::dtos::NoteResult;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A note as returned by the API.
///
/// `id` is a string because JSON numbers cannot safely represent
/// all `i64` values in JavaScript. Timestamps are RFC 3339 UTC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NoteDto {
    /// Note identifier, as a decimal string.
    pub id: String,
    /// Note title.
    pub title: String,
    /// Note body.
    pub body: String,
    /// Creation time, RFC 3339 UTC.
    pub created_at: String,
    /// Last update time, RFC 3339 UTC.
    pub updated_at: String,
}

impl From<&NoteResult> for NoteDto {
    fn from(note: &NoteResult) -> Self {
        Self {
            id: note.id.to_string(),
            title: note.title.clone(),
            body: note.body.clone(),
            created_at: rfc3339(note.created_at_unix),
            updated_at: rfc3339(note.updated_at_unix),
        }
    }
}

/// Formats Unix seconds as RFC 3339 UTC.
///
/// Stored timestamps always come from the database clock and
/// are in range; the epoch fallback keeps this panic-free
/// regardless.
fn rfc3339(unix_seconds: i64) -> String {
    jiff::Timestamp::from_second(unix_seconds)
        .map_or_else(|_| "1970-01-01T00:00:00Z".to_owned(), |ts| ts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_dto_serialises_to_the_wire_shape() {
        let note = NoteResult {
            id: 42,
            title: "Hello".to_owned(),
            body: "World".to_owned(),
            created_at_unix: 1_700_000_000,
            updated_at_unix: 1_700_000_060,
        };
        let json = serde_json::to_value(NoteDto::from(&note)).unwrap();
        assert_eq!(json["id"], "42");
        assert_eq!(json["title"], "Hello");
        assert_eq!(json["created_at"], "2023-11-14T22:13:20Z");
        assert_eq!(json["updated_at"], "2023-11-14T22:14:20Z");
        // Round-trip: the shape clients parse is the shape we
        // emit.
        let parsed: NoteDto = serde_json::from_value(json).unwrap();
        assert_eq!(parsed, NoteDto::from(&note));
    }
}
