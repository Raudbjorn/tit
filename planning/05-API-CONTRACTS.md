# API Contracts

## Overview

This document defines all API contracts in TIT, including:
- Internal module interfaces (Rust traits)
- CLI command interface
- GitHub API integration contracts
- AI agent communication protocols
- Event bus message contracts

## Internal Module APIs

### Core Orchestrator API

```rust
/// Core orchestrator trait for task management and execution coordination
#[async_trait]
pub trait Orchestrator: Send + Sync {
    /// Initialize the orchestrator with configuration
    async fn initialize(&mut self, config: OrchestratorConfig) -> Result<()>;

    /// Submit a new feature for processing
    async fn submit_feature(&self, feature: Feature) -> Result<FeatureId>;

    /// Submit an issue under a feature
    async fn submit_issue(&self, issue: Issue) -> Result<IssueId>;

    /// Generate execution plan for an issue
    async fn plan_issue(&self, issue_id: &IssueId) -> Result<Plan>;

    /// Execute a specific task
    async fn execute_task(&self, task_id: &TaskId) -> Result<ExecutionId>;

    /// Execute all ready tasks for an issue
    async fn execute_issue(&self, issue_id: &IssueId) -> Result<Vec<ExecutionId>>;

    /// Get current orchestrator status
    async fn status(&self) -> Result<OrchestratorStatus>;

    /// Cancel a running execution
    async fn cancel_execution(&self, execution_id: &ExecutionId) -> Result<()>;

    /// Pause all executions
    async fn pause(&self) -> Result<()>;

    /// Resume paused executions
    async fn resume(&self) -> Result<()>;

    /// Shutdown gracefully
    async fn shutdown(&self) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct OrchestratorConfig {
    pub max_concurrent_executions: usize,
    pub default_agent: AgentType,
    pub fallback_chain: Vec<AgentType>,
    pub auto_plan: bool,
    pub auto_execute: bool,
}

#[derive(Debug, Clone)]
pub struct OrchestratorStatus {
    pub state: OrchestratorState,
    pub active_executions: Vec<ExecutionSummary>,
    pub pending_tasks: usize,
    pub completed_today: usize,
    pub failed_today: usize,
}

#[derive(Debug, Clone, Copy)]
pub enum OrchestratorState {
    Idle,
    Running,
    Paused,
    ShuttingDown,
}

#[derive(Debug, Clone)]
pub struct ExecutionSummary {
    pub id: ExecutionId,
    pub task_id: TaskId,
    pub agent: AgentType,
    pub status: ExecutionStatus,
    pub elapsed_ms: u64,
}
```

### Scheduler API

```rust
/// Task scheduler for managing execution order and concurrency
#[async_trait]
pub trait Scheduler: Send + Sync {
    /// Add a task to the scheduling queue
    async fn enqueue(&self, task: Task) -> Result<()>;

    /// Get the next task ready for execution
    async fn dequeue(&self) -> Result<Option<Task>>;

    /// Mark a task as completed
    async fn complete(&self, task_id: &TaskId, result: TaskResult) -> Result<()>;

    /// Mark a task as failed
    async fn fail(&self, task_id: &TaskId, error: &str) -> Result<()>;

    /// Block a task on dependencies
    async fn block(&self, task_id: &TaskId, blocked_by: Vec<TaskId>) -> Result<()>;

    /// Unblock tasks when dependency completes
    async fn unblock(&self, completed_task_id: &TaskId) -> Result<Vec<TaskId>>;

    /// Get all tasks in a specific status
    async fn tasks_by_status(&self, status: TaskStatus) -> Result<Vec<Task>>;

    /// Get the task dependency graph
    async fn dependency_graph(&self) -> Result<TaskGraph>;

    /// Reorder task priorities
    async fn reprioritize(&self, task_id: &TaskId, priority: Priority) -> Result<()>;
}

#[derive(Debug)]
pub struct TaskResult {
    pub success: bool,
    pub files_modified: Vec<PathBuf>,
    pub output_summary: Option<String>,
    pub tokens_used: u32,
}

#[derive(Debug)]
pub struct TaskGraph {
    pub nodes: Vec<TaskNode>,
    pub edges: Vec<(TaskId, TaskId)>,
}

#[derive(Debug)]
pub struct TaskNode {
    pub task: Task,
    pub depth: usize,
    pub can_execute: bool,
}
```

### AI Router API

