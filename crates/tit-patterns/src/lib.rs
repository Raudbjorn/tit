//! TIT Patterns - Secret detection and redaction.
//!
//! Provides pattern matching for detecting and redacting secrets,
//! API keys, tokens, and other sensitive data before sending to AI agents.

#![warn(missing_docs)]

use regex::Regex;
use std::borrow::Cow;

/// A secret pattern definition.
#[derive(Debug, Clone)]
pub struct SecretPattern {
    /// Pattern name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Regex pattern.
    pub pattern: Regex,
    /// Severity level.
    pub severity: Severity,
}

/// Secret severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Low severity (may be false positive).
    Low,
    /// Medium severity.
    Medium,
    /// High severity (likely a real secret).
    High,
    /// Critical (definitely a secret).
    Critical,
}

/// A detected secret.
#[derive(Debug, Clone)]
pub struct DetectedSecret {
    /// Pattern that matched.
    pub pattern_name: String,
    /// Byte offset in content.
    pub offset: usize,
    /// Length of match.
    pub length: usize,
    /// Severity.
    pub severity: Severity,
    /// Redacted preview.
    pub redacted_preview: String,
}

/// Secret scanner.
#[derive(Debug)]
pub struct SecretScanner {
    patterns: Vec<SecretPattern>,
}

impl Default for SecretScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretScanner {
    /// Create a new scanner with default patterns.
    #[must_use]
    pub fn new() -> Self {
        Self {
            patterns: Self::default_patterns(),
        }
    }

    /// Add a custom pattern.
    pub fn add_pattern(&mut self, pattern: SecretPattern) {
        self.patterns.push(pattern);
    }

    /// Scan content for secrets.
    #[must_use]
    pub fn scan(&self, content: &str) -> Vec<DetectedSecret> {
        let mut secrets = Vec::new();

        for pattern in &self.patterns {
            for mat in pattern.pattern.find_iter(content) {
                let matched = mat.as_str();
                let redacted = Self::redact_value(matched);

                secrets.push(DetectedSecret {
                    pattern_name: pattern.name.clone(),
                    offset: mat.start(),
                    length: mat.len(),
                    severity: pattern.severity,
                    redacted_preview: redacted,
                });
            }
        }

        secrets
    }

    /// Redact all secrets in content.
    #[must_use]
    pub fn redact<'a>(&self, content: &'a str) -> Cow<'a, str> {
        let mut result = content.to_string();
        let mut offset_adjustment: i64 = 0;

        let mut secrets = self.scan(content);
        secrets.sort_by_key(|s| s.offset);

        for secret in secrets {
            let start = (secret.offset as i64 + offset_adjustment) as usize;
            let end = start + secret.length;
            let replacement = format!("[REDACTED:{}]", secret.pattern_name);
            let len_diff = replacement.len() as i64 - secret.length as i64;

            result.replace_range(start..end, &replacement);
            offset_adjustment += len_diff;
        }

        if result == content {
            Cow::Borrowed(content)
        } else {
            Cow::Owned(result)
        }
    }

    fn redact_value(value: &str) -> String {
        if value.len() <= 8 {
            "*".repeat(value.len())
        } else {
            format!(
                "{}...{}",
                &value[..4],
                "*".repeat(value.len().saturating_sub(8))
            )
        }
    }

    fn default_patterns() -> Vec<SecretPattern> {
        vec![
            SecretPattern {
                name: "aws_access_key".to_string(),
                description: "AWS Access Key ID".to_string(),
                pattern: Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "aws_secret_key".to_string(),
                description: "AWS Secret Access Key".to_string(),
                pattern: Regex::new(r#"(?i)aws_secret_access_key\s*[=:]\s*['"]?([A-Za-z0-9/+=]{40})['"]?"#).unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "github_token".to_string(),
                description: "GitHub Personal Access Token".to_string(),
                pattern: Regex::new(r"gh[pousr]_[A-Za-z0-9_]{36,}").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "generic_api_key".to_string(),
                description: "Generic API Key".to_string(),
                pattern: Regex::new(r#"(?i)(api[_-]?key|apikey)\s*[=:]\s*['"]?([A-Za-z0-9_\-]{20,})['"]?"#).unwrap(),
                severity: Severity::High,
            },
            SecretPattern {
                name: "private_key".to_string(),
                description: "Private Key".to_string(),
                pattern: Regex::new(r"-----BEGIN (RSA |EC |DSA |OPENSSH )?PRIVATE KEY-----").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "jwt_token".to_string(),
                description: "JWT Token".to_string(),
                pattern: Regex::new(r"eyJ[A-Za-z0-9_-]*\.eyJ[A-Za-z0-9_-]*\.[A-Za-z0-9_-]*").unwrap(),
                severity: Severity::High,
            },
        ]
    }
}

/// Pattern errors.
#[derive(Debug, thiserror::Error)]
pub enum PatternError {
    /// Invalid regex pattern.
    #[error("Invalid regex pattern: {0}")]
    InvalidPattern(#[from] regex::Error),

    /// Pattern not found.
    #[error("Pattern not found: {0}")]
    NotFound(String),
}

/// Result type for pattern operations.
pub type Result<T> = std::result::Result<T, PatternError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_aws_key() {
        let scanner = SecretScanner::new();
        let content = "my_key = AKIAIOSFODNN7EXAMPLE";
        let secrets = scanner.scan(content);
        assert_eq!(secrets.len(), 1);
        assert_eq!(secrets[0].pattern_name, "aws_access_key");
    }

    #[test]
    fn test_redact_content() {
        let scanner = SecretScanner::new();
        let content = "token: ghp_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        let redacted = scanner.redact(content);
        assert!(redacted.contains("[REDACTED:github_token]"));
    }
}
