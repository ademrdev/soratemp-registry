//! A string wrapper that cannot leak through `Debug` or logs.

use std::fmt;

/// A secret string (connection string, token, password).
///
/// `Debug` is redacted and there is deliberately no `Display`, so
/// the value cannot end up in logs or error messages by accident
/// (rule 6). The only way out is the explicit [`SecretString::expose`]
/// call at the point of use, which is easy to grep for in review.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(String);

impl SecretString {
    /// Wraps a secret value.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Exposes the secret for its intended use (for example
    /// connecting to a database). Never log the returned value.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_is_redacted() {
        let secret = SecretString::new("postgres://user:hunter2@localhost/db");
        let rendered = format!("{secret:?}");
        assert_eq!(rendered, "SecretString(***)");
        assert!(!rendered.contains("hunter2"));
    }

    #[test]
    fn expose_returns_the_value() {
        assert_eq!(SecretString::new("s3cret").expose(), "s3cret");
    }
}