```rust
/// AI agent router for executing prompts across different AI providers
#[async_trait]
pub trait AiRouter: Send + Sync {
    /// Execute a prompt with the specified agent
    async fn execute(
        &self,
        agent: AgentType,
        prompt: &str,
        options: ExecuteOptions,
    ) -> Result<AgentResponse>;

    /// Execute with automatic fallback on failure
    async fn execute_with_fallback(
        &self,
        prompt: &str,
        options: ExecuteOptions,
    ) -> Result<AgentResponse>;

    /// Check if an agent is available
    async fn is_available(&self, agent: AgentType) -> bool;

    /// Get agent capabilities
    fn capabilities(&self, agent: AgentType) -> Option<AgentCapabilities>;

    /// Get current rate limit status
    async fn rate_limit_status(&self, agent: AgentType) -> Option<RateLimitStatus>;

    /// Cancel a running execution
    async fn cancel(&self, execution_id: &ExecutionId) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct ExecuteOptions {
    pub timeout: Duration,
    pub max_tokens: Option<usize>,
    pub working_dir: Option<PathBuf>,
    pub env_vars: HashMap<String, String>,
    pub allow_file_writes: bool,
    pub allow_network: bool,
}

impl Default for ExecuteOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(300),
            max_tokens: None,
            working_dir: None,
            env_vars: HashMap::new(),
            allow_file_writes: true,
            allow_network: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AgentResponse {
    pub execution_id: ExecutionId,
    pub agent: AgentType,
    pub status: ExecutionStatus,
    pub output: String,
    pub files_modified: Vec<PathBuf>,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub duration: Duration,
    pub exit_code: i32,
}

#[derive(Debug, Clone)]
pub struct AgentCapabilities {
    pub max_context_tokens: usize,
    pub supports_file_editing: bool,
    pub supports_code_execution: bool,
    pub supports_web_access: bool,
    pub supports_streaming: bool,
}

#[derive(Debug, Clone)]
pub struct RateLimitStatus {
    pub remaining: u32,
    pub limit: u32,
    pub resets_at: DateTime<Utc>,
}
```

### Agent Trait

```rust
/// Individual AI agent implementation
#[async_trait]
pub trait Agent: Send + Sync {
    /// Get the agent type identifier
    fn agent_type(&self) -> AgentType;

    /// Get agent capabilities
    fn capabilities(&self) -> AgentCapabilities;

    /// Execute a prompt and return the response
    async fn execute(&self, request: AgentRequest) -> Result<AgentResponse>;

    /// Check if the agent is ready to accept requests
    async fn health_check(&self) -> Result<HealthStatus>;

    /// Cancel a running execution
    async fn cancel(&self, execution_id: &ExecutionId) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct AgentRequest {
    pub execution_id: ExecutionId,
    pub prompt: String,
    pub working_dir: PathBuf,
    pub timeout: Duration,
    pub env_vars: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct HealthStatus {
    pub available: bool,
    pub message: Option<String>,
    pub latency_ms: Option<u64>,
}
```

### Context Manager API

```rust
/// Context manager for assembling and optimizing prompt context
#[async_trait]
pub trait ContextManager: Send + Sync {
    /// Build context for a task execution
    async fn build_context(&self, request: ContextRequest) -> Result<Context>;

    /// Estimate tokens for given content
    fn estimate_tokens(&self, content: &str) -> usize;

    /// Encode context to TOON format
    fn encode_toon(&self, context: &Context) -> Result<String>;

    /// Decode TOON to context
    fn decode_toon(&self, toon: &str) -> Result<Context>;

    /// Scan content for secrets
    fn scan_secrets(&self, content: &str) -> Vec<SecretMatch>;

    /// Redact secrets from content
    fn redact_secrets(&self, content: &str) -> String;

    /// Get cached context if available
    async fn get_cached(&self, hash: &str) -> Option<Context>;

    /// Cache a context for reuse
    async fn cache_context(&self, context: &Context) -> Result<String>;
}

#[derive(Debug, Clone)]
pub struct ContextRequest {
    pub task: Task,
    pub budget: TokenBudget,
    pub include_files: Vec<PathBuf>,
    pub exclude_patterns: Vec<String>,
    pub include_history: bool,
    pub include_documentation: bool,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub sections: Vec<ContextSection>,
    pub total_tokens: usize,
    pub budget: TokenBudget,
    pub hash: String,
}

#[derive(Debug, Clone)]
pub struct SecretMatch {
    pub pattern_name: String,
    pub start: usize,
    pub end: usize,
    pub redacted: String,
}
```

