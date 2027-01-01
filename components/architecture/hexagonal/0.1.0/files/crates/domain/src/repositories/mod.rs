//! Repository contracts: driven ports that store and retrieve
//! domain objects, one repository per file, each with its
//! port-contract error in a sibling file beside the trait.
//!
//! Every method is atomic: one repository call is one
//! transaction in the adapter. A use case that must write
//! across repositories atomically needs a Unit of Work port;
//! see the project documentation for the sanctioned pattern
//! instead of inventing one per feature.

mod note_repository;
mod note_repository_error;

pub use note_repository::NoteRepository;
pub use note_repository_error::RepositoryError;
