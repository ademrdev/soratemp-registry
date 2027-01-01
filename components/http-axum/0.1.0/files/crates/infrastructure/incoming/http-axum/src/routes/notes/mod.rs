//! Notes routes (example slice), one file per operation,
//! named like the use case and repository method. Handlers
//! only translate: wire DTO -> application command/query ->
//! use case -> wire DTO, and `AppError` -> problem response.
//! No business logic lives here.

mod create_note;
mod delete_note;
mod get_note;
mod list_notes;
mod update_note;

pub use create_note::create_note;
pub use delete_note::delete_note;
pub use get_note::get_note;
pub use list_notes::list_notes;
pub use update_note::update_note;

use domain::{NoteBody, NoteId, NoteTitle};

use crate::types::{ProblemResponse, field_error};

/// Pre-validates raw title/body, collecting every field
/// error at once so a form can highlight all problems in one
/// round trip. This is presentation only: the use case
/// validates again into domain values, so no transport can
/// bypass the domain gate.
pub(super) fn validate_input(
    title: &str,
    body: &str,
    correlation_id: String,
) -> Result<(), ProblemResponse> {
    let title = NoteTitle::new(title.to_owned());
    let body = NoteBody::new(body.to_owned());
    match (title, body) {
        (Ok(_), Ok(_)) => Ok(()),
        (title, body) => {
            let mut errors = Vec::new();
            if let Err(error) = title {
                errors.push(field_error(&error));
            }
            if let Err(error) = body {
                errors.push(field_error(&error));
            }
            Err(ProblemResponse::validation(errors, correlation_id))
        }
    }
}

/// Parses a path id. An unparsable or non-positive id names
/// no note, so it is a 404 rather than a validation error.
pub(super) fn parse_id(raw: &str, correlation_id: String) -> Result<NoteId, ProblemResponse> {
    raw.parse::<i64>()
        .ok()
        .and_then(|value| NoteId::new(value).ok())
        .ok_or_else(|| ProblemResponse::not_found(correlation_id))
}
