//! One file per command, named like the use case or
//! operation it drives. Commands only translate: arguments
//! -> application command/query -> use case -> output text.

pub mod create_note;
pub mod delete_note;
pub mod get_note;
pub mod list_notes;
pub mod migrate;
pub mod migrate_status;
pub mod seed;
pub mod update_note;
