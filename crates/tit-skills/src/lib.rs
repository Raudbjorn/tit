//! TIT Skills - Claude Code Skills and MCP server implementation.
//!
//! Provides a tiered tool system for context-aware AI interactions:
//! - INDEX: List available resources (~10-20 tokens)
//! - PEEK: Get metadata (~30-100 tokens)
//! - FETCH: Get specific content (~50-500 tokens)
//! - FULL: Complete data with justification (500-5000+ tokens)

#![warn(missing_docs)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tool tier for progressive context disclosure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolTier {
    /// List available resources (~10-20 tokens).
    Index,
    /// Get metadata without content (~30-100 tokens).
    Peek,
    /// Get specific content (~50-500 tokens).
    Fetch,
    /// Complete data, requires justification (500-5000+ tokens).
    Full,
}

impl ToolTier {
    /// Get the typical token budget for this tier.
    #[must_use]
    pub fn token_budget(&self) -> (usize, usize) {
        match self {
            Self::Index => (10, 20),
            Self::Peek => (30, 100),
            Self::Fetch => (50, 500),
            Self::Full => (500, 5000),
        }
    }

    /// Check if this tier requires justification.
    #[must_use]
    pub fn requires_justification(&self) -> bool {
        matches!(self, Self::Full)
    }
}

/// A skill definition for Claude Code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    /// Skill name (used in prompts).
    pub name: String,
    /// Description of what the skill does.
    pub description: String,
    /// Instructions for the AI on how to use this skill.
    pub instructions: String,
    /// Available tools in this skill.
    pub tools: Vec<ToolDefinition>,
}

/// MCP tool definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    /// Tool name.
    pub name: String,
    /// Tool description.
    pub description: String,
    /// Tool tier.
    pub tier: ToolTier,
    /// Input schema (JSON Schema).
    pub input_schema: serde_json::Value,
}

/// Tool invocation request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRequest {
    /// Tool name.
    pub name: String,
    /// Tool arguments.
    pub arguments: HashMap<String, serde_json::Value>,
    /// Justification (required for FULL tier).
    pub justification: Option<String>,
}

/// Tool invocation response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResponse {
    /// Response content.
    pub content: serde_json::Value,
    /// Actual token count (estimated).
    pub token_count: usize,
    /// Tier of the response.
    pub tier: ToolTier,
    /// Whether the response was truncated.
    pub truncated: bool,
}

/// MCP server for TIT.
#[derive(Debug)]
pub struct McpServer {
    skills: HashMap<String, Skill>,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    /// Create a new MCP server.
    #[must_use]
    pub fn new() -> Self {
        Self {
            skills: HashMap::new(),
        }
    }

    /// Register a skill.
    pub fn register_skill(&mut self, skill: Skill) {
        self.skills.insert(skill.name.clone(), skill);
    }

    /// List available tools.
    #[must_use]
    pub fn list_tools(&self) -> Vec<&ToolDefinition> {
        self.skills
            .values()
            .flat_map(|s| s.tools.iter())
            .collect()
    }

    /// Handle a tool request.
    pub async fn handle_request(&self, request: ToolRequest) -> Result<ToolResponse> {
        // Find the tool
        let tool = self
            .skills
            .values()
            .flat_map(|s| s.tools.iter())
            .find(|t| t.name == request.name)
            .ok_or_else(|| SkillError::ToolNotFound(request.name.clone()))?;

        // Check justification requirement
        if tool.tier.requires_justification() && request.justification.is_none() {
            return Err(SkillError::JustificationRequired);
        }

        // This would dispatch to actual tool handlers
        Ok(ToolResponse {
            content: serde_json::json!({"status": "ok"}),
            token_count: 10,
            tier: tool.tier,
            truncated: false,
        })
    }
}

/// Default TIT skill definition.
pub fn tit_skill() -> Skill {
    Skill {
        name: "tit".to_string(),
        description: "Terminal Issue Tracker skill for managing features, issues, and tasks".to_string(),
        instructions: r#"
You are working with TIT (Terminal Issue Tracker). Use the tiered tools to gather context efficiently:

1. Start with INDEX tools to discover what's available
2. Use PEEK to get metadata before fetching full content
3. Only use FETCH/FULL when you need specific details
4. FULL tier requires justification - explain why you need all the data
"#.to_string(),
        tools: vec![
            ToolDefinition {
                name: "tit_list_features".to_string(),
                description: "List all features (INDEX tier)".to_string(),
                tier: ToolTier::Index,
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "status": {
                            "type": "string",
                            "enum": ["all", "active", "completed"]
                        }
                    }
                }),
            },
            ToolDefinition {
                name: "tit_peek_feature".to_string(),
                description: "Get feature metadata (PEEK tier)".to_string(),
                tier: ToolTier::Peek,
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "feature_id": { "type": "string" }
                    },
                    "required": ["feature_id"]
                }),
            },
            ToolDefinition {
                name: "tit_fetch_feature".to_string(),
                description: "Get feature with issues (FETCH tier)".to_string(),
                tier: ToolTier::Fetch,
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "feature_id": { "type": "string" },
                        "include_tasks": { "type": "boolean" }
                    },
                    "required": ["feature_id"]
                }),
            },
            ToolDefinition {
                name: "tit_full_context".to_string(),
                description: "Get complete feature context (FULL tier, requires justification)".to_string(),
                tier: ToolTier::Full,
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "feature_id": { "type": "string" },
                        "justification": { "type": "string" }
                    },
                    "required": ["feature_id", "justification"]
                }),
            },
        ],
    }
}

/// Skill errors.
#[derive(Debug, thiserror::Error)]
pub enum SkillError {
    /// Tool not found.
    #[error("Tool not found: {0}")]
    ToolNotFound(String),

    /// Justification required for FULL tier.
    #[error("FULL tier requires justification")]
    JustificationRequired,

    /// Invalid arguments.
    #[error("Invalid arguments: {0}")]
    InvalidArguments(String),

    /// Serialization error.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Result type for skill operations.
pub type Result<T> = std::result::Result<T, SkillError>;
