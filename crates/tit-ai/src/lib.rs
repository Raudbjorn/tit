//! TIT AI - AI agent router and subprocess management.
//!
//! Provides the Agent trait and implementations for various AI coding assistants
//! (Claude Code, Gemini CLI, Aider).

#![warn(missing_docs)]

use async_trait::async_trait;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

/// Agent type enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentType {
    /// Claude Code CLI.
    ClaudeCode,
    /// Gemini CLI.
    GeminiCli,
    /// Aider.
    Aider,
}

impl std::fmt::Display for AgentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ClaudeCode => write!(f, "claude_code"),
            Self::GeminiCli => write!(f, "gemini_cli"),
            Self::Aider => write!(f, "aider"),
        }
    }
}

/// Agent capabilities.
#[derive(Debug, Clone)]
pub struct AgentCapabilities {
    /// Maximum context window in tokens.
    pub max_context_tokens: usize,
    /// Whether the agent can edit files.
    pub supports_file_editing: bool,
    /// Whether the agent can execute code.
    pub supports_code_execution: bool,
    /// Whether the agent has web access.
    pub supports_web_access: bool,
}

/// Request to execute via an agent.
#[derive(Debug, Clone)]
pub struct AgentRequest {
    /// Execution ID for tracking.
    pub execution_id: tit_core::ExecutionId,
    /// The prompt to send.
    pub prompt: String,
    /// Working directory.
    pub working_dir: PathBuf,
    /// Execution timeout.
    pub timeout: Duration,
    /// Environment variables.
    pub env_vars: HashMap<String, String>,
}

/// Response from an agent execution.
#[derive(Debug, Clone)]
pub struct AgentResponse {
    /// Execution ID.
    pub execution_id: tit_core::ExecutionId,
    /// Agent that executed.
    pub agent: AgentType,
    /// Execution status.
    pub status: tit_core::ExecutionStatus,
    /// Output text.
    pub output: String,
    /// Files modified.
    pub files_modified: Vec<PathBuf>,
    /// Input tokens used.
    pub input_tokens: u32,
    /// Output tokens used.
    pub output_tokens: u32,
    /// Execution duration.
    pub duration: Duration,
    /// Process exit code.
    pub exit_code: i32,
}

/// Health status of an agent.
#[derive(Debug, Clone)]
pub struct HealthStatus {
    /// Whether the agent is available.
    pub available: bool,
    /// Optional message.
    pub message: Option<String>,
}

/// AI agent trait for executing prompts.
#[async_trait]
pub trait Agent: Send + Sync {
    /// Get the agent type.
    fn agent_type(&self) -> AgentType;

    /// Get agent capabilities.
    fn capabilities(&self) -> AgentCapabilities;

    /// Execute a prompt.
    async fn execute(&self, request: AgentRequest) -> Result<AgentResponse>;

    /// Check agent health/availability.
    async fn health_check(&self) -> Result<HealthStatus>;

    /// Cancel a running execution.
    async fn cancel(&self, execution_id: &tit_core::ExecutionId) -> Result<()>;
}

/// Agent errors.
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    /// Agent not available.
    #[error("Agent not available: {0}")]
    NotAvailable(String),

    /// Execution failed.
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),

    /// Timeout.
    #[error("Execution timed out after {0:?}")]
    Timeout(Duration),

    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Parse error.
    #[error("Parse error: {0}")]
    Parse(String),
}

/// Result type for agent operations.
pub type Result<T> = std::result::Result<T, AgentError>;
