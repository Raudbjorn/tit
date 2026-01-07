//! TIT Context - Context management and token budgeting.
//!
//! Handles assembly of context windows for AI agents, including:
//! - Token estimation and budgeting
//! - File content gathering
//! - Secret scanning and redaction
//! - Semantic code analysis (with tree-sitter)

#![warn(missing_docs)]

use std::path::PathBuf;

/// Token budget configuration.
#[derive(Debug, Clone)]
pub struct TokenBudget {
    /// Total token budget.
    pub total: usize,
    /// Budget for instructions.
    pub instruction: usize,
    /// Budget for primary file.
    pub primary_file: usize,
    /// Budget for related files.
    pub related_files: usize,
    /// Budget for documentation.
    pub documentation: usize,
    /// Budget for history.
    pub history: usize,
    /// Reserved buffer.
    pub reserved: usize,
}

impl Default for TokenBudget {
    fn default() -> Self {
        Self {
            total: 128_000,
            instruction: 2_000,
            primary_file: 16_000,
            related_files: 32_000,
            documentation: 8_000,
            history: 4_000,
            reserved: 8_000,
        }
    }
}

/// Context section priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContextPriority {
    /// Must include (instructions, primary file).
    Critical,
    /// Should include (related files, recent changes).
    High,
    /// Include if space (documentation, examples).
    Medium,
    /// Defer (historical context).
    Low,
}

/// A section of context.
#[derive(Debug, Clone)]
pub struct ContextSection {
    /// Section name.
    pub name: String,
    /// Section priority.
    pub priority: ContextPriority,
    /// Content.
    pub content: String,
    /// Estimated token count.
    pub token_count: usize,
    /// Source of this section.
    pub source: ContextSource,
}

/// Source of context content.
#[derive(Debug, Clone)]
pub enum ContextSource {
    /// Content from a file.
    File {
        /// File path.
        path: PathBuf,
        /// Optional line range.
        line_range: Option<(usize, usize)>,
    },
    /// Generated content.
    Generated {
        /// Generator name.
        generator: String,
    },
    /// Snippet with description.
    Snippet {
        /// Description.
        description: String,
    },
}

/// Estimate token count for a string.
///
/// Uses a simple character-based estimation (4 chars per token on average).
#[must_use]
pub fn estimate_tokens(content: &str) -> usize {
    // Simple estimation: ~4 characters per token on average for code
    content.len() / 4
}

/// Context errors.
#[derive(Debug, thiserror::Error)]
pub enum ContextError {
    /// Token budget exceeded.
    #[error("Token budget exceeded: requested {requested}, available {available}")]
    BudgetExceeded {
        /// Requested tokens.
        requested: usize,
        /// Available tokens.
        available: usize,
    },

    /// Secret detected.
    #[error("Secret detected: {pattern}")]
    SecretDetected {
        /// Pattern name that matched.
        pattern: String,
    },

    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for context operations.
pub type Result<T> = std::result::Result<T, ContextError>;
