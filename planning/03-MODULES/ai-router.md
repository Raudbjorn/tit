# AI Router Module

## Overview

The AI Router manages multiple AI CLI tools (Claude Code, Gemini CLI, Antigravity) as subprocesses, handling agent selection, process lifecycle, output parsing, and fallback chains.

**Key Principle**: All AI interactions happen via CLI subprocess invocation, not direct API calls. This leverages each tool's built-in authentication, context management, and streaming capabilities.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              AI ROUTER                                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                        AGENT REGISTRY                                 │  │
│  │                                                                       │  │
│  │  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐         │  │
│  │  │  Claude Code   │  │  Gemini CLI    │  │  Antigravity   │         │  │
│  │  │                │  │                │  │                │         │  │
│  │  │ cmd: claude    │  │ cmd: gemini    │  │ cmd: antigrav  │         │  │
│  │  │ tier: primary  │  │ tier: fallback │  │ tier: interact │         │  │
│  │  │ max: 2         │  │ max: 3         │  │ max: 1         │         │  │
│  │  └────────────────┘  └────────────────┘  └────────────────┘         │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐       │
│  │   Health    │  │   Task      │  │   Process   │  │   Output    │       │
│  │   Checker   │  │   Scorer    │  │   Manager   │  │   Parser    │       │
│  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘       │
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                      CONCURRENCY MANAGER                              │  │
│  │                                                                       │  │
│  │  claude_semaphore: Semaphore(2)                                      │  │
│  │  gemini_semaphore: Semaphore(3)                                      │  │
│  │  antigravity_semaphore: Semaphore(1)                                 │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Agent Configuration

```toml
# ~/.tit/agents.toml

[[agents]]
id = "claude-code"
name = "Claude Code"
command = "claude"
args = ["--print", "--output-format", "json", "--max-turns", "10"]
tier = "primary"
timeout_seconds = 300
max_concurrent = 2
working_dir = "repo_root"  # Run from repository root
kill_signal = "SIGTERM"    # Graceful shutdown signal

# Task type strengths (used for scoring)
[agents.strengths]
bug_fix = 0.8
feature = 0.9
refactor = 0.95
documentation = 0.7
testing = 0.8
analysis = 0.9

# Cost tracking (optional)
[agents.cost]
per_1k_input_tokens = 0.003
per_1k_output_tokens = 0.015


[[agents]]
id = "gemini-cli"
name = "Gemini CLI"
command = "gemini"
args = []
tier = "fallback"
timeout_seconds = 180
max_concurrent = 3

[agents.strengths]
bug_fix = 0.85
feature = 0.7
refactor = 0.6
documentation = 0.9
testing = 0.7
analysis = 0.75


[[agents]]
id = "antigravity"
name = "Antigravity Editor"
command = "antigravity"
args = ["--headless"]
tier = "interactive"
timeout_seconds = 600
max_concurrent = 1

[agents.strengths]
bug_fix = 0.7
feature = 0.8
refactor = 0.75
documentation = 0.6
testing = 0.6
analysis = 0.5
```

---

## Core Types

```rust
// tit-agents/src/lib.rs

use tokio::process::{Child, Command};
use tokio::sync::Semaphore;

/// Configuration for an AI agent.
#[derive(Debug, Clone, Deserialize)]
pub struct AgentConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub tier: AgentTier,
    pub timeout_seconds: u64,
    pub max_concurrent: usize,
    pub working_dir: WorkingDir,
    pub kill_signal: KillSignal,
    pub strengths: HashMap<TaskType, f64>,
    pub cost: Option<AgentCost>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentTier {
    /// First choice for matching tasks
    Primary,
    /// Used when primary fails or is unavailable
    Fallback,
    /// Only used when explicitly requested
    Manual,
    /// Interactive mode only (requires user interaction)
    Interactive,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkingDir {
    RepoRoot,
    CurrentDir,
    TempDir,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum KillSignal {
    SIGTERM,
    SIGINT,
    SIGKILL,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AgentCost {
    pub per_1k_input_tokens: f64,
    pub per_1k_output_tokens: f64,
}

/// Runtime state for an agent.
pub struct AgentRuntime {
    pub config: AgentConfig,
    pub health_status: HealthStatus,
    pub last_health_check: Option<DateTime<Utc>>,
    pub semaphore: Arc<Semaphore>,
    pub active_processes: AtomicUsize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    NotFound,
    AuthFailed,
    Degraded,
    Unavailable,
}
```

