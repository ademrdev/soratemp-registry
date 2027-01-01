//! The `PublicConfigDto` wire shape.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::PublicConfig;

/// The allowlisted public configuration served by `GET /api/config`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PublicConfigDto {
    /// Public application name.
    pub app_name: String,
    /// Environment name, for example `development` or `production`.
    pub environment: String,
}

impl From<&PublicConfig> for PublicConfigDto {
    fn from(config: &PublicConfig) -> Self {
        Self {
            app_name: config.app_name.clone(),
            environment: config.environment.clone(),
        }
    }
}
