# TIT Domain Model

## Core Entities

This document defines the domain entities, their relationships, and state machines that drive TIT's behavior.

---

## Entity Overview

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           DOMAIN MODEL                                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                        AGGREGATE ROOTS                                │  │
│  │                                                                       │  │
│  │  ┌─────────┐   contains   ┌─────────┐   derives   ┌─────────┐       │  │
│  │  │ Feature │─────────────►│  Issue  │────────────►│  Task   │       │  │
│  │  └─────────┘              └─────────┘             └─────────┘       │  │
│  │       │                        │                       │             │  │
│  │       │                        │                       │             │  │
│  │       │                        ▼                       ▼             │  │
│  │       │                   ┌─────────┐            ┌──────────┐       │  │
│  │       │                   │   PR    │            │Execution │       │  │
│  │       │                   └─────────┘            └──────────┘       │  │
│  │       │                        │                       │             │  │
│  │       ▼                        ▼                       ▼             │  │
│  │  ┌─────────┐             ┌─────────┐            ┌──────────┐       │  │
│  │  │  Plan   │             │ Review  │            │  Output  │       │  │
│  │  └─────────┘             │ Thread  │            └──────────┘       │  │
│  │                          └─────────┘                               │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                        SUPPORTING ENTITIES                            │  │
│  │                                                                       │  │
│  │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐   │  │
│  │  │ Context │  │ Agent   │  │Conflict │  │Checkpoint│ │ Pattern │   │  │
│  │  └─────────┘  └─────────┘  └─────────┘  └─────────┘  └─────────┘   │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Entity Definitions

### Feature (Aggregate Root)

A Feature groups related Issues into a coherent unit of work. This is the level at which developers think.

```rust
// tit-core/src/domain/feature.rs

/// A Feature aggregates related Issues into a semantic unit.
/// This is the primary unit of planning and progress tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    /// Unique identifier (UUID v7 for time-ordering)
    pub id: FeatureId,

    /// Human-readable name (e.g., "User Authentication")
    pub name: String,

    /// Detailed description of the feature
    pub description: Option<String>,

    /// Current status
    pub status: FeatureStatus,

    /// Issues that comprise this feature
    pub issue_ids: Vec<IssueId>,

    /// The evolving plan document
    pub plan: Option<Plan>,

    /// PRs created for this feature
    pub pr_numbers: Vec<u64>,

    /// Metadata
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,

    /// Source repository
    pub repo: RepoRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FeatureStatus {
    /// Feature identified but not started
    Backlog,
    /// Planning phase - gathering context, creating plan
    Planning,
    /// Actively being developed
    InProgress,
    /// All tasks complete, pending final review
    Review,
    /// All PRs merged
    Completed,
    /// Explicitly abandoned
    Abandoned,
}
```

**Relationships**:
- Contains 1..N `Issue`
- Has 0..1 `Plan`
- Creates 0..N `PR`

---

### Issue

A GitHub Issue that may or may not be part of a Feature.

```rust
// tit-core/src/domain/issue.rs

/// Represents a GitHub Issue with local enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    /// Local ID (for fast lookups)
    pub id: IssueId,

    /// GitHub issue number
    pub github_number: u64,

    /// Repository reference
    pub repo: RepoRef,

    /// Issue title
    pub title: String,

    /// Issue body (markdown)
    pub body: Option<String>,

    /// Current state on GitHub
    pub state: IssueState,

    /// Labels attached to issue
    pub labels: Vec<Label>,

    /// Assigned users
    pub assignees: Vec<User>,

    /// Milestone if any
    pub milestone: Option<Milestone>,

    /// Feature this issue belongs to (if clustered)
    pub feature_id: Option<FeatureId>,

    /// Tasks derived from this issue
    pub task_ids: Vec<TaskId>,

    /// Cache metadata
    pub etag: Option<String>,
    pub fetched_at: DateTime<Utc>,

    /// GitHub timestamps
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueState {
    Open,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Label {
    pub name: String,
    pub color: String,
    pub description: Option<String>,
}
```

**Relationships**:
- Belongs to 0..1 `Feature`
- Derives 1..N `Task`
- May have associated `PR`

---

### Task

An atomic unit of work that can be assigned to an AI agent.