---

## Agent Trait

```rust
// tit-agents/src/traits.rs

use async_trait::async_trait;

/// Trait for AI agent implementations.
#[async_trait]
pub trait Agent: Send + Sync {
    /// Get the agent's unique identifier.
    fn id(&self) -> &str;

    /// Get the agent's configuration.
    fn config(&self) -> &AgentConfig;

    /// Check if the agent is available and healthy.
    async fn health_check(&self) -> Result<HealthStatus, AgentError>;

    /// Spawn the agent process with the given context.
    async fn spawn(
        &self,
        task: &Task,
        context: &Context,
    ) -> Result<AgentProcess, AgentError>;

    /// Parse the agent's output into a structured format.
    fn parse_output(&self, output: &ExecutionOutput) -> Result<ParsedOutput, AgentError>;

    /// Get the score for how well this agent handles a task type.
    fn score_for_task(&self, task: &Task) -> f64;
}

/// A spawned agent process with streaming output.
pub struct AgentProcess {
    /// The child process handle
    pub child: Child,

    /// Channel for stdout lines
    pub stdout_rx: mpsc::Receiver<String>,

    /// Channel for stderr lines
    pub stderr_rx: mpsc::Receiver<String>,

    /// Temp files that need cleanup
    pub temp_files: Vec<PathBuf>,
}

impl AgentProcess {
    /// Wait for the process to complete.
    pub async fn wait(&mut self) -> Result<ExitStatus, std::io::Error> {
        self.child.wait().await
    }

    /// Kill the process gracefully (SIGTERM, then SIGKILL after timeout).
    pub async fn kill(&mut self, signal: KillSignal, grace_period: Duration) {
        use nix::sys::signal::{kill, Signal};
        use nix::unistd::Pid;

        if let Some(pid) = self.child.id() {
            let pid = Pid::from_raw(pid as i32);

            // Send initial signal
            let signal = match signal {
                KillSignal::SIGTERM => Signal::SIGTERM,
                KillSignal::SIGINT => Signal::SIGINT,
                KillSignal::SIGKILL => Signal::SIGKILL,
            };
            let _ = kill(pid, signal);

            // Wait for graceful shutdown
            let result = tokio::time::timeout(grace_period, self.child.wait()).await;

            // If still running, force kill
            if result.is_err() {
                let _ = kill(pid, Signal::SIGKILL);
                let _ = self.child.wait().await;
            }
        }
    }
}

impl Drop for AgentProcess {
    fn drop(&mut self) {
        // Clean up temp files
        for path in &self.temp_files {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Parsed output from an agent.
#[derive(Debug, Clone)]
pub struct ParsedOutput {
    /// Files that were created or modified
    pub file_changes: Vec<FileChange>,

    /// Commit message if agent committed
    pub commit_message: Option<String>,

    /// Any errors or warnings
    pub diagnostics: Vec<Diagnostic>,

    /// Token usage if reported
    pub token_usage: Option<TokenUsage>,

    /// Raw structured output (if JSON)
    pub raw_json: Option<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: String,
    pub change_type: ChangeType,
    pub content: Option<String>,
    pub diff: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub enum ChangeType {
    Created,
    Modified,
    Deleted,
    Renamed { from: String },
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone)]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}
```

---

## Claude Code Agent

