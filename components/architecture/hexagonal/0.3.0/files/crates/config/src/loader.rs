//! The hand-rolled environment loader.
//!
//! No config files, no merging layers: deployment targets
//! inject environment variables natively, and a small explicit
//! loader is easier to audit than a framework. Every variable
//! is validated and every problem collected before returning.
//!
//! Database backends insert one match arm each at the anchor in
//! [`parse_database`], plus their tests at the anchor in the
//! test module.

use std::collections::HashMap;
use std::net::SocketAddr;

use crate::{AppConfig, ConfigError, DatabaseConfig, PublicConfig};

/// Loads a local `.env` file into the process environment, if
/// one exists. Local-development convenience only; a missing
/// file is normal in production and is ignored.
pub fn load_dotenv() {
    // dotenvy reports an error for a missing file; that is the
    // expected production case, not a failure.
    let _ = dotenvy::dotenv();
}

/// Accepted `APP_LOG_LEVEL` values (tracing level names).
const LOG_LEVELS: [&str; 6] = ["trace", "debug", "info", "warn", "error", "off"];

impl AppConfig {
    /// Loads configuration from the process environment.
    ///
    /// Call [`load_dotenv`] first in local development.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] listing every invalid or missing
    /// variable at once.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_map(&std::env::vars().collect())
    }

    /// Loads configuration from an explicit map. This is the
    /// testable core of [`AppConfig::from_env`]: tests construct
    /// maps directly instead of mutating process environment.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] listing every invalid or missing
    /// variable at once.
    pub fn from_map(vars: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let mut problems: Vec<String> = Vec::new();

        let bind_addr = parse_bind_addr(vars, &mut problems);
        let database = parse_database(vars, &mut problems);
        let log_level = parse_log_level(vars, &mut problems);
        let public = parse_public(vars);

        if problems.is_empty() {
            // Each parser only returns `None` after recording a
            // problem, so reaching here means all values exist.
            // The fallbacks keep this panic-free regardless.
            Ok(Self {
                bind_addr: bind_addr.unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 3000))),
                database: database.unwrap_or(DatabaseConfig::Unconfigured),
                log_level: log_level.unwrap_or_else(|| "info".to_owned()),
                public,
            })
        } else {
            Err(ConfigError { problems })
        }
    }
}

/// Returns a variable's trimmed value, treating empty as unset.
fn get<'a>(vars: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    vars.get(name)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
}

/// Parses `APP_BIND_ADDR` (default `127.0.0.1:3000`), with
/// `PORT` overriding the port part when set.
fn parse_bind_addr(
    vars: &HashMap<String, String>,
    problems: &mut Vec<String>,
) -> Option<SocketAddr> {
    let raw = get(vars, "APP_BIND_ADDR").unwrap_or("127.0.0.1:3000");
    let mut addr = raw.parse::<SocketAddr>().ok();
    if addr.is_none() {
        problems.push(format!(
            "APP_BIND_ADDR must be a socket address like 127.0.0.1:3000, got {raw:?}"
        ));
    }

    if let Some(port_raw) = get(vars, "PORT") {
        match port_raw.parse::<u16>() {
            Ok(port) => {
                if let Some(addr) = addr.as_mut() {
                    addr.set_port(port);
                }
            }
            Err(_) => problems.push(format!(
                "PORT must be a port number between 0 and 65535, got {port_raw:?}"
            )),
        }
    }
    addr
}

/// Parses `APP_DATABASE_KIND` and the selected backend's
/// settings. Database components insert their arms at the
/// anchor; with none installed every value is an error.
// Until a database component inserts its arm at the anchor,
// the match has only the fallback binding arm.
#[allow(clippy::match_single_binding)]
fn parse_database(
    vars: &HashMap<String, String>,
    problems: &mut Vec<String>,
) -> Option<DatabaseConfig> {
    match get(vars, "APP_DATABASE_KIND")
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        // soratemp:anchor hexagonal:database-loader-arms
        other => {
            problems.push(format!(
                "APP_DATABASE_KIND must name an installed database backend, got {other:?}; \
                 add one with `soratemp add sqlite-relora` or `soratemp add postgres-relora`"
            ));
            None
        }
    }
}

/// Parses `APP_LOG_LEVEL` (default `info`).
fn parse_log_level(vars: &HashMap<String, String>, problems: &mut Vec<String>) -> Option<String> {
    let raw = get(vars, "APP_LOG_LEVEL")
        .unwrap_or("info")
        .to_ascii_lowercase();
    if LOG_LEVELS.contains(&raw.as_str()) {
        Some(raw)
    } else {
        problems.push(format!(
            "APP_LOG_LEVEL must be one of {}, got {raw:?}",
            LOG_LEVELS.join(", ")
        ));
        None
    }
}

/// Parses the public, allowlisted subset (`APP_NAME`,
/// `APP_ENV`). Both have safe defaults and `get` treats empty
/// as unset, so this cannot fail.
fn parse_public(vars: &HashMap<String, String>) -> PublicConfig {
    PublicConfig {
        app_name: get(vars, "APP_NAME").unwrap_or("{{project_name}}").to_owned(),
        environment: get(vars, "APP_ENV").unwrap_or("development").to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    // soratemp:anchor hexagonal:database-loader-tests

    #[test]
    fn unknown_database_kind_is_a_problem() {
        let err = AppConfig::from_map(&vars(&[("APP_DATABASE_KIND", "mysql")])).unwrap_err();
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("APP_DATABASE_KIND"));
    }

    #[test]
    fn all_problems_are_collected_at_once() {
        let err = AppConfig::from_map(&vars(&[
            ("APP_BIND_ADDR", "not-an-address"),
            ("PORT", "banana"),
            ("APP_DATABASE_KIND", "mysql"),
            ("APP_LOG_LEVEL", "shouty"),
        ]))
        .unwrap_err();
        assert_eq!(err.problems.len(), 4, "{err}");
        let rendered = err.to_string();
        for name in [
            "APP_BIND_ADDR",
            "PORT",
            "APP_DATABASE_KIND",
            "APP_LOG_LEVEL",
        ] {
            assert!(rendered.contains(name), "{rendered}");
        }
    }

    #[test]
    fn port_overrides_bind_addr_port() {
        let config = AppConfig::from_map(&vars(&[
            ("APP_DATABASE_KIND", "mysql"),
            ("APP_BIND_ADDR", "0.0.0.0:3000"),
            ("PORT", "8080"),
        ]))
        .unwrap_err();
        // Only the database problem remains: bind/port parsed.
        assert_eq!(config.problems.len(), 1);
        assert!(config.problems[0].contains("APP_DATABASE_KIND"));
    }

    #[test]
    fn public_defaults_and_empty_values() {
        let public = parse_public(&vars(&[("APP_NAME", "  "), ("APP_ENV", "")]));
        assert_eq!(public.app_name, "{{project_name}}");
        assert_eq!(public.environment, "development");
    }
}