```rust
// tit-core/src/domain/task.rs

/// An atomic unit of work derived from an Issue.
/// This is what gets assigned to AI agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    /// Unique identifier
    pub id: TaskId,

    /// Source issue
    pub issue_id: IssueId,

    /// Human-readable description of what to do
    pub description: String,

    /// Task type affects routing
    pub task_type: TaskType,

    /// Current status
    pub status: TaskStatus,

    /// Complexity score (1-10)
    pub complexity: u8,

    /// Files expected to be touched
    pub expected_files: Vec<String>,

    /// Dependencies - tasks that must complete first
    pub depends_on: Vec<TaskId>,

    /// Which agent is/was assigned
    pub assigned_agent: Option<AgentId>,

    /// Execution history
    pub executions: Vec<ExecutionId>,

    /// Retry count
    pub retry_count: u32,

    /// Max retries before abandoning
    pub max_retries: u32,

    /// Timestamps
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskType {
    /// Bug fix - well-defined, localized
    BugFix,
    /// New feature implementation
    Feature,
    /// Code refactoring
    Refactor,
    /// Documentation updates
    Documentation,
    /// Test additions
    Testing,
    /// Infrastructure/tooling
    Infra,
    /// Review/analysis only
    Analysis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    /// Not yet started
    Pending,
    /// Waiting for dependencies
    Blocked,
    /// Currently being executed
    Running,
    /// Successfully completed
    Completed,
    /// Failed but can retry
    Failed,
    /// Waiting for retry after failure
    Retrying,
    /// Exceeded max retries
    Abandoned,
    /// Cancelled by user
    Cancelled,
}
```

**Relationships**:
- Derived from 1 `Issue`
- May depend on 0..N other `Task`
- Has 0..N `Execution`
- Assigned to 0..1 `Agent`

---

### Execution

A single attempt at completing a Task.

```rust
// tit-core/src/domain/execution.rs

/// Represents a single execution attempt of a Task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execution {
    /// Unique identifier
    pub id: ExecutionId,

    /// Task being executed
    pub task_id: TaskId,

    /// Agent that performed execution
    pub agent_id: AgentId,

    /// Current status
    pub status: ExecutionStatus,

    /// Context sent to agent (hash for reference)
    pub context_hash: String,

    /// Token usage
    pub tokens_input: Option<u64>,
    pub tokens_output: Option<u64>,

    /// Cost estimate in USD
    pub cost_usd: Option<f64>,

    /// Output from agent
    pub output: Option<ExecutionOutput>,

    /// Error if failed
    pub error: Option<ExecutionError>,

    /// Files modified
    pub files_modified: Vec<String>,

    /// Commit SHA if changes were committed
    pub commit_sha: Option<String>,

    /// Timing
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionStatus {
    /// Starting up
    Initializing,
    /// Agent is working
    Running,
    /// Agent finished successfully
    Succeeded,
    /// Agent finished with errors
    Failed,
    /// Timed out
    TimedOut,
    /// Killed by user
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionOutput {
    /// Raw stdout from agent
    pub stdout: String,

    /// Raw stderr from agent
    pub stderr: String,

    /// Parsed structured output (if JSON)
    pub structured: Option<serde_json::Value>,

    /// Exit code
    pub exit_code: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionError {
    /// Error category
    pub kind: ExecutionErrorKind,

    /// Human-readable message
    pub message: String,

    /// Stack trace or additional context
    pub details: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionErrorKind {
    /// Agent process failed to start
    SpawnFailed,
    /// Agent returned non-zero exit
    NonZeroExit,
    /// Agent exceeded timeout
    Timeout,
    /// Agent was killed
    Killed,
    /// Output parsing failed
    ParseError,
    /// Changes couldn't be applied
    ApplyFailed,
    /// Conflict detected
    Conflict,
}
```

**Relationships**:
- Belongs to 1 `Task`
- Performed by 1 `Agent`
- Produces 0..1 `Output`

---

### Plan

An evolving document that describes how to implement a Feature.

