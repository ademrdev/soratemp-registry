//! Use cases, one per file. Each use-case struct is a driving
//! port: generic over the repository it needs, called by
//! driving adapters, with no trait per use case.
//!
//! Every `execute` takes the [`Actor`](crate::Actor)
//! explicitly: the template authorises nothing yet, but the
//! identity is present at exactly the point future
//! authorisation checks belong. Each repository call is
//! atomic (one call, one transaction in the adapter).

mod create_note;
mod delete_note;
mod get_note;
mod list_notes;
mod update_note;

use std::sync::Arc;

use domain::NoteRepository;

pub use create_note::CreateNote;
pub use delete_note::DeleteNote;
pub use get_note::GetNote;
pub use list_notes::ListNotes;
pub use update_note::UpdateNote;

/// All notes use cases over one shared repository, for
/// composition roots and driving adapters that need the whole
/// slice. This is wiring convenience only — each use case
/// remains independently constructible and testable, and no
/// behaviour lives here.
#[derive(Debug)]
pub struct NotesUseCases<R> {
    /// Create-note use case.
    pub create_note: CreateNote<R>,
    /// List-notes use case.
    pub list_notes: ListNotes<R>,
    /// Get-note use case.
    pub get_note: GetNote<R>,
    /// Update-note use case.
    pub update_note: UpdateNote<R>,
    /// Delete-note use case.
    pub delete_note: DeleteNote<R>,
}

impl<R: NoteRepository> NotesUseCases<R> {
    /// Builds every use case over one repository instance.
    pub fn new(repository: R) -> Self {
        let repository = Arc::new(repository);
        Self {
            create_note: CreateNote::new(Arc::clone(&repository)),
            list_notes: ListNotes::new(Arc::clone(&repository)),
            get_note: GetNote::new(Arc::clone(&repository)),
            update_note: UpdateNote::new(Arc::clone(&repository)),
            delete_note: DeleteNote::new(repository),
        }
    }
}
