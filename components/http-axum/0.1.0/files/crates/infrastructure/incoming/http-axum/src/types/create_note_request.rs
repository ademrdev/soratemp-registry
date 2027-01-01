//! The `CreateNoteRequest` wire shape.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Request body for creating a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateNoteRequest {
    /// Note title (1-200 characters after trimming).
    pub title: String,
    /// Note body (at most 10,000 characters; may be empty).
    pub body: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_request_round_trips() {
        let request = CreateNoteRequest {
            title: "T".to_owned(),
            body: "B".to_owned(),
        };
        let json = serde_json::to_string(&request).unwrap();
        let parsed: CreateNoteRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, request);
    }
}
