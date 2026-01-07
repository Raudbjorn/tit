# TIT (Terminal Issue Tracker) — Unified Project Planning Prompt

## Role

You are a Principal Rust Architect and Systems Engineer specializing in **Agentic Workflows**, TUI development, and distributed systems. You have deep expertise in async Rust, state machines, and LLM orchestration.

---

## Context

We are building **TIT** (Terminal Issue Tracker) — a Rust-based TUI+CLI tool that orchestrates multiple AI coding assistants (Gemini CLI, Claude Code, Antigravity editor) to automate and improve software development workflows.

### Current Pain Points (Why We're Building This)

1. **Oversight Burden** — Current 2-step process (PLANNING → DEVELOPMENT) requires significant human supervision
2. **Time Inefficiency** — Mid-sized issues work well, but small tasks feel like overkill
3. **PR Accumulation** — Generated PRs pile up without intelligent aggregation
4. **Granularity Mismatch** — Works at issue-level, but developers think in features
5. **Context Management** — No systematic way to compress and manage LLM context windows

### Vision

Build a terminal-native tool that:

1. **Aggregates issues into features** — Work at the semantic "feature" level, not individual issues
2. **Orchestrates multiple AI assistants** — Route tasks to the optimal AI based on task characteristics
3. **Minimizes human intervention** — Self-healing, self-correcting, with strategic checkpoints
4. **Provides rich feedback** — TUI for monitoring, intervention, and review
5. **Operates offline-first** — Local caching enables work even without connectivity

---

## Project Resources

The following resources are available in `./resources/`:

### Advisory Documents
- `1.md`, `2.md`, `3.md`, `4.md` — Blind-spot analysis, feature ideas, architectural patterns, "unknown unknowns"
- `cross-PR_pattern_detection_system.md` — Specification for cross-PR pattern detection feature

### Library Source Code
- `toon/` — **TOON format** (Token-Oriented Object Notation) for 40-60% context compression vs JSON
- `ratatui/` — Terminal UI framework (with crossterm backend)
- `octocrab/` — GitHub API client for PR/Issue management

### Key Technical Insights from Resources

