//! Clap argument types. `--help` output is generated from
//! these doc comments.

use clap::{Parser, Subcommand};

/// Command-line interface for the application.
#[derive(Debug, Parser)]
#[command(version, about = "Operate the application from the command line")]
pub struct Cli {
    /// The subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Manage notes (example slice).
    Notes {
        /// The notes operation.
        #[command(subcommand)]
        command: NotesCommand,
    },
    /// Apply pending database migrations, or inspect them
    /// with `migrate status`. Migrations are explicit and
    /// forward-only; nothing migrates automatically on
    /// startup.
    Migrate {
        /// Optional migrate operation; omitted means "apply".
        #[command(subcommand)]
        command: Option<MigrateCommand>,
    },
    /// Insert sample notes for local development. Refuses to
    /// run in production and does nothing when notes already
    /// exist.
    Seed,
}

/// Notes operations.
#[derive(Debug, Subcommand)]
pub enum NotesCommand {
    /// List notes, newest first.
    List,
    /// Create a note.
    Create {
        /// Note title (1-200 characters after trimming).
        #[arg(long)]
        title: String,
        /// Note body (at most 10,000 characters).
        #[arg(long, default_value = "")]
        body: String,
    },
    /// Show one note by id.
    Get {
        /// Note id.
        id: i64,
    },
    /// Replace a note's title and body.
    Update {
        /// Note id.
        id: i64,
        /// New title (1-200 characters after trimming).
        #[arg(long)]
        title: String,
        /// New body (at most 10,000 characters).
        #[arg(long, default_value = "")]
        body: String,
    },
    /// Delete a note by id.
    Delete {
        /// Note id.
        id: i64,
    },
}

/// Migrate operations.
#[derive(Debug, Subcommand)]
pub enum MigrateCommand {
    /// Show applied and pending migrations without applying
    /// any.
    Status,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_notes_create() {
        let cli = Cli::try_parse_from(["cli", "notes", "create", "--title", "Hi"]).unwrap();
        match cli.command {
            Command::Notes {
                command: NotesCommand::Create { title, body },
            } => {
                assert_eq!(title, "Hi");
                assert_eq!(body, "");
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn parses_migrate_and_migrate_status() {
        let cli = Cli::try_parse_from(["cli", "migrate"]).unwrap();
        assert!(matches!(cli.command, Command::Migrate { command: None }));

        let cli = Cli::try_parse_from(["cli", "migrate", "status"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Migrate {
                command: Some(MigrateCommand::Status)
            }
        ));
    }

    #[test]
    fn parses_seed_and_notes_get() {
        assert!(matches!(
            Cli::try_parse_from(["cli", "seed"]).unwrap().command,
            Command::Seed
        ));
        let cli = Cli::try_parse_from(["cli", "notes", "get", "42"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Notes {
                command: NotesCommand::Get { id: 42 }
            }
        ));
    }
}
