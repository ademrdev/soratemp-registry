//! Value objects: validated, identity-less domain values, one
//! per file. Construction is the validation gate
//! (parse, don't validate): if a value exists, it is valid.

mod new_note;
mod note_body;
mod note_id;
mod note_title;

pub use new_note::NewNote;
pub use note_body::NoteBody;
pub use note_id::NoteId;
pub use note_title::NoteTitle;
