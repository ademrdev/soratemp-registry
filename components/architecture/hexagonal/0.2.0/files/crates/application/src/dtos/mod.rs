//! Commands, queries and results in application terms, one
//! operation per file.
//!
//! These are distinct from wire DTOs in driving adapters: an
//! adapter maps its wire shape to a command/query and a result
//! back to its wire shape, while use cases map commands to
//! domain values and domain objects to results. Commands carry
//! raw input; domain validation happens in the use case, so no
//! transport can bypass it. (An adapter that must report every
//! field error at once may pre-validate for presentation, as
//! the HTTP adapter does, without weakening the gate.)

mod create_note;
mod delete_note;
mod get_note;
mod list_notes;
mod note_result;
mod update_note;

pub use create_note::{CreateNoteCommand, CreateNoteResult};
pub use delete_note::{DeleteNoteCommand, DeleteNoteResult};
pub use get_note::GetNoteQuery;
pub use list_notes::{ListNotesQuery, ListNotesResult};
pub use note_result::NoteResult;
pub use update_note::UpdateNoteCommand;