```rust
// tit-core/src/domain/plan.rs

/// A versioned plan document for implementing a Feature.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    /// Unique identifier
    pub id: PlanId,

    /// Feature this plan belongs to
    pub feature_id: FeatureId,

    /// Current version number
    pub version: u32,

    /// Plan content (markdown)
    pub content: String,

    /// Structured breakdown
    pub sections: Vec<PlanSection>,

    /// Who created/updated this version
    pub author: PlanAuthor,

    /// Approval status
    pub approval_status: ApprovalStatus,

    /// Timestamps
    pub created_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanSection {
    /// Section title
    pub title: String,

    /// Section content
    pub content: String,

    /// Tasks derived from this section
    pub task_ids: Vec<TaskId>,

    /// Estimated complexity
    pub complexity: Complexity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlanAuthor {
    Human { user: String },
    Agent { agent_id: AgentId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalStatus {
    Draft,
    PendingReview,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Complexity {
    Trivial,  // < 1 hour
    Small,    // 1-4 hours
    Medium,   // 1-2 days
    Large,    // 3-5 days
    Epic,     // > 1 week, should be split
}
```

---

### Context

The information package sent to an AI agent for a task.

```rust
// tit-core/src/domain/context.rs

/// Context package prepared for an AI agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    /// Unique hash of this context
    pub hash: String,

    /// Task this context is for
    pub task_id: TaskId,

    /// Token budget for this context
    pub token_budget: u64,

    /// Actual token count after compression
    pub token_count: u64,

    /// Files included with their content
    pub files: Vec<ContextFile>,

    /// Issue/PR context
    pub issue_context: IssueContext,

    /// Related review threads
    pub review_threads: Vec<ReviewThreadContext>,

    /// Historical patterns relevant to this task
    pub patterns: Vec<PatternContext>,

    /// Instructions/prompt additions
    pub instructions: String,

    /// Compression format used
    pub format: ContextFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextFile {
    /// File path relative to repo root
    pub path: String,

    /// Full content or excerpt
    pub content: String,

    /// Whether this is full file or excerpt
    pub is_excerpt: bool,

    /// Lines included (if excerpt)
    pub line_range: Option<(u32, u32)>,

    /// Relevance score (0.0 - 1.0)
    pub relevance: f64,

    /// Why this file was included
    pub reason: InclusionReason,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum InclusionReason {
    DirectlyModified,
    ReferencedInIssue,
    CoChangeHistory,
    ImportedBy,
    ImportsFrom,
    TestFor,
    TestedBy,
    SameDirectory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContextFormat {
    /// Raw text/JSON
    Raw,
    /// TOON compressed
    Toon,
    /// Function signatures only
    SignaturesOnly,
}
```

---

### Agent

An AI assistant that can execute tasks.

```rust
// tit-core/src/domain/agent.rs

/// Configuration for an AI agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    /// Unique identifier
    pub id: AgentId,

    /// Display name
    pub name: String,

    /// CLI command to invoke
    pub command: String,

    /// Default arguments
    pub args: Vec<String>,

    /// Tier (affects routing priority)
    pub tier: AgentTier,

    /// Strengths this agent excels at
    pub strengths: Vec<TaskType>,

    /// Maximum concurrent instances
    pub max_concurrent: u32,

    /// Timeout in seconds
    pub timeout_secs: u64,

    /// Whether agent is currently healthy
    pub health_status: HealthStatus,

    /// Last health check timestamp
    pub last_health_check: Option<DateTime<Utc>>,

    /// Cost tracking
    pub cost_per_1k_input_tokens: Option<f64>,
    pub cost_per_1k_output_tokens: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentTier {
    /// First choice for matching tasks
    Primary,
    /// Used if primary fails/unavailable
    Fallback,
    /// Only used when explicitly requested
    Manual,
    /// Interactive mode only
    Interactive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    /// Agent is available
    Healthy,
    /// Agent is not installed or not in PATH
    NotFound,
    /// Agent failed authentication
    AuthFailed,
    /// Agent is responding slowly
    Degraded,
    /// Agent is not responding
    Unavailable,
}
```

---

### Conflict

A detected conflict that needs resolution.

