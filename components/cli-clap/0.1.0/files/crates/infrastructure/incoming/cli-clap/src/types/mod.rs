//! CLI boundary types, one per file: clap argument types,
//! the CLI error, and terminal output formatting.

mod cli;
mod cli_error;
mod note_output;

pub use cli::{Cli, Command, MigrateCommand, NotesCommand};
pub use cli_error::CliError;
pub(crate) use note_output::format_note;