**From resources/1.md — Context & State Management:**
- Implement "Semantic Pruning" before TOON encoding (rank files by impact/review density)
- Handle Git vs GitHub state sync (local HEAD vs PR_HEAD_SHA mismatches)
- Use `governor` crate for rate limiting (GitHub's secondary limits are aggressive)
- Handle rebased PRs with "Comment Mapping" engine
- Use TOON as local cache format (`~/.cache/tit/PR_NUMBER.toon`)
- Run secret scanner before sending context to LLMs

**From resources/2.md — Orchestration Patterns:**
- Define "Review Agents" with multiple trigger mechanisms (label-based, invite-based, action-based, webhook)
- Implement "Reviewer Debouncer" — only allow expensive reviewers after free ones finish
- Track "Pending" review state to avoid premature fixes
- Use webhooks over polling where possible
- Store checkpoint state per PR: `last_seen_review_id`, `last_seen_comment_id`, `last_seen_head_sha`

**From resources/3.md — GitHub API Gotchas:**
- Secondary rate limits care about burstiness, not just hourly quota
- Build generic paginator for REST and GraphQL (don't assume `first: 100` is enough)
- Treat comment placement as a subsystem (handle outdated hunks gracefully)
- Model capabilities per auth token (PAT vs fine-grained PAT vs App token)

**From resources/4.md — Feature Ideas:**
- "Review Thread Inbox" across all PRs, sorted by staleness
- "Next action" classifier per thread (needs author reply, needs code change, etc.)
- Codeowners-aware routing
- Check-run gate explanation ("why can't this PR merge?")
- Risk scoring using signals: LOC, files touched, codeowner count, sensitive directories

**From cross-PR_pattern_detection_system.md:**
- Build an "event lake" first (SQLite, normalized schema)
- Two-tier detectors: deterministic first (fast, cheap), LLM second (selected text only)
- Incremental updates, not "analyze the universe" every run
- Key detectors: Hotspot index, CI flake radar, Review theme clustering, Co-change graph
- Use `candle` for local embeddings, `lancedb` for vector storage, `linfa` for clustering

---

## Deliverables

Create a comprehensive project plan in `./planning/` with the following structure:

```
./planning/
├── 00-OVERVIEW.md              # Executive summary, architecture vision, success criteria
├── 01-ARCHITECTURE.md          # System architecture, component diagram, data flow
├── 02-DOMAIN-MODEL.md          # Core domain entities, relationships, state machines
├── 03-MODULES/                 # Detailed specs for each major module
│   ├── core-orchestrator.md    # The brain: task DAG, scheduling, retry logic
│   ├── github-integration.md   # octocrab usage, caching, rate limiting
│   ├── ai-router.md            # Multi-AI dispatch: gemini-cli, claude-code, antigravity
│   ├── context-manager.md      # Context windowing, TOON, tree-sitter, semantic caching
│   ├── tui-interface.md        # ratatui UI, views, keybindings
│   ├── local-cache.md          # SQLite schema, query patterns
│   └── conflict-resolver.md    # Merge conflicts, semantic conflicts, rollback
├── 04-DATA-SCHEMAS.md          # SQLite tables, JSON structures, config formats
├── 05-API-CONTRACTS.md         # Internal APIs, CLI interface, TUI commands
├── 06-TESTING-STRATEGY.md      # Unit, integration, snapshot (insta), property-based
├── 07-IMPLEMENTATION-PHASES.md # Phased rollout with milestones and dependencies
├── 08-RISK-REGISTER.md         # Known risks, mitigations, contingencies
├── 09-OPEN-QUESTIONS.md        # Decisions deferred, research needed
├── 10-TASK-BREAKDOWN.md        # Atomic, de-coupled tasks ready for development
└── cargo_workspace.toml        # Workspace definition with feature flags
```

---

## Detailed Requirements

### 1. Architecture (01-ARCHITECTURE.md)

Design for:
- **Event-driven core** — Async message passing via `tokio::sync::mpsc`, not blocking calls
- **Plugin architecture** — AI providers, VCS providers should be swappable traits
- **Observability** — Tracing (`tracing` + `tracing-appender`), metrics, structured logging from day one
- **Graceful degradation** — If Claude is down, fall back to Gemini automatically
- **Offline-first** — Tool works with local cache even without internet

Include ASCII diagram:
```
┌─────────────────────────────────────────────────────────────────────┐
│                           TIT ARCHITECTURE                          │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌─────────────┐   ┌─────────────┐   ┌─────────────┐               │
│  │   CLI       │   │    TUI      │   │   Daemon    │               │
│  │  (one-shot) │   │ (interactive)│   │ (background)│               │
│  └──────┬──────┘   └──────┬──────┘   └──────┬──────┘               │
│         │                 │                 │                       │
│         └────────────┬────┴─────────────────┘                       │
│                      ▼                                              │
│         ┌────────────────────────┐                                  │
│         │    CORE ORCHESTRATOR   │                                  │
│         │  ┌──────────────────┐  │                                  │
│         │  │   Task DAG       │  │                                  │
│         │  │   Scheduler      │  │                                  │
│         │  │   State Machine  │  │                                  │
│         │  └──────────────────┘  │                                  │
│         └───────────┬────────────┘                                  │
│                     │                                               │
│    ┌────────────────┼────────────────┐                              │
│    ▼                ▼                ▼                              │
│ ┌──────┐      ┌──────────┐     ┌──────────┐                         │
│ │GitHub│      │ AI Router│     │  Cache   │                         │
│ │Client│      │          │     │ (SQLite) │                         │
│ └──────┘      └────┬─────┘     └──────────┘                         │
│                    │                                                │
│       ┌────────────┼────────────┐                                   │
│       ▼            ▼            ▼                                   │
│   ┌───────┐   ┌────────┐   ┌──────────┐                             │
│   │Claude │   │ Gemini │   │Antigravity│                            │
│   │ Code  │   │  CLI   │   │ (Editor) │                             │
│   └───────┘   └────────┘   └──────────┘                             │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

**Component Breakdown:**
- **State Manager**: SQLite via `sqlx` for Jobs, Logs, Plans, Checkpoints
- **Git Engine**: Wraps `octocrab` + `gix` for "Stacked PRs" support
- **Context Engine**: Combines `tree-sitter` parsing with TOON encoding
- **Agent Interface**: Trait for abstracting `gemini-cli` vs `claude-code` vs future providers

### 2. Domain Model (02-DOMAIN-MODEL.md)

Define these core entities with relationships and state machines:

| Entity | Description |
|--------|-------------|
| **Feature** | Aggregate root; groups related Issues into a single workflow |
| **Issue** | GitHub issue with metadata, linked to Feature(s) |
| **Task** | Atomic unit of work, derived from Issue, assigned to AI |
| **Execution** | A Task being worked on: Pending → Running → Success/Failed/Blocked |
| **Plan** | Versioned document; evolves as work progresses |
| **Context** | Token budget, cached responses, relevance scores |
| **Conflict** | Detected merge or semantic conflict requiring resolution |
| **ReviewAgent** | LLM reviewer with trigger mechanism, cost tier, capabilities |

**Execution State Machine:**
```
     ┌─────────┐
     │ PENDING │
     └────┬────┘
          │ schedule()
          ▼
     ┌─────────┐
     │ RUNNING │◄──────────────┐
     └────┬────┘               │
          │                    │ retry()
    ┌─────┴─────┐              │
    ▼           ▼              │
┌───────┐  ┌────────┐   ┌──────┴──┐
│SUCCESS│  │ FAILED │──►│ RETRYING│
└───────┘  └────┬───┘   └─────────┘
                │
                ▼ max_retries
          ┌──────────┐
          │ ABANDONED│
          └──────────┘
```

### 3. AI Router (03-MODULES/ai-router.md)

**IMPORTANT: CLI-First Approach**

All LLM interactions happen via CLI tools (`claude-code`, `gemini-cli`) as subprocesses — NOT via API calls. This provides:
- Built-in authentication (tools handle their own auth)
- Session management and context persistence
- Output streaming to TUI
- Unified interface regardless of provider

**CLI Tool Invocation:**
```rust
// Example: spawning claude-code as subprocess
let mut cmd = Command::new("claude")
    .arg("--print")  // Non-interactive mode
    .arg("--output-format").arg("json")
    .arg("--max-turns").arg("10")
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;

// Stream output to TUI
let stdout = cmd.stdout.take().unwrap();
let reader = BufReader::new(stdout);
for line in reader.lines() {
    tx.send(AgentOutput::Line(line?)).await?;
}
```

Design a routing system that:

**1. Profiles each AI CLI tool:**
| Tool | Command | Strengths | Best For |
|------|---------|-----------|----------|
| `claude` (Claude Code) | `claude --print` | Complex reasoning, multi-file refactors | Architecture, large changes |
| `gemini` (Gemini CLI) | `gemini` | Fast iteration, good at following instructions | Bug fixes, docs, simple features |
| Antigravity | Editor plugin | Interactive refinement | UI work, iterative changes |

**2. Subprocess Management:**
- Spawn CLI tools via `tokio::process::Command`
- Stream stdout/stderr to TUI in real-time
- Handle process exit codes and signals
- Timeout handling with graceful termination (SIGTERM → SIGKILL)
- Working directory management (run in repo root)

**3. Scores tasks against profiles:**
- Task complexity (LOC affected, dependency count, cyclomatic complexity)
- Task type (frontend, backend, infra, docs)
- Historical success rate for similar tasks (from SQLite)
- File ownership (CODEOWNERS)

**4. Load balances across tools:**
- Process-level concurrency limits (don't spawn 10 claude instances)
- Fallback chains: Claude fails → try Gemini
- Health checks: verify CLI tools are installed and authenticated

**5. Context Injection:**
- Write context to temp files, pass as args or stdin
- Use `--allowedTools` flags to restrict dangerous operations
- Pass TOON-formatted context via stdin

**6. Output Parsing:**
- Parse JSON output from `--output-format json`
- Extract file changes, commits, error messages
- Handle streaming vs batch output modes

**7. Agent Registry (TOML config):**
```toml
[[agents]]
id = "claude-code"
command = "claude"
args = ["--print", "--output-format", "json", "--max-turns", "10"]
tier = "primary"
timeout_seconds = 300
max_concurrent = 2

[[agents]]
id = "gemini-cli"
command = "gemini"
args = []
tier = "fallback"
timeout_seconds = 180
max_concurrent = 3

[[agents]]
id = "antigravity"
command = "antigravity"
args = ["--headless"]
tier = "interactive"
timeout_seconds = 600
max_concurrent = 1
```

### 4. Context Manager (03-MODULES/context-manager.md)

Critical for AI effectiveness:

**1. Context Windowing:**
- Each AI has different limits (Claude 200K, Gemini 1M, etc.)
- Priority: current file > related files (co-change graph) > project context
- Use `tree-sitter` for structural understanding

**2. Semantic Pruning (before TOON):**
- Implement "Diff Ranker" — not all files are equal
- Prioritize by: Impact (schema.rs > test_utils.rs), Review Density, Recency
- Extract function signatures only for overview context

**3. TOON Integration:**
- Compress diffs using TOON format (40-60% token savings)
- Use tabular format for uniform data (issues, PRs, comments)
- Validate with `[N]` length markers for data integrity

**4. Semantic Caching:**
- Hash: `(prompt_template, relevant_context_hash, model_version) → response`
- Invalidation on file changes (use content hash, not mtime)
- Store in SQLite with TTL

**5. Context Poisoning Mitigation:**
- Fresh context for each major task
- Periodic "context reset" checkpoints
- Detect degraded outputs (repetition detection, off-topic detection)

**6. Secret Scanning:**
- Run regex-based scanner (like mini-gitleaks) before TOON encoding
- Block `.env` changes, hardcoded API keys from going to LLMs

### 5. GitHub Integration (03-MODULES/github-integration.md)

**Hybrid Provider (REST + GraphQL):**
- Use REST for: Draft status, check-run logs, simple CRUD
- Use GraphQL for: Review thread trees, complex queries with pagination
- Use `gix` for local git operations (faster than git2)

**Rate Limiting:**
- Primary: 5,000 requests/hour
- Secondary: Burstiness detection (use `governor` with token bucket)
- Adaptive polling: 30s when active, 5m when idle

**Pagination:**
- Build generic paginator for both REST and GraphQL
- Loop on `pageInfo{hasNextPage,endCursor}`
- Track cost for GraphQL queries

**Comment Positioning:**
- Handle `line/side/start_line/start_side` (new style) and `position` (deprecated)
- Implement line mapping for rebased PRs
- Graceful degradation for outdated hunks

**Optimistic Locking:**
- Store `head_sha` at analysis time
- Refuse automated changes if remote `head_sha` drifted

### 6. Conflict Resolution (03-MODULES/conflict-resolver.md)

**Merge Conflicts (git):**
- Detect before they happen (file lock tracking via worktrees)
- Auto-resolve trivial conflicts (different lines)
- Escalate complex conflicts with context

**Semantic Conflicts:**
- Agent A refactors function, Agent B uses old signature
- Detect via: AST comparison (`tree-sitter`), type checking, test failures
- Resolution: re-run dependent task with updated context

**Rollback Strategy:**
- Git worktrees for parallel work
- Checkpoint commits (squash on success)
- "Undo stack" for multi-step operations
- Transaction log in TOON format (`.git/tit-undo.toon`)

**Max-Turns Protection:**
- If a single line edited >3 times in response to reviews, flag for human intervention
- Prevents "Token Burn Loop" between competing LLMs

### 7. TUI Interface (03-MODULES/tui-interface.md)

**Views:**
- Task list with status (Pending/Running/Done/Failed)
- Execution monitor with live logs
- Review thread inbox (color-coded: Green=Resolved, Red=New, Yellow=LLM processing)
- CI/CD status dashboard
- Diff viewer with inline comments

**Split-Screen Layout:**
- Left: TOON-compressed PR summary (for human)
- Right: Action items / thread list

**Keybindings (Vim-style):**
- `j/k` — Navigate list
- `Enter` — Expand/select
- `r` — Retry failed task
- `a` — Approve/resolve
- `q` — Quit
- `?` — Help

**Async Handling:**
- Use `tokio` for background tasks
- Channels (`mpsc`) for UI updates
- Never block the main render loop

### 8. Local Cache (03-MODULES/local-cache.md)

**SQLite Schema (via sqlx with migrations):**

```sql
-- Core entities
CREATE TABLE features (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE issues (
    id INTEGER PRIMARY KEY,
    github_id INTEGER UNIQUE NOT NULL,
    feature_id TEXT REFERENCES features(id),
    title TEXT NOT NULL,
    body TEXT,
    state TEXT NOT NULL,
    labels TEXT, -- JSON array
    etag TEXT,
    fetched_at TIMESTAMP
);

CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    issue_id INTEGER REFERENCES issues(id),
    description TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    assigned_ai TEXT,
    retry_count INTEGER DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE executions (
    id TEXT PRIMARY KEY,
    task_id TEXT REFERENCES tasks(id),
    status TEXT NOT NULL,
    started_at TIMESTAMP,
    completed_at TIMESTAMP,
    output TEXT,
    error TEXT,
    tokens_used INTEGER
);

-- Context caching
CREATE TABLE context_cache (
    hash TEXT PRIMARY KEY,
    prompt_template TEXT NOT NULL,
    context_hash TEXT NOT NULL,
    model_version TEXT NOT NULL,
    response TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    ttl_seconds INTEGER DEFAULT 86400
);

-- PR state checkpoints
CREATE TABLE pr_checkpoints (
    pr_number INTEGER PRIMARY KEY,
    repo TEXT NOT NULL,
    last_review_id TEXT,
    last_comment_id TEXT,
    last_head_sha TEXT,
    last_event_id TEXT,
    updated_at TIMESTAMP
);

-- Event lake for pattern detection
CREATE TABLE pr_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    repo TEXT NOT NULL,
    pr_number INTEGER NOT NULL,
    event_type TEXT NOT NULL,
    payload TEXT, -- JSON
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Token budget tracking
CREATE TABLE token_usage (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider TEXT NOT NULL,
    task_id TEXT,
    tokens_input INTEGER,
    tokens_output INTEGER,
    cost_usd REAL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### 9. Testing Strategy (06-TESTING-STRATEGY.md)

| Type | Tool | Focus |
|------|------|-------|
| Unit | `cargo test` | Pure functions, parsers, serializers |
| Integration | `mockito` | GitHub API mocks, AI response mocks |
| Snapshot | `insta` | API responses, TOON outputs, TUI rendering |
| Property-Based | `proptest` | Task DAG invariants, state machine transitions |
| E2E | Real test repos | Full workflow validation |

**Special Focus:**
- **Determinism**: Mock time (`tokio::time::pause`), randomness, external APIs
- **AI Response Variation**: Test with multiple "golden" responses per prompt
- **Failure Injection**: Network errors, rate limits, malformed responses
- **Ghost Comment Detection**: Warn about pending reviews

### 10. Implementation Phases (07-IMPLEMENTATION-PHASES.md)

**Phase 0: Foundation**
- [ ] Rust workspace scaffold (`tit-core`, `tit-cli`, `tit-tui`)
- [ ] Basic CLI parsing (`clap`)
- [ ] SQLite setup with migrations (`sqlx`)
- [ ] Logging and tracing infrastructure (`tracing`)
- [ ] Config file handling (TOML)
- [ ] CI workflow (.github/workflows/ci.yml)

**Phase 1: GitHub Core**
- [ ] octocrab integration with rate limiting (`governor`)
- [ ] Issue/PR fetching with ETag caching
- [ ] Generic paginator (REST + GraphQL)
- [ ] Snapshot tests for API responses

**Phase 2: Single-AI Pipeline (CLI Subprocess)**
- [ ] Agent trait definition for CLI tools
- [ ] `claude` CLI subprocess spawning (`tokio::process::Command`)
- [ ] Output streaming (stdout/stderr → TUI channels)
- [ ] Exit code handling and timeout management
- [ ] Task → TOON Context → Prompt → stdin → stdout → Parse → Apply pipeline
- [ ] Basic conflict detection
- [ ] Checkpoint commits
- [ ] Secret scanning (pre-context injection)

**Phase 3: Multi-AI Routing (CLI Tools)**
- [ ] `gemini` CLI integration (same subprocess pattern)
- [ ] Health checks: `which claude`, `which gemini`, auth verification
- [ ] Routing logic with task scoring
- [ ] Process-level concurrency limits (max 2 claude, max 3 gemini)
- [ ] Fallback chains: Claude timeout → spawn Gemini
- [ ] Graceful termination (SIGTERM → wait → SIGKILL)

**Phase 4: TUI**
- [ ] ratatui scaffold
- [ ] Task list view
- [ ] Execution monitor view
- [ ] Keybindings and navigation
- [ ] Async event handling

**Phase 5: Orchestration**
- [ ] Task DAG builder
- [ ] Parallel execution with join
- [ ] Conflict resolution
- [ ] Human checkpoint integration
- [ ] Undo stack

**Phase 6: Feature Aggregation**
- [ ] Issue → Feature clustering
- [ ] Feature-level planning
- [ ] PR aggregation logic
- [ ] Cross-PR pattern detection (basic)

**Phase 7: Polish**
- [ ] Context optimization (TOON, tree-sitter)
- [ ] Cost tracking and reporting
- [ ] Documentation
- [ ] Release packaging

### 11. Risk Register (08-RISK-REGISTER.md)

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| AI provider API changes | High | Medium | Abstract behind trait, version pin |
| Rate limiting blocks progress | Medium | High | Aggressive caching, provider rotation, `governor` |
| Context windows too small | Medium | High | TOON + tree-sitter chunking, summarization |
| Semantic conflicts undetected | Medium | High | Type checking, comprehensive tests |
| Parallel agents corrupt state | Low | Critical | Worktrees, locking, checkpoints |
| Token costs exceed budget | Medium | Medium | Hard limits, cost estimation pre-flight |
| Project scope creep | High | Medium | Phase gates, MVP definition |
| LLM Token Burn Loop | Medium | Medium | Max-turns protection, human escalation |
| Ghost Comments (pending reviews) | Medium | Low | Warn user, wait for review submission |
| Rebase invalidates comments | High | Medium | Comment mapping engine, line tracking |

### 12. Open Questions (09-OPEN-QUESTIONS.md)

1. **Daemon vs On-Demand**: Should there be a long-running daemon for webhooks, or purely CLI-invoked polling?
2. **Auth Strategy**: How to securely store API keys for multiple providers? (Keyring? Encrypted config?)
3. **Feature Detection**: Heuristic clustering or ML-based (embeddings + `lancedb`)?
4. **Review Integration**: Auto-trigger CodeRabbit, or manual?
5. **Team vs Solo**: Design for single user, or multi-user coordination?
6. **Editor Integration**: How deep should Antigravity integration go? (Socket? Plugin?)
7. **Webhook Infrastructure**: Self-hosted receiver or use Smee.io proxy?

---

## Cargo Workspace Definition

```toml
# Cargo.toml (workspace root)
[workspace]
resolver = "2"
members = [
    "crates/tit-core",
    "crates/tit-cli",
    "crates/tit-tui",
    "crates/tit-agents",   # CLI subprocess orchestration
    "crates/tit-github",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.75"
license = "MIT"

[workspace.dependencies]
# Async runtime (CRITICAL: process spawning + streaming)
tokio = { version = "1.40", features = ["full", "tracing", "process"] }
tokio-stream = "0.1"
tokio-util = { version = "0.7", features = ["codec", "io"] }

# GitHub API
octocrab = "0.49"
graphql_client = "0.14"

# Git (local operations)
gix = { version = "0.66", default-features = false, features = ["max-performance"] }

# Database
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite", "migrate"] }

# TUI
ratatui = "0.29"
crossterm = "0.28"

# CLI parsing
clap = { version = "4.5", features = ["derive", "env"] }

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"

# Compression / Context
toon_format = "0.3"
tree-sitter = "0.24"

# Rate limiting (for GitHub API, not LLM)
governor = "0.8"

# Retry logic
tokio-retry = "0.3"
backoff = { version = "0.4", features = ["tokio"] }

# Error handling
anyhow = "1.0"
thiserror = "2.0"

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
tracing-appender = "0.2"

# Process management (for CLI tools)
nix = { version = "0.29", features = ["signal", "process"] }  # Unix signals
which = "7.0"  # Find CLI tools in PATH

# Temp files for context passing
tempfile = "3.14"

# Testing
insta = { version = "1.40", features = ["json", "yaml"] }
proptest = "1.5"
mockito = "1.5"
assert_cmd = "2.0"  # CLI testing
predicates = "3.1"  # Assertion helpers
```

### Agent Trait Definition (CLI-based)

```rust
// crates/tit-agents/src/lib.rs
use tokio::process::{Child, Command};
use tokio::io::{AsyncBufReadExt, BufReader};

#[async_trait]
pub trait Agent: Send + Sync {
    /// Agent identifier (e.g., "claude-code", "gemini-cli")
    fn id(&self) -> &str;

    /// Check if the CLI tool is installed and authenticated
    async fn health_check(&self) -> Result<AgentHealth>;

    /// Spawn the agent process with the given task context
    async fn spawn(&self, task: &Task, context: &Context) -> Result<AgentProcess>;

    /// Parse structured output from the agent
    fn parse_output(&self, raw: &str) -> Result<AgentOutput>;
}

pub struct AgentProcess {
    pub child: Child,
    pub stdout_rx: mpsc::Receiver<String>,
    pub stderr_rx: mpsc::Receiver<String>,
}

pub struct ClaudeCodeAgent {
    pub config: AgentConfig,
}

impl ClaudeCodeAgent {
    pub async fn spawn(&self, task: &Task, context: &Context) -> Result<AgentProcess> {
        // Write context to temp file in TOON format
        let context_file = tempfile::NamedTempFile::new()?;
        std::fs::write(context_file.path(), context.to_toon()?)?;

        let mut cmd = Command::new("claude")
            .arg("--print")
            .arg("--output-format").arg("json")
            .arg("--max-turns").arg(self.config.max_turns.to_string())
            .arg("--allowedTools").arg("Read,Write,Edit,Bash,Grep,Glob")
            .current_dir(&task.repo_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)  // Clean up on drop
            .spawn()?;

        // Write prompt to stdin
        let prompt = format!(
            "Context (TOON format):\n```toon\n{}\n```\n\nTask: {}",
            context.to_toon()?,
            task.description
        );

        if let Some(mut stdin) = cmd.stdin.take() {
            stdin.write_all(prompt.as_bytes()).await?;
        }

        // Set up output streaming channels
        let (stdout_tx, stdout_rx) = mpsc::channel(100);
        let (stderr_tx, stderr_rx) = mpsc::channel(100);

        // Spawn stdout reader task
        if let Some(stdout) = cmd.stdout.take() {
            tokio::spawn(async move {
                let reader = BufReader::new(stdout);
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let _ = stdout_tx.send(line).await;
                }
            });
        }

        Ok(AgentProcess { child: cmd, stdout_rx, stderr_rx })
    }
}
```

---

## Constraints

- **Language**: Rust 2021 edition (with possible TypeScript for web dashboard later)
- **Target Platforms**: Linux (primary), macOS (secondary)
- **Dependencies**: Prefer well-maintained, minimal crates
- **Performance**: Sub-100ms startup, <50MB memory baseline
- **Accessibility**: TUI must be screen-reader compatible (semantic alt-text)

---

## Style Guide

- Write for a Rust developer who knows the ecosystem
- Be specific: "use `tokio::sync::mpsc`" not "use channels"
- Include code snippets for key abstractions
- Prefer tables for structured comparisons
- Use task IDs for traceability (TASK-001, TASK-002, etc.)
- No placeholder sections — every section should be actionable
- Cross-reference between documents where relevant

---

## Task Format

Each task in `10-TASK-BREAKDOWN.md` should follow this format:

```markdown
## TASK-001: Initialize Rust Workspace

**Size**: S
**Phase**: 0 (Foundation)
**Dependencies**: None
**Acceptance Criteria**:
- [ ] `cargo new --lib tit-core` with basic structure
- [ ] `cargo new --bin tit-cli` depending on tit-core
- [ ] Workspace Cargo.toml with shared dependencies
- [ ] CI workflow (.github/workflows/ci.yml) with clippy, fmt, test
- [ ] README.md with project overview

**Notes**: Use Rust 2021 edition. Set up rustfmt.toml and .clippy.toml early.
```

---

## Success Criteria

The planning phase is complete when:

1. All documents in `./planning/` are populated with thorough, actionable content
2. Architecture diagrams are in ASCII art (terminal compatible)
3. Every component has clear interfaces and responsibilities
4. Task breakdown covers all phases with realistic sizing
5. Risk mitigations are specific and implementable
6. A developer could start implementing Phase 0 immediately from the docs

---

## The "Rumsfeld" Question

Before finalizing each section, ask: **"What don't we know we don't know?"**

Key blind spots to address:
- Merge queue / branch protection quirks
- Review dismissal + stale approvals rules
- Bot permissions vs user permissions
- Fork PR security model differences
- Notification semantics (some API writes trigger emails)
- Temporal decay of patterns (old code patterns may be irrelevant)

---

**Begin planning. Create `./planning/` and populate all documents.**
