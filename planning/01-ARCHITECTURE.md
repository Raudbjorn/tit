# TIT Architecture

## System Architecture

TIT follows an **event-driven, layered architecture** with clear separation between presentation, orchestration, and infrastructure concerns.

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                              TIT SYSTEM ARCHITECTURE                            │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  ┌─────────────────────────────────────────────────────────────────────────┐   │
│  │                         PRESENTATION LAYER                               │   │
│  │  ┌─────────────┐   ┌─────────────┐   ┌─────────────┐                    │   │
│  │  │   CLI       │   │    TUI      │   │   Daemon    │                    │   │
│  │  │  tit-cli    │   │   tit-tui   │   │ (future)    │                    │   │
│  │  │  (one-shot) │   │(interactive)│   │ (webhooks)  │                    │   │
│  │  └──────┬──────┘   └──────┬──────┘   └──────┬──────┘                    │   │
│  │         │                 │                 │                            │   │
│  └─────────┼─────────────────┼─────────────────┼────────────────────────────┘   │
│            │                 │                 │                                │
│            └────────────┬────┴─────────────────┘                                │
│                         │                                                       │
│                         ▼                                                       │
│  ┌─────────────────────────────────────────────────────────────────────────┐   │
│  │                        ORCHESTRATION LAYER                               │   │
│  │                          (tit-core)                                      │   │
│  │  ┌──────────────────────────────────────────────────────────────────┐   │   │
│  │  │                    CORE ORCHESTRATOR                              │   │   │
│  │  │  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐  │   │   │
│  │  │  │ Task DAG   │  │ Scheduler  │  │   State    │  │  Event     │  │   │   │
│  │  │  │ Builder    │  │            │  │  Machine   │  │  Emitter   │  │   │   │
│  │  │  └────────────┘  └────────────┘  └────────────┘  └────────────┘  │   │   │
│  │  └──────────────────────────────────────────────────────────────────┘   │   │
│  │                                                                          │   │
│  │  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐             │   │
│  │  │ Feature        │  │ Context        │  │ Conflict       │             │   │
│  │  │ Aggregator     │  │ Manager        │  │ Resolver       │             │   │
│  │  └────────────────┘  └────────────────┘  └────────────────┘             │   │
│  │                                                                          │   │
│  └──────────────────────────────────────────────────────────────────────────┘   │
│                                                                                 │
│                         │              │              │                         │
│            ┌────────────┘              │              └────────────┐            │
│            ▼                           ▼                          ▼            │
│  ┌─────────────────────────────────────────────────────────────────────────┐   │
│  │                        INFRASTRUCTURE LAYER                              │   │
│  │                                                                          │   │
│  │  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐             │   │
│  │  │ GitHub Client  │  │   AI Router    │  │ Local Cache    │             │   │
│  │  │ (tit-github)   │  │  (tit-agents)  │  │   (SQLite)     │             │   │
│  │  │                │  │                │  │                │             │   │
│  │  │ - octocrab     │  │ - Process Mgr  │  │ - sqlx         │             │   │
│  │  │ - graphql      │  │ - Output Parse │  │ - migrations   │             │   │
│  │  │ - rate limit   │  │ - Health Check │  │ - queries      │             │   │
│  │  │ - pagination   │  │ - Fallback     │  │                │             │   │
│  │  └───────┬────────┘  └───────┬────────┘  └───────┬────────┘             │   │
│  │          │                   │                   │                       │   │
│  └──────────┼───────────────────┼───────────────────┼───────────────────────┘   │
│             │                   │                   │                           │
│             ▼                   ▼                   ▼                           │
│  ┌──────────────────┐  ┌────────────────────┐  ┌──────────────┐                │
│  │   GitHub API     │  │    AI CLI Tools    │  │  Filesystem  │                │
│  │   (REST/GraphQL) │  │                    │  │  (~/.tit/)   │                │
│  │                  │  │  ┌──────┐ ┌──────┐ │  │              │                │
│  │                  │  │  │claude│ │gemini│ │  │              │                │
│  │                  │  │  └──────┘ └──────┘ │  │              │                │
│  └──────────────────┘  └────────────────────┘  └──────────────┘                │
│                                                                                 │
└─────────────────────────────────────────────────────────────────────────────────┘
```

---

## Layer Responsibilities

### Presentation Layer

| Component | Responsibility | Key Traits |
|-----------|---------------|------------|
| **CLI** (`tit-cli`) | One-shot commands, scripting integration | Stateless, returns exit codes |
| **TUI** (`tit-tui`) | Interactive monitoring, keyboard navigation | Stateful, event loop |
| **Daemon** (future) | Webhook receiver, background monitoring | Long-running, queue-based |

### Orchestration Layer

| Component | Responsibility | Key Traits |
|-----------|---------------|------------|
| **Core Orchestrator** | Task DAG execution, state transitions | Event-driven, crash-recoverable |
| **Feature Aggregator** | Issue→Feature clustering | ML-assisted, configurable |
| **Context Manager** | Token budgeting, TOON compression | tree-sitter integration |
| **Conflict Resolver** | Merge/semantic conflict detection | Git worktree aware |

### Infrastructure Layer

| Component | Responsibility | Key Traits |
|-----------|---------------|------------|
| **GitHub Client** | API calls, caching, rate limiting | Hybrid REST+GraphQL |
| **AI Router** | Agent selection, subprocess management | Health-checked, load-balanced |
| **Local Cache** | Persistent storage, event lake | SQLite, ETag-aware |

---

## Component Architecture

### Core Orchestrator

The brain of TIT. Manages task lifecycle from creation to completion.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                           CORE ORCHESTRATOR                                   │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  Input Events                        Output Events                           │
│  ────────────                        ─────────────                           │
│  - NewIssue                          - TaskCreated                           │
│  - PRUpdated                         - TaskScheduled                         │
│  - CommentAdded                      - ExecutionStarted                      │
│  - CheckCompleted                    - ExecutionCompleted                    │
│  - UserIntervention                  - ConflictDetected                      │
│                                      - CheckpointSaved                       │
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │                          STATE MACHINE                                │   │
│  │                                                                       │   │
│  │   ┌─────────┐     ┌─────────┐     ┌─────────┐     ┌─────────┐       │   │
│  │   │  IDLE   │────►│PLANNING │────►│EXECUTING│────►│REVIEWING│       │   │
│  │   └────┬────┘     └────┬────┘     └────┬────┘     └────┬────┘       │   │
│  │        │               │               │               │             │   │
│  │        │               │               │               │             │   │
│  │        ▼               ▼               ▼               ▼             │   │
│  │   ┌─────────┐     ┌─────────┐     ┌─────────┐     ┌─────────┐       │   │
│  │   │ PAUSED  │     │ BLOCKED │     │ FAILED  │     │COMPLETED│       │   │
│  │   └─────────┘     └─────────┘     └─────────┘     └─────────┘       │   │
│  │                                                                       │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │  Task DAG    │  │  Scheduler   │  │  Checkpoint  │  │    Event     │    │
│  │  Builder     │  │              │  │   Manager    │  │   Bus        │    │
│  │              │  │ - Concurrency│  │              │  │              │    │
│  │ - Dependency │  │ - Priority   │  │ - Save state │  │ - Broadcast  │    │
│  │   analysis   │  │ - Load       │  │ - Restore    │  │ - Subscribe  │    │
│  │ - Topological│  │   balancing  │  │ - Cleanup    │  │ - Filter     │    │
│  │   sort       │  │              │  │              │  │              │    │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘    │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
```

