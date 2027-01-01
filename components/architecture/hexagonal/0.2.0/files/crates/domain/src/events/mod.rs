//! Domain events: facts that happened, in domain terms, one
//! per file. Events are returned by use cases (or produced by
//! entities) for a future publisher or audit log to consume;
//! they are not log lines and carry no transport shape.

mod note_created;

pub use note_created::NoteCreated;
