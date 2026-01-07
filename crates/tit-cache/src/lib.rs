//! TIT Cache - Local SQLite cache and persistence layer.
//!
//! Provides persistent storage for features, issues, tasks, executions,
//! and other TIT entities using SQLite.

#![warn(missing_docs)]

/// Cache error types.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// Database error.
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    /// Entity not found.
    #[error("Entity not found: {0}")]
    NotFound(String),

    /// Serialization error.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Result type for cache operations.
pub type Result<T> = std::result::Result<T, CacheError>;