### AI Router

Manages AI CLI tool invocations as subprocesses.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                              AI ROUTER                                        │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │                         AGENT REGISTRY                                │   │
│  │                                                                       │   │
│  │  agents.toml:                                                         │   │
│  │  ┌────────────────────────────────────────────────────────────────┐  │   │
│  │  │ [[agents]]                                                      │  │   │
│  │  │ id = "claude-code"                                              │  │   │
│  │  │ command = "claude"                                              │  │   │
│  │  │ args = ["--print", "--output-format", "json"]                   │  │   │
│  │  │ tier = "primary"                                                │  │   │
│  │  │ timeout_seconds = 300                                           │  │   │
│  │  │ max_concurrent = 2                                              │  │   │
│  │  │ strengths = ["complex-reasoning", "multi-file-refactor"]        │  │   │
│  │  │                                                                  │  │   │
│  │  │ [[agents]]                                                      │  │   │
│  │  │ id = "gemini-cli"                                               │  │   │
│  │  │ command = "gemini"                                              │  │   │
│  │  │ tier = "fallback"                                               │  │   │
│  │  │ timeout_seconds = 180                                           │  │   │
│  │  │ max_concurrent = 3                                              │  │   │
│  │  │ strengths = ["fast-iteration", "docs", "simple-features"]       │  │   │
│  │  └────────────────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ┌────────────┐   ┌────────────┐   ┌────────────┐   ┌────────────┐          │
│  │ Task       │   │ Agent      │   │ Process    │   │ Output     │          │
│  │ Scorer     │   │ Selector   │   │ Manager    │   │ Parser     │          │
│  │            │   │            │   │            │   │            │          │
│  │ - LOC      │   │ - Match    │   │ - Spawn    │   │ - JSON     │          │
│  │ - Files    │   │   strengths│   │ - Stream   │   │ - Diff     │          │
│  │ - Type     │   │ - Load     │   │ - Timeout  │   │ - Error    │          │
│  │ - History  │   │   balance  │   │ - Signal   │   │            │          │
│  │ - CODEOWNER│   │ - Fallback │   │ - Kill     │   │            │          │
│  └────────────┘   └────────────┘   └────────────┘   └────────────┘          │
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │                      SUBPROCESS LIFECYCLE                             │   │
│  │                                                                       │   │
│  │   1. Write context to temp file (TOON format)                        │   │
│  │   2. Spawn CLI tool with args                                        │   │
│  │   3. Write prompt to stdin                                           │   │
│  │   4. Stream stdout/stderr to TUI via channels                        │   │
│  │   5. Wait for exit or timeout                                        │   │
│  │   6. Parse output (JSON/text)                                        │   │
│  │   7. Apply changes to repository                                     │   │
│  │   8. Clean up temp files                                             │   │
│  │                                                                       │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
```

### GitHub Client

Hybrid REST + GraphQL client with intelligent caching.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                            GITHUB CLIENT                                      │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │                        REQUEST PIPELINE                               │   │
│  │                                                                       │   │
│  │   Request ──► ETag Check ──► Rate Limiter ──► API Call ──► Response  │   │
│  │                   │              │                           │        │   │
│  │                   ▼              ▼                           ▼        │   │
│  │               Cache Hit?     Throttle?                   Store ETag   │   │
│  │               (304 Not       (wait)                      Update Cache │   │
│  │                Modified)                                              │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  API Selection:                                                              │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ REST preferred for:           │ GraphQL preferred for:                 │ │
│  │ - Draft status                │ - Review thread trees                  │ │
│  │ - Check-run logs              │ - Complex nested queries               │ │
│  │ - Simple CRUD                 │ - Batch operations                     │ │
│  │ - File content                │ - Timeline traversal                   │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│                                                                              │
│  ┌────────────┐   ┌────────────┐   ┌────────────┐   ┌────────────┐          │
│  │ Rate       │   │ Paginator  │   │ ETag       │   │ Normalizer │          │
│  │ Limiter    │   │            │   │ Cache      │   │            │          │
│  │            │   │            │   │            │   │            │          │
│  │ - Primary  │   │ - REST     │   │ - Memory   │   │ - PR       │          │
│  │   (5k/hr)  │   │ - GraphQL  │   │ - SQLite   │   │ - Issue    │          │
│  │ - Secondary│   │ - Auto-    │   │ - TTL      │   │ - Comment  │          │
│  │   (burst)  │   │   continue │   │            │   │ - Review   │          │
│  │ - governor │   │ - Cost     │   │            │   │            │          │
│  │   crate    │   │   tracking │   │            │   │            │          │
│  └────────────┘   └────────────┘   └────────────┘   └────────────┘          │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## Data Flow

### Task Execution Flow

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          TASK EXECUTION FLOW                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  1. TRIGGER                                                                 │
│  ───────────                                                                │
│  User: "tit run issue-123"                                                  │
│              │                                                              │
│              ▼                                                              │
│  2. FETCH & NORMALIZE                                                       │
│  ────────────────────                                                       │
│  ┌─────────────────┐     ┌─────────────────┐                               │
│  │ GitHub API      │────►│ Normalize to    │                               │
│  │ (issues, PRs,   │     │ Internal Model  │                               │
│  │  comments)      │     │ (Issue, Task)   │                               │
│  └─────────────────┘     └────────┬────────┘                               │
│                                   │                                         │
│              ┌────────────────────┘                                         │
│              ▼                                                              │
│  3. BUILD CONTEXT                                                           │
│  ────────────────                                                           │
│  ┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐       │
│  │ Fetch Related   │────►│ Semantic Prune  │────►│ TOON Encode     │       │
│  │ Files (gix)     │     │ (tree-sitter)   │     │ (compress)      │       │
│  └─────────────────┘     └─────────────────┘     └────────┬────────┘       │
│                                                            │                │
│              ┌─────────────────────────────────────────────┘                │
│              ▼                                                              │
│  4. SECRET SCAN                                                             │
│  ──────────────                                                             │
│  ┌─────────────────┐                                                        │
│  │ Scan for secrets│ ──► BLOCK if found                                    │
│  │ (regex patterns)│                                                        │
│  └────────┬────────┘                                                        │
│           │                                                                 │
│           ▼                                                                 │
│  5. SELECT AGENT                                                            │
│  ───────────────                                                            │
│  ┌─────────────────┐     ┌─────────────────┐                               │
│  │ Score Task      │────►│ Select Best     │                               │
│  │ (LOC, type,     │     │ Agent (Claude,  │                               │
│  │  complexity)    │     │  Gemini, ...)   │                               │
│  └─────────────────┘     └────────┬────────┘                               │
│                                   │                                         │
│              ┌────────────────────┘                                         │
│              ▼                                                              │
│  6. SPAWN SUBPROCESS                                                        │
│  ───────────────────                                                        │
│  ┌─────────────────┐                                                        │
│  │ tokio::process  │                                                        │
│  │ ::Command       │                                                        │
│  │                 │                                                        │
│  │ - Write context │                                                        │
│  │   to temp file  │                                                        │
│  │ - Spawn CLI     │                                                        │
│  │ - Pipe stdin    │                                                        │
│  └────────┬────────┘                                                        │
│           │                                                                 │
│           ▼                                                                 │
│  7. STREAM OUTPUT                                                           │
│  ────────────────                                                           │
│  ┌─────────────────┐     ┌─────────────────┐                               │
│  │ BufReader on    │────►│ mpsc::channel   │────► TUI Display              │
│  │ stdout/stderr   │     │ to UI           │                               │
│  └─────────────────┘     └─────────────────┘                               │
│                                   │                                         │
│              ┌────────────────────┘                                         │
│              ▼                                                              │
│  8. PARSE & APPLY                                                           │
│  ────────────────                                                           │
│  ┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐       │
│  │ Parse JSON      │────►│ Conflict Check  │────►│ Apply to Repo   │       │
│  │ Output          │     │ (HEAD match?)   │     │ (gix commit)    │       │
│  └─────────────────┘     └─────────────────┘     └────────┬────────┘       │
│                                                            │                │
│              ┌─────────────────────────────────────────────┘                │
│              ▼                                                              │
│  9. CHECKPOINT                                                              │
│  ─────────────                                                              │
│  ┌─────────────────┐                                                        │
│  │ Save to SQLite  │                                                        │
│  │ - Execution     │                                                        │
│  │ - Task state    │                                                        │
│  │ - Output hash   │                                                        │
│  └─────────────────┘                                                        │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Event Flow

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              EVENT FLOW                                      │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  External Events                Internal Events                              │
│  ───────────────                ───────────────                              │
│                                                                             │
│  ┌───────────────┐              ┌───────────────┐                           │
│  │ GitHub        │              │ TaskCreated   │──────► Task DAG           │
│  │ - PR updated  │─────────────►│ TaskScheduled │──────► Scheduler          │
│  │ - Comment     │              │ TaskCompleted │──────► State Machine      │
│  │ - Review      │              │ ConflictFound │──────► Conflict Resolver  │
│  │ - Check       │              │ AgentFailed   │──────► Fallback Logic     │
│  └───────────────┘              └───────────────┘                           │
│                                                                             │
│  ┌───────────────┐              ┌───────────────┐                           │
│  │ User          │              │ UserApproved  │──────► Continue Execution │
│  │ - Approve     │─────────────►│ UserRejected  │──────► Rollback           │
│  │ - Reject      │              │ UserPaused    │──────► Save Checkpoint    │
│  │ - Intervene   │              │ UserIntervene │──────► Manual Mode        │
│  └───────────────┘              └───────────────┘                           │
│                                                                             │
│  ┌───────────────┐              ┌───────────────┐                           │
│  │ Timer         │              │ PollTick      │──────► Fetch Updates      │
│  │ - Poll        │─────────────►│ TimeoutTick   │──────► Kill Subprocess    │
│  │ - Timeout     │              │ RetryTick     │──────► Retry Failed       │
│  │ - Retry       │              │               │                           │
│  └───────────────┘              └───────────────┘                           │
│                                                                             │
│                         ┌─────────────────┐                                 │
│                         │    Event Bus    │                                 │
│                         │                 │                                 │
│                         │  mpsc::channel  │                                 │
│                         │  - Broadcast    │                                 │
│                         │  - Subscribe    │                                 │
│                         │  - Filter       │                                 │
│                         └─────────────────┘                                 │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Concurrency Model

TIT uses Tokio for async I/O with careful concurrency management:

```rust
// Main event loop structure
async fn main_loop(
    event_rx: mpsc::Receiver<Event>,
    orchestrator: Arc<Orchestrator>,
    ui_tx: mpsc::Sender<UiUpdate>,
) {
    while let Some(event) = event_rx.recv().await {
        match event {
            Event::TaskReady(task) => {
                // Spawn task execution, respecting concurrency limits
                let permit = orchestrator.concurrency_semaphore.acquire().await?;
                tokio::spawn(async move {
                    let _permit = permit; // Released on drop
                    orchestrator.execute_task(task).await
                });
            }
            Event::AgentOutput(line) => {
                // Forward to UI immediately
                ui_tx.send(UiUpdate::AgentLog(line)).await?;
            }
            Event::Shutdown => break,
        }
    }
}
```

### Concurrency Constraints

| Resource | Limit | Rationale |
|----------|-------|-----------|
| Claude CLI instances | 2 | Memory/CPU intensive |
| Gemini CLI instances | 3 | Lighter weight |
| GitHub API calls | Token bucket (governor) | Avoid secondary rate limits |
| SQLite writes | 1 (via channel) | Avoid SQLITE_BUSY |
| Git operations | 1 per worktree | Avoid corruption |

---

## Error Handling Strategy

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          ERROR HANDLING                                      │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  Error Category        Strategy                   Example                   │
│  ──────────────        ────────                   ───────                   │
│                                                                             │
│  Transient             Retry with backoff         GitHub 5xx, network       │
│  (recoverable)         - max 3 retries            timeout                   │
│                        - exponential backoff                                │
│                                                                             │
│  Rate Limit            Wait + retry               GitHub 403, secondary     │
│  (expected)            - Parse retry-after        limit                     │
│                        - Jitter                                             │
│                                                                             │
│  Agent Failure         Fallback chain             Claude timeout, exit 1    │
│  (recoverable)         - Try next agent                                     │
│                        - Preserve context                                   │
│                                                                             │
│  Conflict              Surface to user            Merge conflict, HEAD      │
│  (needs human)         - Pause execution          drift                     │
│                        - Show resolution options                            │
│                                                                             │
│  Fatal                 Checkpoint + exit          SQLite corrupt,           │
│  (unrecoverable)       - Save state               config invalid            │
│                        - Log error                                          │
│                        - Exit non-zero                                      │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Error Types

```rust
// tit-core/src/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TitError {
    // Transient - retry
    #[error("GitHub API error: {0}")]
    GitHubApi(#[from] octocrab::Error),

    #[error("Network timeout after {0}ms")]
    Timeout(u64),

    // Rate limit - wait + retry
    #[error("Rate limited, retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },

    // Agent failure - fallback
    #[error("Agent {agent_id} failed: {reason}")]
    AgentFailed { agent_id: String, reason: String },

    // Conflict - surface to user
    #[error("Merge conflict in {files:?}")]
    MergeConflict { files: Vec<String> },

    #[error("HEAD SHA mismatch: expected {expected}, got {actual}")]
    HeadDrift { expected: String, actual: String },

    // Fatal - checkpoint + exit
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Configuration error: {0}")]
    Config(String),
}
```

---

## Security Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          SECURITY BOUNDARIES                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────┐                                                        │
│  │  User Secrets   │   NEVER exposed to:                                    │
│  │  (~/.config/    │   - AI agents (stdin/args)                             │
│  │   tit/secrets)  │   - Log files                                          │
│  │                 │   - SQLite cache                                       │
│  └─────────────────┘                                                        │
│                                                                             │
│  ┌─────────────────┐                                                        │
│  │  Secret Scanner │   Runs BEFORE context sent to AI:                      │
│  │                 │   - .env patterns                                      │
│  │                 │   - API key patterns                                   │
│  │                 │   - Private key patterns                               │
│  │                 │   - BLOCKS if found                                    │
│  └─────────────────┘                                                        │
│                                                                             │
│  ┌─────────────────┐                                                        │
│  │  Audit Trail    │   Logs ALL mutations with:                             │
│  │                 │   - WHO (user/agent)                                   │
│  │                 │   - WHAT (action type)                                 │
│  │                 │   - WHEN (timestamp)                                   │
│  │                 │   - WHERE (file/PR)                                    │
│  └─────────────────┘                                                        │
│                                                                             │
│  ┌─────────────────┐                                                        │
│  │  Auth Tokens    │   Per-action capability model:                         │
│  │                 │   - PAT vs fine-grained PAT                            │
│  │                 │   - Check permissions BEFORE action                    │
│  │                 │   - Surface capability gaps in UI                      │
│  └─────────────────┘                                                        │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Deployment Architecture

```
~/.tit/                           # User data directory
├── config.toml                   # User configuration
├── agents.toml                   # Agent registry
├── cache/
│   ├── tit.db                    # SQLite database
│   └── tit.db-shm                # SQLite shared memory
├── logs/
│   ├── tit.log                   # Main log file
│   └── tit.log.1                 # Rotated log
├── checkpoints/
│   └── <execution-id>.json       # Execution checkpoints
└── tmp/
    └── <temp-context-files>      # Cleaned up after use