### GitHub Integration API

```rust
/// GitHub API client interface
#[async_trait]
pub trait GitHubClient: Send + Sync {
    // === Issues ===

    /// List issues with filtering
    async fn list_issues(&self, filter: IssueFilter) -> Result<Vec<GitHubIssue>>;

    /// Get a single issue by number
    async fn get_issue(&self, number: u64) -> Result<GitHubIssue>;

    /// Create a new issue
    async fn create_issue(&self, request: CreateIssueRequest) -> Result<GitHubIssue>;

    /// Update an existing issue
    async fn update_issue(&self, number: u64, request: UpdateIssueRequest) -> Result<GitHubIssue>;

    /// Add a comment to an issue
    async fn add_comment(&self, issue_number: u64, body: &str) -> Result<GitHubComment>;

    // === Pull Requests ===

    /// List pull requests
    async fn list_pull_requests(&self, filter: PrFilter) -> Result<Vec<GitHubPullRequest>>;

    /// Get a single PR by number
    async fn get_pull_request(&self, number: u64) -> Result<GitHubPullRequest>;

    /// Create a new pull request
    async fn create_pull_request(&self, request: CreatePrRequest) -> Result<GitHubPullRequest>;

    /// Get PR diff
    async fn get_pr_diff(&self, number: u64) -> Result<String>;

    /// Get PR files changed
    async fn get_pr_files(&self, number: u64) -> Result<Vec<PrFile>>;

    /// Request review on PR
    async fn request_review(&self, pr_number: u64, reviewers: Vec<String>) -> Result<()>;

    /// Submit PR review
    async fn submit_review(&self, pr_number: u64, review: PrReview) -> Result<()>;

    // === Repository ===

    /// Get repository info
    async fn get_repository(&self) -> Result<GitHubRepository>;

    /// Get file content
    async fn get_file_content(&self, path: &str, ref_: Option<&str>) -> Result<String>;

    /// Get directory listing
    async fn list_directory(&self, path: &str, ref_: Option<&str>) -> Result<Vec<GitHubContent>>;

    // === Rate Limiting ===

    /// Get current rate limit status
    async fn rate_limit(&self) -> Result<GitHubRateLimit>;

    // === Webhooks (for future use) ===

    /// Register webhook
    async fn register_webhook(&self, config: WebhookConfig) -> Result<WebhookId>;
}

#[derive(Debug, Clone)]
pub struct IssueFilter {
    pub state: Option<IssueState>,
    pub labels: Vec<String>,
    pub assignee: Option<String>,
    pub since: Option<DateTime<Utc>>,
    pub per_page: u32,
    pub page: u32,
}

#[derive(Debug, Clone)]
pub struct PrFilter {
    pub state: Option<PrState>,
    pub head: Option<String>,
    pub base: Option<String>,
    pub sort: Option<PrSort>,
    pub per_page: u32,
    pub page: u32,
}

#[derive(Debug, Clone)]
pub struct CreateIssueRequest {
    pub title: String,
    pub body: Option<String>,
    pub labels: Vec<String>,
    pub assignees: Vec<String>,
    pub milestone: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct CreatePrRequest {
    pub title: String,
    pub body: Option<String>,
    pub head: String,
    pub base: String,
    pub draft: bool,
}

#[derive(Debug, Clone)]
pub struct PrReview {
    pub event: ReviewEvent,
    pub body: Option<String>,
    pub comments: Vec<ReviewComment>,
}

#[derive(Debug, Clone, Copy)]
pub enum ReviewEvent {
    Approve,
    RequestChanges,
    Comment,
}

#[derive(Debug, Clone)]
pub struct ReviewComment {
    pub path: String,
    pub line: u32,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct GitHubRateLimit {
    pub core: RateLimitResource,
    pub search: RateLimitResource,
    pub graphql: RateLimitResource,
}

#[derive(Debug, Clone)]
pub struct RateLimitResource {
    pub limit: u32,
    pub remaining: u32,
    pub reset: DateTime<Utc>,
}
```

### Local Cache API

