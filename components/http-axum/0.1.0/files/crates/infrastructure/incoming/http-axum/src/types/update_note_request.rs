//! The `UpdateNoteRequest` wire shape.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Request body for replacing a note. Same shape as creation:
/// `PUT` replaces the whole note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateNoteRequest {
    /// New title (1-200 characters after trimming).
    pub title: String,
    /// New body (at most 10,000 characters; may be empty).
    pub body: String,
}
