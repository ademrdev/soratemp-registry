//! Operational ports: the documented exception to "ports
//! live in domain".
//!
//! Business repositories and ports live in the domain crate.
//! Migration and readiness are infrastructure concerns, not
//! business capabilities, so their traits live here in the
//! application crate, implemented by the outgoing database
//! adapters. Each trait has its port-contract error in a
//! sibling file, methods are plain functions returning
//! [`domain::BoxFuture`], and no driver type crosses the port.

mod migration_error;
mod migration_report;
mod migration_runner;
mod migration_status;
mod readiness_check;
mod readiness_error;

pub use migration_error::MigrationError;
pub use migration_report::MigrationReport;
pub use migration_runner::MigrationRunner;
pub use migration_status::MigrationStatus;
pub use readiness_check::ReadinessCheck;
pub use readiness_error::ReadinessError;
