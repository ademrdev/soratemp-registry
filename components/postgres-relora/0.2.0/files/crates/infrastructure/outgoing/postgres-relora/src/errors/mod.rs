//! Adapter errors: the startup error type and the mapping
//! from Relora errors into port-contract errors.

mod adapter_error;
mod map_relora_error;

pub use adapter_error::AdapterError;
pub(crate) use map_relora_error::{map_migration_error, map_relora_error};