```rust
// tit-agents/src/claude.rs

/// Claude Code agent implementation.
pub struct ClaudeCodeAgent {
    config: AgentConfig,
    semaphore: Arc<Semaphore>,
}

impl ClaudeCodeAgent {
    pub fn new(config: AgentConfig) -> Self {
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent));
        Self { config, semaphore }
    }
}

#[async_trait]
impl Agent for ClaudeCodeAgent {
    fn id(&self) -> &str {
        &self.config.id
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn health_check(&self) -> Result<HealthStatus, AgentError> {
        // Check if claude is in PATH
        let which_result = which::which(&self.config.command);
        if which_result.is_err() {
            return Ok(HealthStatus::NotFound);
        }

        // Try a simple version check
        let output = Command::new(&self.config.command)
            .arg("--version")
            .output()
            .await;

        match output {
            Ok(o) if o.status.success() => Ok(HealthStatus::Healthy),
            Ok(_) => Ok(HealthStatus::Degraded),
            Err(_) => Ok(HealthStatus::Unavailable),
        }
    }

    async fn spawn(
        &self,
        task: &Task,
        context: &Context,
    ) -> Result<AgentProcess, AgentError> {
        // Acquire concurrency permit
        let _permit = self.semaphore.acquire().await
            .map_err(|_| AgentError::ConcurrencyLimitReached)?;

        // Write context to temp file (TOON format for efficiency)
        let context_file = tempfile::NamedTempFile::with_suffix(".toon")?;
        let context_content = context.to_toon()?;
        std::fs::write(context_file.path(), &context_content)?;

        // Build the prompt
        let prompt = self.build_prompt(task, context);

        // Determine working directory
        let working_dir = match self.config.working_dir {
            WorkingDir::RepoRoot => task.repo_path.clone(),
            WorkingDir::CurrentDir => std::env::current_dir()?,
            WorkingDir::TempDir => std::env::temp_dir(),
        };

        // Build command
        let mut cmd = Command::new(&self.config.command);
        cmd.args(&self.config.args)
            .current_dir(&working_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        // Add allowed tools restriction for safety
        cmd.arg("--allowedTools")
            .arg("Read,Write,Edit,Bash,Grep,Glob");

        // Spawn the process
        let mut child = cmd.spawn()?;

        // Write prompt to stdin
        if let Some(mut stdin) = child.stdin.take() {
            use tokio::io::AsyncWriteExt;
            stdin.write_all(prompt.as_bytes()).await?;
            drop(stdin); // Close stdin to signal end of input
        }

        // Set up output streaming
        let (stdout_tx, stdout_rx) = mpsc::channel(1000);
        let (stderr_tx, stderr_rx) = mpsc::channel(1000);

        // Spawn stdout reader
        if let Some(stdout) = child.stdout.take() {
            tokio::spawn(Self::stream_output(stdout, stdout_tx));
        }

        // Spawn stderr reader
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(Self::stream_output(stderr, stderr_tx));
        }

        Ok(AgentProcess {
            child,
            stdout_rx,
            stderr_rx,
            temp_files: vec![context_file.path().to_path_buf()],
        })
    }

    fn parse_output(&self, output: &ExecutionOutput) -> Result<ParsedOutput, AgentError> {
        // Claude Code with --output-format json outputs JSON
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&output.stdout) {
            return self.parse_json_output(&json);
        }

        // Fall back to parsing text output
        self.parse_text_output(&output.stdout)
    }

    fn score_for_task(&self, task: &Task) -> f64 {
        self.config.strengths
            .get(&task.task_type)
            .copied()
            .unwrap_or(0.5)
    }
}

impl ClaudeCodeAgent {
    /// Build the prompt for Claude Code.
    fn build_prompt(&self, task: &Task, context: &Context) -> String {
        format!(
            r#"You are working on a software development task.

## Context (TOON format for efficiency)
```toon
{}
```

## Task
{}

## Instructions
1. Analyze the context and understand the codebase
2. Implement the requested changes
3. Ensure code quality and test coverage
4. Commit your changes with a descriptive message

## Constraints
- Only modify files necessary for the task
- Follow existing code style and patterns
- Do not introduce security vulnerabilities
- Do not modify files outside the repository
"#,
            context.to_toon().unwrap_or_default(),
            task.description,
        )
    }

    /// Stream output line by line.
    async fn stream_output(
        reader: impl tokio::io::AsyncRead + Unpin,
        tx: mpsc::Sender<String>,
    ) {
        use tokio::io::{AsyncBufReadExt, BufReader};

        let mut reader = BufReader::new(reader);
        let mut line = String::new();

        while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
            let _ = tx.send(line.trim_end().to_string()).await;
            line.clear();
        }
    }

    /// Parse JSON output from Claude Code.
    fn parse_json_output(&self, json: &serde_json::Value) -> Result<ParsedOutput, AgentError> {
        // Extract file changes from JSON structure
        let file_changes = json.get("files_modified")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        Some(FileChange {
                            path: v.get("path")?.as_str()?.to_string(),
                            change_type: ChangeType::Modified,
                            content: v.get("content").and_then(|c| c.as_str()).map(String::from),
                            diff: v.get("diff").and_then(|d| d.as_str()).map(String::from),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let token_usage = json.get("usage").map(|u| TokenUsage {
            input_tokens: u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0),
            output_tokens: u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0),
        });

        Ok(ParsedOutput {
            file_changes,
            commit_message: json.get("commit_message").and_then(|v| v.as_str()).map(String::from),
            diagnostics: vec![],
            token_usage,
            raw_json: Some(json.clone()),
        })
    }

    /// Parse text output (fallback).
    fn parse_text_output(&self, stdout: &str) -> Result<ParsedOutput, AgentError> {
        // Basic text parsing - look for common patterns
        let mut file_changes = vec![];

        // Look for "Created: path" or "Modified: path" patterns
        for line in stdout.lines() {
            if let Some(path) = line.strip_prefix("Created: ") {
                file_changes.push(FileChange {
                    path: path.trim().to_string(),
                    change_type: ChangeType::Created,
                    content: None,
                    diff: None,
                });
            } else if let Some(path) = line.strip_prefix("Modified: ") {
                file_changes.push(FileChange {
                    path: path.trim().to_string(),
                    change_type: ChangeType::Modified,
                    content: None,
                    diff: None,
                });
            }
        }

        Ok(ParsedOutput {
            file_changes,
            commit_message: None,
            diagnostics: vec![],
            token_usage: None,
            raw_json: None,
        })
    }
}
```