```rust
/// Local cache repository interface
#[async_trait]
pub trait CacheRepository: Send + Sync {
    // === Features ===
    async fn get_feature(&self, id: &FeatureId) -> Result<Option<Feature>>;
    async fn list_features(&self, filter: FeatureFilter) -> Result<Vec<Feature>>;
    async fn save_feature(&self, feature: &Feature) -> Result<()>;
    async fn delete_feature(&self, id: &FeatureId) -> Result<()>;

    // === Issues ===
    async fn get_issue(&self, id: &IssueId) -> Result<Option<Issue>>;
    async fn list_issues(&self, filter: LocalIssueFilter) -> Result<Vec<Issue>>;
    async fn save_issue(&self, issue: &Issue) -> Result<()>;
    async fn delete_issue(&self, id: &IssueId) -> Result<()>;

    // === Tasks ===
    async fn get_task(&self, id: &TaskId) -> Result<Option<Task>>;
    async fn list_tasks(&self, filter: TaskFilter) -> Result<Vec<Task>>;
    async fn save_task(&self, task: &Task) -> Result<()>;
    async fn update_task_status(&self, id: &TaskId, status: TaskStatus) -> Result<()>;

    // === Executions ===
    async fn get_execution(&self, id: &ExecutionId) -> Result<Option<Execution>>;
    async fn list_executions(&self, filter: ExecutionFilter) -> Result<Vec<Execution>>;
    async fn save_execution(&self, execution: &Execution) -> Result<()>;

    // === Plans ===
    async fn get_plan(&self, id: &PlanId) -> Result<Option<Plan>>;
    async fn get_latest_plan(&self, issue_id: &IssueId) -> Result<Option<Plan>>;
    async fn save_plan(&self, plan: &Plan) -> Result<()>;

    // === Conflicts ===
    async fn get_conflict(&self, id: &ConflictId) -> Result<Option<Conflict>>;
    async fn list_conflicts(&self, filter: ConflictFilter) -> Result<Vec<Conflict>>;
    async fn save_conflict(&self, conflict: &Conflict) -> Result<()>;

    // === Checkpoints ===
    async fn get_checkpoint(&self, id: &CheckpointId) -> Result<Option<Checkpoint>>;
    async fn save_checkpoint(&self, checkpoint: &Checkpoint) -> Result<()>;
    async fn delete_old_checkpoints(&self, before: DateTime<Utc>) -> Result<u32>;

    // === Cache Management ===
    async fn get_etag(&self, url: &str) -> Result<Option<EtagEntry>>;
    async fn save_etag(&self, url: &str, entry: &EtagEntry) -> Result<()>;
    async fn get_cached_context(&self, hash: &str) -> Result<Option<String>>;
    async fn save_cached_context(&self, hash: &str, content: &str) -> Result<()>;
    async fn cleanup_expired(&self) -> Result<CleanupStats>;
}

#[derive(Debug, Clone)]
pub struct FeatureFilter {
    pub status: Option<FeatureStatus>,
    pub source: Option<String>,
    pub labels: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct LocalIssueFilter {
    pub feature_id: Option<FeatureId>,
    pub status: Option<IssueStatus>,
    pub issue_type: Option<IssueType>,
}

#[derive(Debug, Clone)]
pub struct TaskFilter {
    pub issue_id: Option<IssueId>,
    pub status: Option<TaskStatus>,
    pub assigned_agent: Option<AgentType>,
}

#[derive(Debug, Clone)]
pub struct ExecutionFilter {
    pub task_id: Option<TaskId>,
    pub agent: Option<AgentType>,
    pub status: Option<ExecutionStatus>,
    pub since: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct ConflictFilter {
    pub execution_id: Option<ExecutionId>,
    pub status: Option<ConflictStatus>,
    pub conflict_type: Option<ConflictType>,
}

#[derive(Debug, Clone)]
pub struct EtagEntry {
    pub etag: String,
    pub response_body: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct CleanupStats {
    pub etag_entries_removed: u32,
    pub context_entries_removed: u32,
    pub checkpoints_removed: u32,
    pub bytes_freed: u64,
}
```

### Conflict Resolver API