/usr/local/bin/                   # Installed binaries
├── tit                           # CLI binary
└── tit-tui                       # TUI binary (if separate)
```

---

## Cross-Cutting Concerns

### Observability

```rust
// Every significant operation is instrumented
#[tracing::instrument(skip(context), fields(task_id = %task.id))]
async fn execute_task(task: &Task, context: &Context) -> Result<Execution> {
    tracing::info!("Starting task execution");

    let span = tracing::info_span!("agent_spawn", agent = %agent.id);
    let _guard = span.enter();

    // ... execution logic

    tracing::info!(
        tokens_used = execution.tokens_used,
        duration_ms = elapsed.as_millis(),
        "Task completed"
    );

    Ok(execution)
}
```

### Configuration

```toml
# ~/.tit/config.toml
[general]
log_level = "info"
cache_dir = "~/.tit/cache"

[github]
token_source = "gh"  # Use `gh auth token`
poll_interval_active = "30s"
poll_interval_idle = "5m"

[agents]
default = "claude-code"
fallback_order = ["claude-code", "gemini-cli"]
max_turns_per_line = 3  # Prevent token burn loops

[context]
max_tokens = 100000
compression = "toon"
include_tests = false  # By default, exclude test files

[checkpoints]
enabled = true
auto_save_interval = "5m"
```

---

## Key Design Decisions

| Decision | Choice | Alternatives Considered | Rationale |
|----------|--------|------------------------|-----------|
| AI interaction | CLI subprocess | Direct API | Built-in auth, context persistence, streaming |
| Database | SQLite | PostgreSQL, RocksDB | Zero-config, embedded, sufficient for local |
| Async runtime | Tokio | async-std | Better process spawning, ecosystem |
| TUI framework | ratatui | tui-rs, cursive | Active development, crossterm backend |
| Git operations | gix | git2, Command | Pure Rust, faster, safer |
| Rate limiting | governor | Custom | Production-ready, token bucket |
| Event bus | mpsc channels | crossbeam, tokio::broadcast | Simpler, sufficient throughput |