---

## AI Router

The main router that coordinates agent selection and execution.

```rust
// tit-agents/src/router.rs

/// The AI Router coordinates agent selection and execution.
pub struct AiRouter {
    /// Registered agents
    agents: HashMap<String, Box<dyn Agent>>,

    /// Agent configurations
    configs: Vec<AgentConfig>,

    /// Fallback order
    fallback_order: Vec<String>,

    /// Health check interval
    health_check_interval: Duration,

    /// Last health check results
    health_cache: RwLock<HashMap<String, (HealthStatus, DateTime<Utc>)>>,
}

impl AiRouter {
    /// Create a new router from configuration.
    pub fn from_config(configs: Vec<AgentConfig>) -> Result<Self, AgentError> {
        let mut agents: HashMap<String, Box<dyn Agent>> = HashMap::new();

        for config in &configs {
            let agent: Box<dyn Agent> = match config.command.as_str() {
                "claude" => Box::new(ClaudeCodeAgent::new(config.clone())),
                "gemini" => Box::new(GeminiCliAgent::new(config.clone())),
                "antigravity" => Box::new(AntigravityAgent::new(config.clone())),
                _ => Box::new(GenericAgent::new(config.clone())),
            };
            agents.insert(config.id.clone(), agent);
        }

        // Build fallback order: primary first, then fallback tier
        let mut fallback_order: Vec<_> = configs.iter()
            .filter(|c| c.tier == AgentTier::Primary)
            .map(|c| c.id.clone())
            .collect();

        fallback_order.extend(
            configs.iter()
                .filter(|c| c.tier == AgentTier::Fallback)
                .map(|c| c.id.clone())
        );

        Ok(Self {
            agents,
            configs: configs.clone(),
            fallback_order,
            health_check_interval: Duration::from_secs(60),
            health_cache: RwLock::new(HashMap::new()),
        })
    }

    /// Select the best agent for a task.
    pub async fn select_agent(&self, task: &Task) -> Result<&dyn Agent, AgentError> {
        // Score all healthy agents
        let mut candidates: Vec<_> = vec![];

        for agent_id in &self.fallback_order {
            if let Some(agent) = self.agents.get(agent_id) {
                let health = self.get_health(agent_id).await;
                if health == HealthStatus::Healthy {
                    let score = agent.score_for_task(task);
                    candidates.push((agent_id.clone(), score));
                }
            }
        }

        if candidates.is_empty() {
            return Err(AgentError::NoHealthyAgents);
        }

        // Sort by score (descending)
        candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let best_id = &candidates[0].0;
        Ok(self.agents.get(best_id).unwrap().as_ref())
    }

    /// Spawn an agent for a task, with fallback on failure.
    pub async fn spawn_with_fallback(
        &self,
        task: &Task,
        context: &Context,
    ) -> Result<(AgentProcess, String), AgentError> {
        let mut last_error = None;

        for agent_id in &self.fallback_order {
            if let Some(agent) = self.agents.get(agent_id) {
                let health = self.get_health(agent_id).await;
                if health != HealthStatus::Healthy {
                    continue;
                }

                match agent.spawn(task, context).await {
                    Ok(process) => {
                        tracing::info!(
                            agent_id = %agent_id,
                            task_id = %task.id,
                            "Agent spawned successfully"
                        );
                        return Ok((process, agent_id.clone()));
                    }
                    Err(e) => {
                        tracing::warn!(
                            agent_id = %agent_id,
                            error = %e,
                            "Agent spawn failed, trying next"
                        );
                        last_error = Some(e);
                        // Mark as degraded
                        self.update_health(agent_id, HealthStatus::Degraded).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or(AgentError::NoHealthyAgents))
    }

    /// Get cached health status, refreshing if stale.
    async fn get_health(&self, agent_id: &str) -> HealthStatus {
        let cache = self.health_cache.read().await;
        if let Some((status, checked_at)) = cache.get(agent_id) {
            if checked_at.elapsed() < self.health_check_interval {
                return *status;
            }
        }
        drop(cache);

        // Refresh health
        if let Some(agent) = self.agents.get(agent_id) {
            let status = agent.health_check().await.unwrap_or(HealthStatus::Unavailable);
            self.update_health(agent_id, status).await;
            status
        } else {
            HealthStatus::NotFound
        }
    }

    /// Update health cache.
    async fn update_health(&self, agent_id: &str, status: HealthStatus) {
        let mut cache = self.health_cache.write().await;
        cache.insert(agent_id.to_string(), (status, Utc::now()));
    }

    /// Run health checks on all agents.
    pub async fn health_check_all(&self) -> HashMap<String, HealthStatus> {
        let mut results = HashMap::new();

        for (agent_id, agent) in &self.agents {
            let status = agent.health_check().await.unwrap_or(HealthStatus::Unavailable);
            self.update_health(agent_id, status).await;
            results.insert(agent_id.clone(), status);
        }

        results
    }
}
```