```rust
// tit-core/src/domain/conflict.rs

/// A conflict detected during execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    /// Unique identifier
    pub id: ConflictId,

    /// Task that encountered conflict
    pub task_id: TaskId,

    /// Type of conflict
    pub conflict_type: ConflictType,

    /// Files involved
    pub files: Vec<String>,

    /// Human-readable description
    pub description: String,

    /// Suggested resolutions
    pub suggested_resolutions: Vec<Resolution>,

    /// How it was resolved (if resolved)
    pub resolution: Option<Resolution>,

    /// Timestamps
    pub detected_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictType {
    /// Git merge conflict
    MergeConflict {
        base_sha: String,
        ours_sha: String,
        theirs_sha: String,
    },

    /// HEAD SHA doesn't match expected
    HeadDrift {
        expected_sha: String,
        actual_sha: String,
    },

    /// Semantic conflict (code compiles but behavior changed)
    SemanticConflict {
        affected_functions: Vec<String>,
        test_failures: Vec<String>,
    },

    /// File was modified by another task
    ConcurrentModification {
        other_task_id: TaskId,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resolution {
    /// Resolution strategy
    pub strategy: ResolutionStrategy,

    /// Description of what this resolution does
    pub description: String,

    /// Commands to execute (if automated)
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionStrategy {
    /// Abort and rollback
    Abort,
    /// Take our changes
    KeepOurs,
    /// Take their changes
    KeepTheirs,
    /// Merge manually
    ManualMerge,
    /// Re-run with updated context
    Rerun,
    /// Escalate to human
    Escalate,
}
```

---

### ReviewThread

A GitHub review thread with comments.

```rust
// tit-core/src/domain/review.rs

/// A review thread on a PR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewThread {
    /// GitHub thread ID
    pub id: String,

    /// PR this thread belongs to
    pub pr_number: u64,

    /// Repository
    pub repo: RepoRef,

    /// File path being reviewed
    pub path: String,

    /// Line number (may be outdated)
    pub line: Option<u32>,

    /// Whether the thread is outdated
    pub is_outdated: bool,

    /// Whether the thread is resolved
    pub is_resolved: bool,

    /// Comments in the thread
    pub comments: Vec<ReviewComment>,

    /// Classified action needed
    pub next_action: Option<NextAction>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewComment {
    /// Comment ID
    pub id: String,

    /// Author
    pub author: User,

    /// Comment body
    pub body: String,

    /// Whether this is a suggestion
    pub suggestion: Option<Suggestion>,

    /// Timestamp
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    /// The suggested code change
    pub code: String,

    /// Whether suggestion has been applied
    pub applied: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NextAction {
    /// Author needs to respond
    AuthorReply,
    /// Author needs to change code
    CodeChange,
    /// Reviewer needs to follow up
    ReviewerFollowup,
    /// Ready to resolve
    ReadyToResolve,
    /// Needs discussion
    NeedsDiscussion,
}
```

---

### Pattern

A detected cross-PR pattern.

```rust
// tit-core/src/domain/pattern.rs

/// A pattern detected across PRs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    /// Unique identifier
    pub id: PatternId,

    /// Pattern type
    pub pattern_type: PatternType,

    /// Human-readable description
    pub description: String,

    /// Files/paths involved
    pub paths: Vec<String>,

    /// Confidence score (0.0 - 1.0)
    pub confidence: f64,

    /// Evidence (links to PRs, comments, etc.)
    pub evidence: Vec<PatternEvidence>,

    /// When this pattern was first detected
    pub first_detected: DateTime<Utc>,

    /// Last time pattern was confirmed
    pub last_confirmed: DateTime<Utc>,

    /// Number of occurrences
    pub occurrence_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PatternType {
    /// File that changes frequently
    Hotspot {
        pr_count_30d: u32,
        avg_review_threads: f64,
    },

    /// CI flakiness pattern
    CiFlake {
        check_name: String,
        failure_rate: f64,
        rerun_success_rate: f64,
    },

    /// Reviewer pet peeve
    ReviewerPetPeeve {
        reviewer: String,
        theme: String,
        example_comments: Vec<String>,
    },

    /// Co-change pattern (files that change together)
    CoChange {
        file_a: String,
        file_b: String,
        co_occurrence_rate: f64,
    },

    /// Common review feedback theme
    ReviewTheme {
        theme: String,
        keywords: Vec<String>,
        occurrence_rate: f64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternEvidence {
    /// Type of evidence
    pub evidence_type: EvidenceType,

    /// Link to source
    pub url: String,

    /// Excerpt or summary
    pub excerpt: String,

    /// When this evidence was collected
    pub collected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EvidenceType {
    PullRequest,
    ReviewComment,
    CheckRun,
    Commit,
}
```

---

## State Machines

