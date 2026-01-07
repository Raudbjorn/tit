//! Strongly-typed identifiers for all TIT entities.

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! define_id {
    ($name:ident, $prefix:expr) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            /// Create a new unique identifier.
            #[must_use]
            pub fn new() -> Self {
                Self(format!("{}_{}", $prefix, ulid::Ulid::new()))
            }

            /// Create from an existing string.
            #[must_use]
            pub fn from_string(s: impl Into<String>) -> Self {
                Self(s.into())
            }

            /// Get the inner string reference.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }

        impl From<&str> for $name {
            fn from(s: &str) -> Self {
                Self(s.to_string())
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    };
}

define_id!(FeatureId, "feat");
define_id!(IssueId, "iss");
define_id!(TaskId, "tsk");
define_id!(ExecutionId, "exec");
define_id!(PlanId, "plan");
define_id!(ConflictId, "conf");
define_id!(CheckpointId, "chkp");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id_creation() {
        let id = FeatureId::new();
        assert!(id.as_str().starts_with("feat_"));
    }

    #[test]
    fn test_id_equality() {
        let id1 = FeatureId::from_string("feat_123");
        let id2 = FeatureId::from_string("feat_123");
        assert_eq!(id1, id2);
    }

    #[test]
    fn test_id_serialization() {
        let id = FeatureId::from_string("feat_test");
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"feat_test\"");

        let parsed: FeatureId = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, id);
    }
}
