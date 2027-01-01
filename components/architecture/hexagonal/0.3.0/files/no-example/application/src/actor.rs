//! The explicit actor identity carried by every command.

/// Who is performing a command.
///
/// The template has no authentication system, so incoming adapters
/// currently pass [`Actor::anonymous`]. When a project adds auth
/// (see `docs/guides/authentication.md`), the adapter resolves the real
/// identity at its boundary and passes it here; use cases then
/// authorise against it without any signature change.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Actor(String);

impl Actor {
    /// The unauthenticated actor used until a project adds auth.
    #[must_use]
    pub fn anonymous() -> Self {
        Self("anonymous".to_owned())
    }

    /// Creates an actor from an identity string resolved by an
    /// incoming adapter (for example a user id from a session).
    #[must_use]
    pub fn new(identity: impl Into<String>) -> Self {
        Self(identity.into())
    }

    /// The identity string, for logging and authorisation checks.
    /// Never log anything more sensitive than this identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this is the anonymous actor.
    #[must_use]
    pub fn is_anonymous(&self) -> bool {
        self.0 == "anonymous"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anonymous_actor_is_recognisable() {
        let actor = Actor::anonymous();
        assert!(actor.is_anonymous());
        assert_eq!(actor.as_str(), "anonymous");
    }

    #[test]
    fn named_actor_keeps_identity() {
        let actor = Actor::new("user-42");
        assert!(!actor.is_anonymous());
        assert_eq!(actor.as_str(), "user-42");
    }
}
