//! CLI incoming adapter, built on clap.
//!
//! # Purpose
//!
//! Exposes the same application core as the HTTP adapter
//! through a command-line interface, proving the core is
//! transport-independent. It also owns the operator commands
//! that must never happen implicitly: `migrate` (explicit
//! schema migrations), `migrate status`, and `seed`
//! (development-only sample data). Internals are grouped one
//! thing per file: `commands/` (one file per command, named
//! like the use case) and `types/` (clap argument types, the
//! CLI error, output formatting).
//!
//! [`parse_args`] parses process arguments (usage errors exit
//! 2 via clap, before any configuration or database work);
//! [`run`] returns the output text instead of printing, so
//! the binary owns stdout/stderr and exit codes, and tests
//! can assert on output without capturing streams. Exit-code
//! convention: 0 success, 1 runtime failure
//! ([`CliError::exit_code`]), 2 usage error or invalid
//! configuration (handled by clap / the binary).
//!
//! # Boundaries
//!
//! Depends on `application` and `domain` only — never on
//! `config` or an outgoing adapter. It reads no environment
//! and opens no database: the composition root wires the use
//! cases and migrator and decides whether seeding is allowed
//! in this environment. Bins contain no clap types.
//!
//! # Removal
//!
//! The `notes` subcommands are part of the removable example
//! slice. `migrate`/`seed` are template infrastructure; keep
//! them (repointed at your migrator) even after removing the
//! example.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod commands;
pub mod types;

use application::{Actor, MigrationRunner, NotesUseCases};
use clap::Parser as _;
use domain::NoteRepository;

pub use types::{Cli, CliError, Command, MigrateCommand, NotesCommand};

/// Parses the process command-line arguments. Usage errors
/// and `--help`/`--version` exit the process here (code 2
/// for usage errors), before the binary loads configuration
/// or opens a database.
#[must_use]
pub fn parse_args() -> Cli {
    Cli::parse()
}

/// Runs one parsed command and returns the text to print.
///
/// `allow_seed` is decided by the composition root from the
/// environment (false in production); this adapter never
/// reads the environment itself.
///
/// # Errors
///
/// Returns [`CliError`] for validation failures, missing
/// notes, storage failures, migration failures, and refused
/// seeding.
pub async fn run<R: NoteRepository>(
    cli: Cli,
    use_cases: &NotesUseCases<R>,
    migrations: &dyn MigrationRunner,
    allow_seed: bool,
) -> Result<String, CliError> {
    let actor = Actor::anonymous();
    match cli.command {
        Command::Notes { command } => match command {
            NotesCommand::List => commands::list_notes::run(use_cases, &actor).await,
            NotesCommand::Create { title, body } => {
                commands::create_note::run(use_cases, &actor, title, body).await
            }
            NotesCommand::Get { id } => commands::get_note::run(use_cases, &actor, id).await,
            NotesCommand::Update { id, title, body } => {
                commands::update_note::run(use_cases, &actor, id, title, body).await
            }
            NotesCommand::Delete { id } => commands::delete_note::run(use_cases, &actor, id).await,
        },
        Command::Migrate { command } => match command {
            None => commands::migrate::run(migrations).await,
            Some(MigrateCommand::Status) => commands::migrate_status::run(migrations).await,
        },
        Command::Seed => commands::seed::run(use_cases, &actor, allow_seed).await,
    }
}