```rust
/// Conflict resolution interface
#[async_trait]
pub trait ConflictResolver: Send + Sync {
    /// Detect conflicts in the current state
    async fn detect_conflicts(&self) -> Result<Vec<Conflict>>;

    /// Resolve a specific conflict
    async fn resolve(&self, conflict_id: &ConflictId) -> Result<ResolutionResult>;

    /// Resolve all detected conflicts
    async fn resolve_all(&self, execution_id: &ExecutionId) -> Result<BatchResolutionResult>;

    /// Create a checkpoint before resolution
    async fn create_checkpoint(&self, execution_id: &ExecutionId) -> Result<CheckpointId>;

    /// Rollback to a checkpoint
    async fn rollback(&self, checkpoint_id: &CheckpointId) -> Result<()>;

    /// Get resolution history for an execution
    async fn resolution_history(&self, execution_id: &ExecutionId) -> Result<Vec<ResolutionAttempt>>;
}

#[derive(Debug)]
pub struct ResolutionResult {
    pub conflict_id: ConflictId,
    pub status: ResolutionStatus,
    pub turns_used: u32,
    pub resolved_by: Option<String>,
    pub resolution_content: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub enum ResolutionStatus {
    Resolved,
    PartiallyResolved,
    Failed,
    Escalated,
    RolledBack,
}

#[derive(Debug)]
pub struct BatchResolutionResult {
    pub total_conflicts: usize,
    pub resolved: usize,
    pub failed: usize,
    pub escalated: usize,
    pub results: Vec<ResolutionResult>,
}

#[derive(Debug)]
pub struct ResolutionAttempt {
    pub conflict_id: ConflictId,
    pub turn: u32,
    pub strategy_used: String,
    pub success: bool,
    pub timestamp: DateTime<Utc>,
}
```

### TUI Interface API

```rust
/// TUI application interface
pub trait TuiApp {
    /// Initialize the TUI
    fn init(&mut self, config: TuiConfig) -> Result<()>;

    /// Run the main event loop
    fn run(&mut self) -> Result<()>;

    /// Handle a terminal event
    fn handle_event(&mut self, event: TerminalEvent) -> Result<Action>;

    /// Render the current state
    fn render(&self, frame: &mut Frame);

    /// Get current view state
    fn view_state(&self) -> &ViewState;

    /// Switch to a different view
    fn switch_view(&mut self, view: View) -> Result<()>;

    /// Shutdown the TUI
    fn shutdown(&mut self) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct TuiConfig {
    pub theme: Theme,
    pub refresh_rate_ms: u64,
    pub keybindings: KeybindingSet,
    pub show_tokens: bool,
    pub show_timestamps: bool,
}

#[derive(Debug)]
pub enum TerminalEvent {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize(u16, u16),
    Tick,
}

#[derive(Debug)]
pub enum Action {
    None,
    Quit,
    SwitchView(View),
    SelectItem(usize),
    ExecuteCommand(String),
    Refresh,
    ShowHelp,
    ShowError(String),
}

#[derive(Debug, Clone, Copy)]
pub enum View {
    Dashboard,
    FeatureList,
    FeatureDetail,
    IssueDetail,
    TaskDetail,
    ExecutionLog,
    ConflictResolution,
    Settings,
    Help,
}

#[derive(Debug)]
pub struct ViewState {
    pub current_view: View,
    pub selected_feature: Option<FeatureId>,
    pub selected_issue: Option<IssueId>,
    pub selected_task: Option<TaskId>,
    pub scroll_position: usize,
    pub filter_text: String,
}
```

## CLI Command Interface

### Command Structure

```
tit <COMMAND> [OPTIONS]

COMMANDS:
    init        Initialize TIT in current directory
    sync        Sync with GitHub
    feature     Manage features
    issue       Manage issues
    task        Manage tasks
    plan        Generate and manage plans
    run         Execute tasks
    status      Show current status
    log         View execution logs
    config      Manage configuration
    cache       Manage local cache
    tui         Launch terminal UI

GLOBAL OPTIONS:
    -v, --verbose    Increase verbosity
    -q, --quiet      Suppress output
    --config <PATH>  Config file path
    --data-dir <DIR> Data directory
    -h, --help       Print help
    -V, --version    Print version
```

### Command Definitions

