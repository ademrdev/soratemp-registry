//! The `FieldErrorDto` wire shape.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One field-level validation failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldErrorDto {
    /// The request field that failed validation.
    pub field: String,
    /// Human-readable explanation, safe to show to the user.
    pub message: String,
}
