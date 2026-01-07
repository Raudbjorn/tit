//! Error types for TIT.

use thiserror::Error;

use crate::ids::*;
use crate::status::*;

/// Main error type for TIT operations.
#[derive(Error, Debug)]
pub enum Error {
    // === State Machine Errors ===
    /// Invalid state transition attempted.
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidStateTransition {
        /// Current state.
        from: String,
        /// Attempted target state.
        to: String,
    },

    // === Entity Errors ===
    /// Feature not found.
    #[error("Feature not found: {0}")]
    FeatureNotFound(FeatureId),

    /// Issue not found.
    #[error("Issue not found: {0}")]
    IssueNotFound(IssueId),

    /// Task not found.
    #[error("Task not found: {0}")]
    TaskNotFound(TaskId),

    /// Execution not found.
    #[error("Execution not found: {0}")]
    ExecutionNotFound(ExecutionId),

    /// Plan not found.
    #[error("Plan not found: {0}")]
    PlanNotFound(PlanId),

    /// Checkpoint not found.
    #[error("Checkpoint not found: {0}")]
    CheckpointNotFound(CheckpointId),

    // === Orchestrator Errors ===
    /// Orchestrator not initialized.
    #[error("Orchestrator not initialized")]
    OrchestratorNotInitialized,

    /// Maximum concurrent executions reached.
    #[error("Maximum concurrent executions reached: {0}")]
    MaxConcurrencyReached(usize),

    /// Execution already running.
    #[error("Execution already running: {0}")]
    ExecutionAlreadyRunning(ExecutionId),

    // === Task Errors ===
    /// Task is blocked by dependencies.
    #[error("Task {0} is blocked by: {1:?}")]
    TaskBlocked(TaskId, Vec<TaskId>),

    /// Circular dependency detected in task graph.
    #[error("Circular dependency detected in task graph")]
    CircularDependency,

    // === Agent Errors ===
    /// Agent not available.
    #[error("Agent not available: {0}")]
    AgentNotAvailable(String),

    /// Agent execution failed.
    #[error("Agent execution failed: {0}")]
    AgentExecutionFailed(String),

    /// Agent timed out.
    #[error("Agent timed out after {0}ms")]
    AgentTimeout(u64),

    /// All fallback agents failed.
    #[error("All fallback agents failed")]
    AllFallbacksFailed,

    // === Context Errors ===
    /// Token budget exceeded.
    #[error("Token budget exceeded: requested {requested}, available {available}")]
    TokenBudgetExceeded {
        /// Tokens requested.
        requested: usize,
        /// Tokens available.
        available: usize,
    },

    /// Secret detected in context.
    #[error("Secret detected in context: {0}")]
    SecretDetected(String),

    // === Conflict Errors ===
    /// Conflict resolution failed.
    #[error("Conflict resolution failed after {turns} turns")]
    ResolutionFailed {
        /// Number of turns attempted.
        turns: u32,
    },

    /// Maximum resolution turns exceeded.
    #[error("Maximum resolution turns exceeded")]
    MaxTurnsExceeded,

    /// Rollback failed.
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),

    // === Configuration Errors ===
    /// Configuration error.
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Invalid configuration value.
    #[error("Invalid configuration value for {key}: {value}")]
    InvalidConfigValue {
        /// Configuration key.
        key: String,
        /// Invalid value.
        value: String,
    },

    // === IO Errors ===
    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// File not found.
    #[error("File not found: {0}")]
    FileNotFound(std::path::PathBuf),

    // === Serialization Errors ===
    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    // === Database Errors ===
    /// Database error.
    #[error("Database error: {0}")]
    Database(String),

    /// Cache miss.
    #[error("Cache miss for key: {0}")]
    CacheMiss(String),

    // === Channel Errors ===
    /// Channel send error.
    #[error("Channel send error: {0}")]
    ChannelSend(String),

    /// Channel receive error.
    #[error("Channel receive error")]
    ChannelRecv,

    // === Generic ===
    /// Internal error.
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type alias using TIT's error type.
pub type Result<T> = std::result::Result<T, Error>;

/// Helper trait for creating state transition errors.
pub trait StateTransitionError {
    /// Create an invalid state transition error.
    fn invalid_transition<T: std::fmt::Debug, U: std::fmt::Debug>(from: T, to: U) -> Error {
        Error::InvalidStateTransition {
            from: format!("{from:?}"),
            to: format!("{to:?}"),
        }
    }
}

impl Error {
    /// Create a state transition error.
    pub fn invalid_transition<T: std::fmt::Debug, U: std::fmt::Debug>(from: T, to: U) -> Self {
        Self::InvalidStateTransition {
            from: format!("{from:?}"),
            to: format!("{to:?}"),
        }
    }
}