```rust
use clap::{Parser, Subcommand, Args};

#[derive(Parser)]
#[command(name = "tit")]
#[command(about = "Terminal Issue Tracker - AI-powered development orchestration")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Increase verbosity (-v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    /// Suppress output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Config file path
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,

    /// Data directory
    #[arg(long, global = true)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize TIT in current directory
    Init(InitArgs),

    /// Sync with GitHub
    Sync(SyncArgs),

    /// Manage features
    #[command(subcommand)]
    Feature(FeatureCommands),

    /// Manage issues
    #[command(subcommand)]
    Issue(IssueCommands),

    /// Manage tasks
    #[command(subcommand)]
    Task(TaskCommands),

    /// Generate and manage plans
    #[command(subcommand)]
    Plan(PlanCommands),

    /// Execute tasks
    Run(RunArgs),

    /// Show current status
    Status(StatusArgs),

    /// View execution logs
    Log(LogArgs),

    /// Manage configuration
    #[command(subcommand)]
    Config(ConfigCommands),

    /// Manage local cache
    #[command(subcommand)]
    Cache(CacheCommands),

    /// Launch terminal UI
    Tui(TuiArgs),
}

#[derive(Args)]
pub struct InitArgs {
    /// GitHub repository (owner/repo)
    #[arg(short, long)]
    pub repo: Option<String>,

    /// Skip GitHub setup
    #[arg(long)]
    pub local_only: bool,
}

#[derive(Args)]
pub struct SyncArgs {
    /// Sync direction
    #[arg(value_enum, default_value = "both")]
    pub direction: SyncDirection,

    /// Only sync specific issue numbers
    #[arg(short, long)]
    pub issues: Vec<u64>,

    /// Force full sync (ignore cache)
    #[arg(long)]
    pub force: bool,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum SyncDirection {
    Pull,
    Push,
    Both,
}

#[derive(Subcommand)]
pub enum FeatureCommands {
    /// List features
    List {
        /// Filter by status
        #[arg(short, long)]
        status: Option<String>,

        /// Output format
        #[arg(short, long, value_enum, default_value = "table")]
        format: OutputFormat,
    },

    /// Show feature details
    Show {
        /// Feature ID or title pattern
        id: String,
    },

    /// Create a new feature
    Create {
        /// Feature title
        title: String,

        /// Feature description
        #[arg(short, long)]
        description: Option<String>,

        /// Labels
        #[arg(short, long)]
        labels: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum IssueCommands {
    /// List issues
    List {
        /// Feature to filter by
        #[arg(short, long)]
        feature: Option<String>,

        /// Status filter
        #[arg(short, long)]
        status: Option<String>,

        /// Output format
        #[arg(short, long, value_enum, default_value = "table")]
        format: OutputFormat,
    },

    /// Show issue details
    Show {
        /// Issue ID or number
        id: String,
    },

    /// Import issue from GitHub
    Import {
        /// GitHub issue number
        number: u64,
    },

    /// Analyze issue complexity
    Analyze {
        /// Issue ID
        id: String,
    },
}

#[derive(Subcommand)]
pub enum TaskCommands {
    /// List tasks
    List {
        /// Issue to filter by
        #[arg(short, long)]
        issue: Option<String>,

        /// Status filter
        #[arg(short, long)]
        status: Option<String>,
    },

    /// Show task details
    Show {
        /// Task ID
        id: String,
    },

    /// Create a task manually
    Create {
        /// Parent issue ID
        #[arg(short, long)]
        issue: String,

        /// Task title
        title: String,

        /// Task type
        #[arg(short = 'T', long, value_enum)]
        task_type: TaskTypeArg,
    },

    /// Assign agent to task
    Assign {
        /// Task ID
        id: String,

        /// Agent to assign
        #[arg(value_enum)]
        agent: AgentArg,
    },
}

#[derive(Subcommand)]
pub enum PlanCommands {
    /// Generate plan for an issue
    Generate {
        /// Issue ID
        issue: String,

        /// Agent to use for planning
        #[arg(short, long, value_enum)]
        agent: Option<AgentArg>,
    },

    /// Show current plan
    Show {
        /// Issue ID or plan ID
        id: String,
    },

    /// Approve a plan
    Approve {
        /// Plan ID
        id: String,
    },

    /// Abandon a plan
    Abandon {
        /// Plan ID
        id: String,

        /// Reason for abandoning
        #[arg(short, long)]
        reason: Option<String>,
    },
}

#[derive(Args)]
pub struct RunArgs {
    /// Specific task ID to run
    #[arg(short, long)]
    pub task: Option<String>,

    /// Issue ID to run all ready tasks
    #[arg(short, long)]
    pub issue: Option<String>,

    /// Agent to use
    #[arg(short, long, value_enum)]
    pub agent: Option<AgentArg>,

    /// Run in dry-run mode (no changes)
    #[arg(long)]
    pub dry_run: bool,

    /// Maximum concurrent executions
    #[arg(long, default_value = "1")]
    pub concurrency: usize,
}

#[derive(Args)]
pub struct StatusArgs {
    /// Show detailed status
    #[arg(short, long)]
    pub detailed: bool,

    /// Output format
    #[arg(short, long, value_enum, default_value = "text")]
    pub format: OutputFormat,
}

#[derive(Args)]
pub struct LogArgs {
    /// Execution ID to show logs for
    pub execution: Option<String>,

    /// Show last N executions
    #[arg(short, long, default_value = "10")]
    pub last: usize,

    /// Follow log output
    #[arg(short, long)]
    pub follow: bool,
}

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// Show current configuration
    Show,

    /// Edit configuration
    Edit,

    /// Set a configuration value
    Set {
        /// Key path (e.g., "agents.default")
        key: String,

        /// Value to set
        value: String,
    },

    /// Get a configuration value
    Get {
        /// Key path
        key: String,
    },
}

#[derive(Subcommand)]
pub enum CacheCommands {
    /// Show cache statistics
    Stats,

    /// Clear cache
    Clear {
        /// Clear only expired entries
        #[arg(long)]
        expired_only: bool,
    },

    /// Export cache to file
    Export {
        /// Output file
        output: PathBuf,
    },

    /// Import cache from file
    Import {
        /// Input file
        input: PathBuf,
    },
}

#[derive(Args)]
pub struct TuiArgs {
    /// Theme to use
    #[arg(short, long, value_enum)]
    pub theme: Option<ThemeArg>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
    Toon,
    Compact,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum AgentArg {
    ClaudeCode,
    GeminiCli,
    Aider,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum TaskTypeArg {
    Implement,
    Review,
    Test,
    Fix,
    Refactor,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum ThemeArg {
    Dark,
    Light,
    Auto,
}
```