---

## Task Scoring

```rust
// tit-agents/src/scoring.rs

/// Score a task for agent selection.
pub struct TaskScorer;

impl TaskScorer {
    /// Calculate a comprehensive score for a task-agent pair.
    pub fn score(task: &Task, agent: &dyn Agent) -> f64 {
        let mut score = 0.0;

        // Base score from agent's strength for this task type
        let type_score = agent.score_for_task(task);
        score += type_score * 0.4; // 40% weight

        // Complexity factor
        let complexity_score = Self::complexity_score(task, agent);
        score += complexity_score * 0.3; // 30% weight

        // Historical success rate (if available)
        let history_score = Self::history_score(task, agent);
        score += history_score * 0.2; // 20% weight

        // Load factor (prefer less loaded agents)
        let load_score = Self::load_score(agent);
        score += load_score * 0.1; // 10% weight

        score
    }

    /// Score based on task complexity vs agent capability.
    fn complexity_score(task: &Task, agent: &dyn Agent) -> f64 {
        let config = agent.config();

        // Claude handles complex tasks better
        if task.complexity > 7 && config.id == "claude-code" {
            return 1.0;
        }

        // Gemini is good for simpler tasks
        if task.complexity <= 4 && config.id == "gemini-cli" {
            return 0.9;
        }

        // Default middle ground
        0.7
    }

    /// Score based on historical success with similar tasks.
    fn history_score(_task: &Task, _agent: &dyn Agent) -> f64 {
        // TODO: Implement based on SQLite history
        0.5
    }

    /// Score based on current load.
    fn load_score(agent: &dyn Agent) -> f64 {
        let config = agent.config();
        // This would check actual semaphore permits
        // For now, return neutral score
        0.5
    }
}
```

---

## Timeout and Process Management

