//! Relora models (stored shapes), one per table. ORM types
//! live here and only here: nothing Relora-shaped crosses
//! into `domain` or `application`.

mod note_record;

pub(crate) use note_record::{NoteRecord, new_record, update_record};