## Event Bus Protocol

### Event Message Format

```rust
/// Event message envelope
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMessage {
    /// Unique message ID
    pub id: String,

    /// Event timestamp
    pub timestamp: DateTime<Utc>,

    /// Event source module
    pub source: EventSource,

    /// Event payload
    pub event: Event,

    /// Correlation ID for tracing
    pub correlation_id: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EventSource {
    Orchestrator,
    Scheduler,
    AiRouter,
    ContextManager,
    GitHubClient,
    ConflictResolver,
    CacheRepository,
    Tui,
    Cli,
}

/// Event bus interface
#[async_trait]
pub trait EventBus: Send + Sync {
    /// Subscribe to events
    fn subscribe(&self) -> broadcast::Receiver<EventMessage>;

    /// Publish an event
    async fn publish(&self, event: Event) -> Result<()>;

    /// Publish with correlation ID
    async fn publish_correlated(&self, event: Event, correlation_id: &str) -> Result<()>;
}
```

### Subscription Patterns

```rust
/// Event filter for subscriptions
pub struct EventFilter {
    pub sources: Option<Vec<EventSource>>,
    pub event_types: Option<Vec<String>>,
    pub correlation_ids: Option<Vec<String>>,
}

/// Filtered event subscriber
pub struct FilteredSubscriber {
    receiver: broadcast::Receiver<EventMessage>,
    filter: EventFilter,
}

impl FilteredSubscriber {
    pub async fn next(&mut self) -> Option<EventMessage> {
        loop {
            match self.receiver.recv().await {
                Ok(msg) if self.matches(&msg) => return Some(msg),
                Ok(_) => continue,
                Err(_) => return None,
            }
        }
    }

    fn matches(&self, msg: &EventMessage) -> bool {
        if let Some(sources) = &self.filter.sources {
            if !sources.contains(&msg.source) {
                return false;
            }
        }

        if let Some(types) = &self.filter.event_types {
            let event_type = event_type_name(&msg.event);
            if !types.iter().any(|t| t == event_type) {
                return false;
            }
        }

        if let Some(ids) = &self.filter.correlation_ids {
            if let Some(corr_id) = &msg.correlation_id {
                if !ids.contains(corr_id) {
                    return false;
                }
            } else {
                return false;
            }
        }

        true
    }
}
```

## Error Contracts

