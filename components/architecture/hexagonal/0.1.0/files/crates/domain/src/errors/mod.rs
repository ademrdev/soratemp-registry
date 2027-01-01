//! Business-invariant errors, one per entity. These are
//! returned by entities and value objects only — never by
//! repositories, whose failure vocabulary is the port-contract
//! error beside the trait in [`crate::repositories`].

mod invalid_note;

pub use invalid_note::InvalidNote;
