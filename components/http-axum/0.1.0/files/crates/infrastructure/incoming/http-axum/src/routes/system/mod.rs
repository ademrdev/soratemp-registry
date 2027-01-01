//! System routes: health, readiness, public config and the
//! not-found/static fallbacks, one per file.

mod api_not_found;
mod config;
mod health;
mod ready;
mod static_fallback;

pub use api_not_found::api_not_found;
pub use config::config;
pub use health::health;
pub use ready::ready;
pub use static_fallback::static_fallback;