### Error Types

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TitError {
    // === Orchestrator Errors ===
    #[error("Orchestrator not initialized")]
    OrchestratorNotInitialized,

    #[error("Maximum concurrent executions reached: {0}")]
    MaxConcurrencyReached(usize),

    #[error("Execution already running: {0}")]
    ExecutionAlreadyRunning(ExecutionId),

    // === Agent Errors ===
    #[error("Agent not available: {0:?}")]
    AgentNotAvailable(AgentType),

    #[error("Agent execution failed: {0}")]
    AgentExecutionFailed(String),

    #[error("Agent timeout after {0:?}")]
    AgentTimeout(Duration),

    #[error("All fallback agents failed")]
    AllFallbacksFailed,

    // === Context Errors ===
    #[error("Token budget exceeded: requested {requested}, available {available}")]
    TokenBudgetExceeded { requested: usize, available: usize },

    #[error("Failed to encode TOON: {0}")]
    ToonEncodingFailed(String),

    #[error("Secret detected in context: {0}")]
    SecretDetected(String),

    // === GitHub Errors ===
    #[error("GitHub API error: {status} - {message}")]
    GitHubApiError { status: u16, message: String },

    #[error("Rate limit exceeded, resets at {reset_at}")]
    RateLimitExceeded { reset_at: DateTime<Utc> },

    #[error("GitHub resource not found: {0}")]
    GitHubNotFound(String),

    // === Conflict Errors ===
    #[error("Conflict resolution failed after {turns} turns")]
    ResolutionFailed { turns: u32 },

    #[error("Maximum resolution turns exceeded")]
    MaxTurnsExceeded,

    #[error("Checkpoint not found: {0}")]
    CheckpointNotFound(CheckpointId),

    #[error("Rollback failed: {0}")]
    RollbackFailed(String),

    // === Cache Errors ===
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Cache miss for key: {0}")]
    CacheMiss(String),

    // === Configuration Errors ===
    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Invalid configuration value: {key} = {value}")]
    InvalidConfigValue { key: String, value: String },

    // === IO Errors ===
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    // === Task Errors ===
    #[error("Task not found: {0}")]
    TaskNotFound(TaskId),

    #[error("Task blocked by: {0:?}")]
    TaskBlocked(Vec<TaskId>),

    #[error("Circular dependency detected")]
    CircularDependency,

    // === Serialization Errors ===
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("TOML parse error: {0}")]
    TomlError(#[from] toml::de::Error),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, TitError>;
```

### Error Response Format

```rust
/// Standard error response for CLI output
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: String,
    pub details: Option<serde_json::Value>,
    pub suggestions: Vec<String>,
}

impl From<TitError> for ErrorResponse {
    fn from(err: TitError) -> Self {
        match &err {
            TitError::RateLimitExceeded { reset_at } => Self {
                error: err.to_string(),
                code: "RATE_LIMIT_EXCEEDED".to_string(),
                details: Some(json!({ "reset_at": reset_at })),
                suggestions: vec![
                    format!("Wait until {}", reset_at),
                    "Use cached data with --offline flag".to_string(),
                ],
            },
            TitError::AgentNotAvailable(agent) => Self {
                error: err.to_string(),
                code: "AGENT_NOT_AVAILABLE".to_string(),
                details: Some(json!({ "agent": format!("{:?}", agent) })),
                suggestions: vec![
                    format!("Install {:?} CLI tool", agent),
                    "Configure fallback agents".to_string(),
                ],
            },
            _ => Self {
                error: err.to_string(),
                code: error_code(&err),
                details: None,
                suggestions: vec![],
            },
        }
    }
}

fn error_code(err: &TitError) -> String {
    match err {
        TitError::OrchestratorNotInitialized => "ORCHESTRATOR_NOT_INITIALIZED",
        TitError::MaxConcurrencyReached(_) => "MAX_CONCURRENCY_REACHED",
        TitError::AgentNotAvailable(_) => "AGENT_NOT_AVAILABLE",
        TitError::AgentExecutionFailed(_) => "AGENT_EXECUTION_FAILED",
        TitError::AgentTimeout(_) => "AGENT_TIMEOUT",
        TitError::TokenBudgetExceeded { .. } => "TOKEN_BUDGET_EXCEEDED",
        TitError::GitHubApiError { .. } => "GITHUB_API_ERROR",
        TitError::RateLimitExceeded { .. } => "RATE_LIMIT_EXCEEDED",
        TitError::ResolutionFailed { .. } => "RESOLUTION_FAILED",
        TitError::DatabaseError(_) => "DATABASE_ERROR",
        TitError::ConfigError(_) => "CONFIG_ERROR",
        _ => "UNKNOWN_ERROR",
    }.to_string()
}
```