### Execution State Machine

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                       EXECUTION STATE MACHINE                                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│                          ┌──────────────┐                                   │
│                          │ INITIALIZING │                                   │
│                          └──────┬───────┘                                   │
│                                 │                                           │
│                    spawn_process()                                          │
│                                 │                                           │
│                                 ▼                                           │
│                          ┌──────────────┐                                   │
│            ┌────────────►│   RUNNING    │◄────────────┐                    │
│            │             └──────┬───────┘             │                    │
│            │                    │                     │                    │
│            │         ┌──────────┼──────────┐         │                    │
│            │         │          │          │         │                    │
│            │  success()   timeout()   error()        │                    │
│            │         │          │          │         │                    │
│            │         ▼          ▼          ▼         │                    │
│            │    ┌────────┐ ┌────────┐ ┌────────┐    │                    │
│            │    │SUCCEEDED│ │TIMEDOUT│ │ FAILED │    │                    │
│            │    └────────┘ └────┬───┘ └────┬───┘    │                    │
│            │                    │          │         │                    │
│            │                    ▼          ▼         │                    │
│            │              ┌──────────────────┐       │                    │
│            │              │  Can Retry?      │       │                    │
│            │              │  (retries < max) │       │                    │
│            │              └────────┬─────────┘       │                    │
│            │                       │                 │                    │
│            │           ┌───────────┴───────────┐     │                    │
│            │           │                       │     │                    │
│            │         YES                      NO     │                    │
│            │           │                       │     │                    │
│            │           ▼                       ▼     │                    │
│            │     ┌──────────┐          ┌──────────┐  │                    │
│            └─────│ RETRYING │          │ ABANDONED│  │                    │
│                  └──────────┘          └──────────┘  │                    │
│                                                      │                    │
│                         cancel()                     │                    │
│                              │                       │                    │
│                              ▼                       │                    │
│                        ┌──────────┐                  │                    │
│                        │CANCELLED │◄─────────────────┘                    │
│                        └──────────┘   (from RUNNING)                      │
│                                                                             │
│  Transitions:                                                               │
│  - spawn_process() : INITIALIZING → RUNNING                                │
│  - success()       : RUNNING → SUCCEEDED                                   │
│  - timeout()       : RUNNING → TIMEDOUT                                    │
│  - error()         : RUNNING → FAILED                                      │
│  - retry()         : TIMEDOUT/FAILED → RETRYING → RUNNING                  │
│  - abandon()       : TIMEDOUT/FAILED → ABANDONED                           │
│  - cancel()        : RUNNING → CANCELLED                                   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Task State Machine

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          TASK STATE MACHINE                                  │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│                          ┌─────────┐                                        │
│                          │ PENDING │                                        │
│                          └────┬────┘                                        │
│                               │                                             │
│              ┌────────────────┼────────────────┐                            │
│              │                │                │                            │
│     has_dependencies()  no_dependencies()  user_cancel()                   │
│              │                │                │                            │
│              ▼                ▼                ▼                            │
│         ┌─────────┐     ┌─────────┐     ┌──────────┐                       │
│         │ BLOCKED │     │ RUNNING │     │CANCELLED │                       │
│         └────┬────┘     └────┬────┘     └──────────┘                       │
│              │               │                                              │
│    deps_complete()           │                                              │
│              │    ┌──────────┼──────────┐                                  │
│              │    │          │          │                                  │
│              └───►│   exec_success()  exec_fail()                          │
│                   │          │          │                                  │
│                   │          ▼          ▼                                  │
│                   │    ┌──────────┐ ┌────────┐                             │
│                   │    │COMPLETED │ │ FAILED │                             │
│                   │    └──────────┘ └────┬───┘                             │
│                   │                      │                                  │
│                   │            ┌─────────┴─────────┐                       │
│                   │            │                   │                       │
│                   │      can_retry()         max_retries()                 │
│                   │            │                   │                       │
│                   │            ▼                   ▼                       │
│                   │      ┌──────────┐       ┌──────────┐                   │
│                   └──────│ RETRYING │       │ABANDONED │                   │
│                          └──────────┘       └──────────┘                   │
│                                                                             │
│  Guards:                                                                    │
│  - has_dependencies() : depends_on.iter().any(|t| !t.is_complete())       │
│  - can_retry()        : retry_count < max_retries                         │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Feature State Machine

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         FEATURE STATE MACHINE                                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│         ┌─────────┐                                                         │
│         │ BACKLOG │                                                         │
│         └────┬────┘                                                         │
│              │                                                              │
│        start_planning()                                                     │
│              │                                                              │
│              ▼                                                              │
│         ┌──────────┐                                                        │
│         │ PLANNING │◄────────────────────┐                                 │
│         └────┬─────┘                     │                                 │
│              │                           │                                 │
│        plan_approved()             needs_replan()                          │
│              │                           │                                 │
│              ▼                           │                                 │
│       ┌────────────┐                     │                                 │
│       │ INPROGRESS │─────────────────────┤                                 │
│       └─────┬──────┘                     │                                 │
│             │                            │                                 │
│    all_tasks_complete()                  │                                 │
│             │                            │                                 │
│             ▼                            │                                 │
│         ┌────────┐                       │                                 │
│         │ REVIEW │───────────────────────┘                                 │
│         └───┬────┘       (review_rejected)                                 │
│             │                                                               │
│      all_prs_merged()                                                      │
│             │                                                               │
│             ▼                                                               │
│       ┌───────────┐                                                         │
│       │ COMPLETED │                                                         │
│       └───────────┘                                                         │
│                                                                             │
│                                                                             │
│  Any State ────── abandon() ──────► ┌───────────┐                          │
│                                     │ ABANDONED │                          │
│                                     └───────────┘                          │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Entity Relationships (ERD)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         ENTITY RELATIONSHIPS                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────┐                                                                │
│  │ Feature │                                                                │
│  └────┬────┘                                                                │
│       │                                                                     │
│       │ 1:N                                                                 │
│       ▼                                                                     │
│  ┌─────────┐         1:1          ┌─────────┐                              │
│  │  Issue  │─────────────────────►│   PR    │                              │
│  └────┬────┘                      └────┬────┘                              │
│       │                                │                                    │
│       │ 1:N                            │ 1:N                                │
│       ▼                                ▼                                    │
│  ┌─────────┐                      ┌──────────┐                             │
│  │  Task   │                      │ Review   │                             │
│  └────┬────┘                      │ Thread   │                             │
│       │                           └──────────┘                             │
│       │ 1:N                                                                 │
│       ▼                                                                     │
│  ┌───────────┐       N:1       ┌─────────┐                                 │
│  │ Execution │────────────────►│  Agent  │                                 │
│  └───────────┘                 └─────────┘                                 │
│                                                                             │
│                                                                             │
│  ┌───────────┐                                                              │
│  │  Context  │─────── prepared_for ────────► Task                          │
│  └───────────┘                                                              │
│                                                                             │
│  ┌───────────┐                                                              │
│  │  Conflict │─────── encountered_by ──────► Task                          │
│  └───────────┘                                                              │
│                                                                             │
│  ┌───────────┐                                                              │
│  │  Pattern  │─────── affects ─────────────► Files/Paths                   │
│  └───────────┘                                                              │
│                                                                             │
│  ┌─────────┐                                                                │
│  │  Plan   │─────── belongs_to ────────────► Feature                       │
│  └─────────┘                                                                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Invariants

These invariants must always hold:

1. **Task Dependencies are Acyclic**: No task can transitively depend on itself
2. **Execution Belongs to Task**: Every Execution references exactly one Task
3. **Feature Contains Issues**: A Feature with status != Backlog has at least one Issue
4. **Plan Versioning**: Plan versions are monotonically increasing
5. **Context Hash Uniqueness**: No two Contexts have the same hash with different content
6. **Checkpoint Consistency**: Checkpoint state matches database state at checkpoint time
7. **Single Running Execution**: A Task has at most one Execution with status=Running
8. **Agent Concurrency**: Number of Running Executions per Agent <= max_concurrent

---

## Value Objects

```rust
// tit-core/src/domain/value_objects.rs

/// Newtype wrappers for type-safe IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FeatureId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IssueId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExecutionId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlanId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConflictId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PatternId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AgentId(pub String);

/// Repository reference
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RepoRef {
    pub owner: String,
    pub name: String,
}

impl RepoRef {
    pub fn full_name(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }
}

/// User reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub login: String,
    pub id: i64,
    pub avatar_url: Option<String>,
}

/// Milestone reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub number: u64,
    pub title: String,
    pub due_on: Option<DateTime<Utc>>,
}
```