```rust
// tit-agents/src/timeout.rs

/// Execute an agent with timeout handling.
pub async fn execute_with_timeout(
    process: &mut AgentProcess,
    timeout: Duration,
    kill_signal: KillSignal,
) -> Result<ExecutionOutput, AgentError> {
    let grace_period = Duration::from_secs(5);

    let result = tokio::time::timeout(timeout, collect_output(process)).await;

    match result {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(e)) => Err(e),
        Err(_) => {
            // Timeout - kill the process
            tracing::warn!("Agent timed out after {:?}", timeout);
            process.kill(kill_signal, grace_period).await;

            Err(AgentError::Timeout {
                duration: timeout,
            })
        }
    }
}

/// Collect all output from an agent process.
async fn collect_output(process: &mut AgentProcess) -> Result<ExecutionOutput, AgentError> {
    let mut stdout_lines = vec![];
    let mut stderr_lines = vec![];

    loop {
        tokio::select! {
            Some(line) = process.stdout_rx.recv() => {
                stdout_lines.push(line);
            }
            Some(line) = process.stderr_rx.recv() => {
                stderr_lines.push(line);
            }
            status = process.wait() => {
                let status = status?;
                return Ok(ExecutionOutput {
                    stdout: stdout_lines.join("\n"),
                    stderr: stderr_lines.join("\n"),
                    structured: None,
                    exit_code: status.code().unwrap_or(-1),
                });
            }
        }
    }
}
```

---

## Error Types

```rust
// tit-agents/src/error.rs

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Agent not found: {0}")]
    NotFound(String),

    #[error("No healthy agents available")]
    NoHealthyAgents,

    #[error("Concurrency limit reached for agent")]
    ConcurrencyLimitReached,

    #[error("Agent spawn failed: {0}")]
    SpawnFailed(#[from] std::io::Error),

    #[error("Agent timed out after {duration:?}")]
    Timeout { duration: Duration },

    #[error("Agent returned non-zero exit code: {code}")]
    NonZeroExit { code: i32, stderr: String },

    #[error("Failed to parse agent output: {0}")]
    ParseError(String),

    #[error("Context preparation failed: {0}")]
    ContextError(String),

    #[error("Health check failed: {0}")]
    HealthCheckFailed(String),
}
```

---

## Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_check_caching() {
        let config = AgentConfig {
            id: "test-agent".to_string(),
            command: "echo".to_string(), // Always available
            ..Default::default()
        };

        let router = AiRouter::from_config(vec![config]).unwrap();

        // First check should hit the agent
        let health1 = router.get_health("test-agent").await;
        assert_eq!(health1, HealthStatus::Healthy);

        // Second check should use cache
        let health2 = router.get_health("test-agent").await;
        assert_eq!(health2, HealthStatus::Healthy);
    }

    #[tokio::test]
    async fn test_fallback_on_failure() {
        // Set up router with primary that fails and fallback that succeeds
        let primary = AgentConfig {
            id: "primary".to_string(),
            command: "false".to_string(), // Always fails
            tier: AgentTier::Primary,
            ..Default::default()
        };

        let fallback = AgentConfig {
            id: "fallback".to_string(),
            command: "echo".to_string(), // Always succeeds
            tier: AgentTier::Fallback,
            ..Default::default()
        };

        let router = AiRouter::from_config(vec![primary, fallback]).unwrap();

        let task = Task::default();
        let context = Context::default();

        let result = router.spawn_with_fallback(&task, &context).await;

        // Should succeed with fallback agent
        assert!(result.is_ok());
        let (_, agent_id) = result.unwrap();
        assert_eq!(agent_id, "fallback");
    }

    #[test]
    fn test_task_scoring() {
        let task = Task {
            task_type: TaskType::Refactor,
            complexity: 8,
            ..Default::default()
        };

        // Claude should score higher for complex refactoring
        let claude_config = AgentConfig {
            id: "claude-code".to_string(),
            strengths: [(TaskType::Refactor, 0.95)].into_iter().collect(),
            ..Default::default()
        };

        let gemini_config = AgentConfig {
            id: "gemini-cli".to_string(),
            strengths: [(TaskType::Refactor, 0.6)].into_iter().collect(),
            ..Default::default()
        };

        let claude = ClaudeCodeAgent::new(claude_config);
        let gemini = GeminiCliAgent::new(gemini_config);

        let claude_score = TaskScorer::score(&task, &claude);
        let gemini_score = TaskScorer::score(&task, &gemini);

        assert!(claude_score > gemini_score);
    }
}
```
