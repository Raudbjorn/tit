# Task Breakdown

## Overview

This document provides a granular task breakdown for implementing TIT. Tasks are organized by phase and module, with dependencies clearly marked.

## Task Format

```
[TASK-XXX] Task Title
- Description: What needs to be done
- Inputs: Prerequisites and dependencies
- Outputs: Deliverables
- Acceptance: How to verify completion
- Dependencies: [TASK-YYY, TASK-ZZZ]
```

---

## Phase 0: Foundation

### 0.1 Workspace Setup

```
[TASK-001] Initialize Cargo workspace
- Description: Create workspace Cargo.toml with member crates
- Inputs: None
- Outputs: Cargo.toml, crates/ directory structure
- Acceptance: `cargo build` succeeds
- Dependencies: []

[TASK-002] Create tit-core crate
- Description: Initialize core crate with lib.rs
- Inputs: Workspace exists
- Outputs: crates/tit-core/Cargo.toml, src/lib.rs
- Acceptance: Crate compiles
- Dependencies: [TASK-001]

[TASK-003] Create tit-cli crate
- Description: Initialize CLI crate with main.rs
- Inputs: Workspace exists
- Outputs: crates/tit-cli/Cargo.toml, src/main.rs
- Acceptance: Binary builds
- Dependencies: [TASK-001]

[TASK-004] Create tit-config crate
- Description: Initialize config crate
- Inputs: Workspace exists
- Outputs: crates/tit-config/Cargo.toml, src/lib.rs
- Acceptance: Crate compiles
- Dependencies: [TASK-001]

[TASK-005] Setup CI pipeline
- Description: Create GitHub Actions workflow for tests/lints
- Inputs: Workspace compiles
- Outputs: .github/workflows/ci.yml
- Acceptance: CI runs on push
- Dependencies: [TASK-002, TASK-003]

[TASK-006] Configure rustfmt and clippy
- Description: Add rustfmt.toml and clippy config
- Inputs: Workspace exists
- Outputs: rustfmt.toml, .clippy.toml
- Acceptance: `cargo fmt --check` and `cargo clippy` pass
- Dependencies: [TASK-001]
```

### 0.2 Core Types

```
[TASK-010] Define ID types
- Description: Create FeatureId, IssueId, TaskId, ExecutionId, PlanId, ConflictId, CheckpointId
- Inputs: tit-core crate exists
- Outputs: src/ids.rs with ID types
- Acceptance: All IDs implement Clone, Debug, Eq, Hash, Serialize, Deserialize
- Dependencies: [TASK-002]

[TASK-011] Define status enums
- Description: Create FeatureStatus, IssueStatus, TaskStatus, ExecutionStatus, PlanStatus, ConflictStatus
- Inputs: tit-core crate exists
- Outputs: src/status.rs with enums
- Acceptance: Enums serialize to snake_case strings
- Dependencies: [TASK-002]

[TASK-012] Implement state machine validation
- Description: Add can_transition_to() method to status enums
- Inputs: Status enums defined
- Outputs: State transition validation logic
- Acceptance: Invalid transitions return false
- Dependencies: [TASK-011]

[TASK-013] Define entity structs
- Description: Create Feature, Issue, Task, Execution, Plan, Conflict, Checkpoint structs
- Inputs: IDs and statuses defined
- Outputs: src/entities.rs
- Acceptance: All entities serialize/deserialize correctly
- Dependencies: [TASK-010, TASK-011]

[TASK-014] Define error types
- Description: Create TitError enum with thiserror
- Inputs: tit-core crate exists
- Outputs: src/error.rs
- Acceptance: All error variants have Display impl
- Dependencies: [TASK-002]

[TASK-015] Create Result type alias
- Description: pub type Result<T> = std::result::Result<T, TitError>
- Inputs: Error types defined
- Outputs: Result alias in lib.rs
- Acceptance: Result used throughout crate
- Dependencies: [TASK-014]

[TASK-016] Write unit tests for state machines
- Description: Test all valid and invalid state transitions
- Inputs: State machine implemented
- Outputs: tests in status.rs
- Acceptance: 100% transition coverage
- Dependencies: [TASK-012]
```

### 0.3 Configuration

```
[TASK-020] Define config structs
- Description: Create Config, AgentConfig, CacheConfig, etc.
- Inputs: tit-config crate exists
- Outputs: src/config.rs
- Acceptance: Structs derive Deserialize
- Dependencies: [TASK-004]

[TASK-021] Implement TOML parsing
- Description: Load config from tit.toml
- Inputs: Config structs defined
- Outputs: load_config() function
- Acceptance: Valid TOML parses correctly
- Dependencies: [TASK-020]

[TASK-022] Implement default config generation
- Description: Create default config if missing
- Inputs: Config structs defined
- Outputs: create_default_config() function
- Acceptance: Default config is valid
- Dependencies: [TASK-020]

[TASK-023] Add environment variable overrides
- Description: Allow env vars to override config values
- Inputs: Config loading works
- Outputs: Environment override logic
- Acceptance: TIT_* env vars override config
- Dependencies: [TASK-021]

[TASK-024] Implement config validation
- Description: Validate config values on load
- Inputs: Config loading works
- Outputs: Validation errors with helpful messages
- Acceptance: Invalid config rejected with clear error
- Dependencies: [TASK-021]

[TASK-025] Write config tests
- Description: Test loading, defaults, validation
- Inputs: Config implementation complete
- Outputs: Test module
- Acceptance: >90% coverage
- Dependencies: [TASK-021, TASK-022, TASK-023, TASK-024]
```

### 0.4 CLI Skeleton

```
[TASK-030] Setup clap with derive
- Description: Add clap to tit-cli, create Cli struct
- Inputs: tit-cli crate exists
- Outputs: src/cli.rs with Cli and Commands
- Acceptance: --help works
- Dependencies: [TASK-003]

[TASK-031] Implement init command
- Description: `tit init` creates .tit/ directory and config
- Inputs: Config crate ready
- Outputs: InitCommand implementation
- Acceptance: Creates valid project structure
- Dependencies: [TASK-030, TASK-022]

[TASK-032] Implement version command
- Description: `tit version` shows version info
- Inputs: CLI skeleton exists
- Outputs: Version output
- Acceptance: Shows version from Cargo.toml
- Dependencies: [TASK-030]

[TASK-033] Implement help command
- Description: Verify `tit help` and `tit <cmd> --help` work
- Inputs: CLI skeleton exists
- Outputs: Help text for all commands
- Acceptance: Help is clear and complete
- Dependencies: [TASK-030]

[TASK-034] Add output formatting
- Description: Implement --format flag (table, json, toon)
- Inputs: CLI skeleton exists
- Outputs: OutputFormat enum, formatting functions
- Acceptance: All formats produce valid output
- Dependencies: [TASK-030]
```

### 0.5 Logging

```
[TASK-040] Setup tracing
- Description: Initialize tracing with subscriber
- Inputs: tit-cli crate exists
- Outputs: Tracing setup in main.rs
- Acceptance: Log levels work (-v, -vv, -vvv)
- Dependencies: [TASK-003]

[TASK-041] Configure log output format
- Description: Structured JSON logs for debug, pretty for terminal
- Inputs: Tracing setup
- Outputs: Log format configuration
- Acceptance: Logs are readable
- Dependencies: [TASK-040]

[TASK-042] Add span instrumentation
- Description: Add tracing spans to key functions
- Inputs: Tracing setup
- Outputs: #[instrument] attributes
- Acceptance: Spans appear in logs
- Dependencies: [TASK-040]
```

---

## Phase 1: Core Execution Loop

### 1.1 Local Cache

```
[TASK-100] Create tit-cache crate
- Description: Initialize cache crate
- Inputs: Workspace exists
- Outputs: crates/tit-cache/Cargo.toml, src/lib.rs
- Acceptance: Crate compiles
- Dependencies: [TASK-001]

[TASK-101] Define SQLite schema
- Description: Create schema.sql with all tables
- Inputs: Entity definitions
- Outputs: SQL schema file
- Acceptance: Schema is valid SQLite
- Dependencies: [TASK-013, TASK-100]

[TASK-102] Implement migration system
- Description: Version and apply migrations
- Inputs: Schema defined
- Outputs: Migration runner
- Acceptance: Migrations apply in order
- Dependencies: [TASK-101]

[TASK-103] Implement database connection pool
- Description: Setup sqlx with connection pooling
- Inputs: tit-cache crate exists
- Outputs: Database connection management
- Acceptance: Pool handles concurrent access
- Dependencies: [TASK-100]

[TASK-104] Define Repository trait
- Description: Create CacheRepository trait
- Inputs: Entity definitions
- Outputs: src/repository.rs with trait
- Acceptance: Trait covers all CRUD operations
- Dependencies: [TASK-013, TASK-100]

[TASK-105] Implement Feature repository
- Description: CRUD operations for features
- Inputs: Repository trait defined
- Outputs: Feature persistence
- Acceptance: All Feature operations work
- Dependencies: [TASK-104]

[TASK-106] Implement Issue repository
- Description: CRUD operations for issues
- Inputs: Repository trait defined
- Outputs: Issue persistence
- Acceptance: All Issue operations work
- Dependencies: [TASK-104]

[TASK-107] Implement Task repository
- Description: CRUD operations for tasks
- Inputs: Repository trait defined
- Outputs: Task persistence
- Acceptance: All Task operations work
- Dependencies: [TASK-104]

[TASK-108] Implement Execution repository
- Description: CRUD operations for executions
- Inputs: Repository trait defined
- Outputs: Execution persistence
- Acceptance: All Execution operations work
- Dependencies: [TASK-104]

[TASK-109] Enable WAL mode
- Description: Configure SQLite for WAL mode
- Inputs: Database connection works
- Outputs: WAL mode enabled by default
- Acceptance: Concurrent reads/writes work
- Dependencies: [TASK-103]

[TASK-110] Write repository tests
- Description: Integration tests for all repositories
- Inputs: Repositories implemented
- Outputs: Test suite
- Acceptance: >80% coverage
- Dependencies: [TASK-105, TASK-106, TASK-107, TASK-108]
```

### 1.2 AI Router

```
[TASK-120] Create tit-ai crate
- Description: Initialize AI router crate
- Inputs: Workspace exists
- Outputs: crates/tit-ai/Cargo.toml, src/lib.rs
- Acceptance: Crate compiles
- Dependencies: [TASK-001]

[TASK-121] Define Agent trait
- Description: Create async Agent trait
- Inputs: tit-ai crate exists
- Outputs: src/agent.rs with trait
- Acceptance: Trait is object-safe
- Dependencies: [TASK-120]

[TASK-122] Implement subprocess runner
- Description: tokio::process wrapper for CLI execution
- Inputs: tit-ai crate exists
- Outputs: Process runner with timeout
- Acceptance: Runs external commands
- Dependencies: [TASK-120]

[TASK-123] Implement ClaudeCodeAgent
- Description: Agent implementation for Claude Code CLI
- Inputs: Agent trait, subprocess runner
- Outputs: ClaudeCodeAgent struct
- Acceptance: Can execute claude command
- Dependencies: [TASK-121, TASK-122]

[TASK-124] Implement output parser
- Description: Parse Claude Code output for files modified
- Inputs: ClaudeCodeAgent exists
- Outputs: Output parsing logic
- Acceptance: Extracts file changes
- Dependencies: [TASK-123]

[TASK-125] Implement timeout handling
- Description: Kill process on timeout
- Inputs: Subprocess runner exists
- Outputs: Timeout detection and termination
- Acceptance: Long-running processes killed
- Dependencies: [TASK-122]

[TASK-126] Implement AiRouter
- Description: Router that selects and invokes agents
- Inputs: Agent trait defined
- Outputs: AiRouter struct
- Acceptance: Routes to correct agent
- Dependencies: [TASK-121]

[TASK-127] Add health check
- Description: Verify agent CLI is available
- Inputs: Agent implementations
- Outputs: health_check() method
- Acceptance: Detects missing CLI
- Dependencies: [TASK-123]

[TASK-128] Write AI router tests
- Description: Unit and mock tests for router
- Inputs: Router implemented
- Outputs: Test suite
- Acceptance: >75% coverage
- Dependencies: [TASK-126]
```

### 1.3 Context Manager

```
[TASK-130] Create tit-context crate
- Description: Initialize context manager crate
- Inputs: Workspace exists
- Outputs: crates/tit-context/Cargo.toml, src/lib.rs
- Acceptance: Crate compiles
- Dependencies: [TASK-001]

[TASK-131] Implement token estimator
- Description: Character-based token estimation
- Inputs: tit-context crate exists
- Outputs: estimate_tokens() function
- Acceptance: Reasonable estimates for code
- Dependencies: [TASK-130]

[TASK-132] Implement file gatherer
- Description: Collect file contents for context
- Inputs: tit-context crate exists
- Outputs: gather_files() function
- Acceptance: Reads multiple files
- Dependencies: [TASK-130]

[TASK-133] Implement token budgeting
- Description: Allocate tokens across sections
- Inputs: Token estimator exists
- Outputs: TokenBudget struct and allocation
- Acceptance: Stays within budget
- Dependencies: [TASK-131]

[TASK-134] Implement secret scanner
- Description: Regex-based secret detection
- Inputs: tit-context crate exists
- Outputs: SecretScanner struct
- Acceptance: Detects common secrets
- Dependencies: [TASK-130]

[TASK-135] Implement secret redaction
- Description: Replace secrets with placeholders
- Inputs: Secret scanner exists
- Outputs: redact_secrets() function
- Acceptance: Secrets replaced safely
- Dependencies: [TASK-134]

[TASK-136] Implement content truncation
- Description: Truncate to fit budget
- Inputs: Token budgeting exists
- Outputs: Truncation logic
- Acceptance: Output fits budget
- Dependencies: [TASK-133]

[TASK-137] Implement ContextManager
- Description: Main context assembly interface
- Inputs: All context components
- Outputs: ContextManager struct
- Acceptance: Builds valid context
- Dependencies: [TASK-132, TASK-133, TASK-135, TASK-136]

[TASK-138] Write context tests
- Description: Tests for all context functions
- Inputs: Context manager implemented
- Outputs: Test suite
- Acceptance: >80% coverage
- Dependencies: [TASK-137]
```

### 1.4 Task Scheduler

```
[TASK-140] Create tit-scheduler crate
- Description: Initialize scheduler crate
- Inputs: Workspace exists
- Outputs: crates/tit-scheduler/Cargo.toml, src/lib.rs
- Acceptance: Crate compiles
- Dependencies: [TASK-001]

[TASK-141] Implement task queue
- Description: In-memory priority queue for tasks
- Inputs: tit-scheduler crate exists
- Outputs: TaskQueue struct
- Acceptance: FIFO with priority
- Dependencies: [TASK-140]

[TASK-142] Implement Scheduler trait
- Description: Define scheduler interface
- Inputs: tit-scheduler crate exists
- Outputs: Scheduler trait
- Acceptance: Trait covers enqueue/dequeue
- Dependencies: [TASK-140]

[TASK-143] Implement SimpleScheduler
- Description: Sequential task scheduler
- Inputs: Scheduler trait defined
- Outputs: SimpleScheduler struct
- Acceptance: Executes tasks in order
- Dependencies: [TASK-141, TASK-142]

[TASK-144] Implement dependency tracking
- Description: Track task dependencies
- Inputs: SimpleScheduler exists
- Outputs: Dependency checking logic
- Acceptance: Blocked tasks wait
- Dependencies: [TASK-143]

[TASK-145] Write scheduler tests
- Description: Tests for scheduler logic
- Inputs: Scheduler implemented
- Outputs: Test suite
- Acceptance: >85% coverage
- Dependencies: [TASK-143, TASK-144]
```

### 1.5 Core Orchestrator

```
[TASK-150] Create event bus
- Description: tokio::sync::broadcast for events
- Inputs: tit-core crate
- Outputs: EventBus struct
- Acceptance: Multiple subscribers work
- Dependencies: [TASK-002]

[TASK-151] Define Event enum
- Description: All event types for the system
- Inputs: Entity definitions
- Outputs: Event enum in tit-core
- Acceptance: Covers all state changes
- Dependencies: [TASK-013]

[TASK-152] Implement Orchestrator struct
- Description: Main coordination struct
- Inputs: All sub-crates
- Outputs: Orchestrator in tit-core
- Acceptance: Coordinates all components
- Dependencies: [TASK-126, TASK-137, TASK-143]

[TASK-153] Implement task submission
- Description: submit_task() flow
- Inputs: Orchestrator exists
- Outputs: Task submission logic
- Acceptance: Tasks enter queue
- Dependencies: [TASK-152]

[TASK-154] Implement execution coordination
- Description: Execute tasks via AI router
- Inputs: Orchestrator exists
- Outputs: Execution coordination
- Acceptance: Tasks execute successfully
- Dependencies: [TASK-152]

[TASK-155] Implement result handling
- Description: Handle execution results
- Inputs: Execution coordination works
- Outputs: Result processing
- Acceptance: Results persisted correctly
- Dependencies: [TASK-154]

[TASK-156] Write orchestrator tests
- Description: Integration tests with mocks
- Inputs: Orchestrator implemented
- Outputs: Test suite
- Acceptance: >75% coverage
- Dependencies: [TASK-152, TASK-153, TASK-154, TASK-155]
```

### 1.6 CLI Commands (Core)

```
[TASK-160] Implement feature create command
- Description: `tit feature create <title>`
- Inputs: Core crate ready
- Outputs: Feature creation command
- Acceptance: Creates feature in DB
- Dependencies: [TASK-105, TASK-030]

[TASK-161] Implement feature list command
- Description: `tit feature list`
- Inputs: Feature repository ready
- Outputs: Feature listing command
- Acceptance: Lists all features
- Dependencies: [TASK-105, TASK-034]

[TASK-162] Implement issue create command
- Description: `tit issue create --feature <id> <title>`
- Inputs: Core crate ready
- Outputs: Issue creation command
- Acceptance: Creates issue in DB
- Dependencies: [TASK-106, TASK-030]

[TASK-163] Implement issue list command
- Description: `tit issue list`
- Inputs: Issue repository ready
- Outputs: Issue listing command
- Acceptance: Lists issues with filters
- Dependencies: [TASK-106, TASK-034]

[TASK-164] Implement task create command
- Description: `tit task create --issue <id> <title>`
- Inputs: Core crate ready
- Outputs: Task creation command
- Acceptance: Creates task in DB
- Dependencies: [TASK-107, TASK-030]

[TASK-165] Implement run command
- Description: `tit run --task <id>`
- Inputs: Orchestrator ready
- Outputs: Task execution command
- Acceptance: Executes task via agent
- Dependencies: [TASK-154, TASK-030]

[TASK-166] Implement status command
- Description: `tit status`
- Inputs: All repositories ready
- Outputs: Status summary command
- Acceptance: Shows system status
- Dependencies: [TASK-110, TASK-034]

[TASK-167] Implement log command
- Description: `tit log [execution_id]`
- Inputs: Execution repository ready
- Outputs: Log viewing command
- Acceptance: Shows execution logs
- Dependencies: [TASK-108, TASK-034]

[TASK-168] Write CLI integration tests
- Description: Test all commands end-to-end
- Inputs: All commands implemented
- Outputs: CLI test suite
- Acceptance: All commands work
- Dependencies: [TASK-160 through TASK-167]
```

---

## Task Summary by Phase

| Phase | Task Range | Count | Critical Path |
|-------|------------|-------|---------------|
| 0 | TASK-001 to TASK-042 | 24 | TASK-001 → TASK-002 → TASK-013 → TASK-030 |
| 1 | TASK-100 to TASK-168 | 42 | TASK-100 → TASK-105 → TASK-152 → TASK-165 |
| 2 | TASK-200 to TASK-299 | ~40 | (To be detailed) |
| 3 | TASK-300 to TASK-399 | ~35 | (To be detailed) |
| 4 | TASK-400 to TASK-499 | ~30 | (To be detailed) |

## Dependency Graph (Phase 0-1)

```
TASK-001 ─┬─► TASK-002 ─┬─► TASK-010 ─┬─► TASK-013 ─────────────┐
          │             │             │                          │
          │             ├─► TASK-011 ─┤                          │
          │             │             │                          │
          │             └─► TASK-014 ─┴─► TASK-015               │
          │                                                       │
          ├─► TASK-003 ──► TASK-030 ──► TASK-031 ──────────────┐ │
          │                    │                                │ │
          │                    └─► TASK-034                     │ │
          │                                                     │ │
          ├─► TASK-004 ──► TASK-020 ──► TASK-021 ──► TASK-022  │ │
          │                                    │                │ │
          │                                    └─────────────────┤ │
          │                                                     │ │
          └─► TASK-005                                          │ │
              TASK-006                                          │ │
                                                                │ │
TASK-100 ──► TASK-101 ──► TASK-103 ──► TASK-104 ──────────────┐│ │
                                           │                   ││ │
                                           ├─► TASK-105 ──────┐││ │
                                           ├─► TASK-106       │││ │
                                           ├─► TASK-107       │││ │
                                           └─► TASK-108       │││ │
                                                              │││ │
TASK-120 ──► TASK-121 ──► TASK-123 ──► TASK-126 ─────────────┐│││ │
                 │                                            ││││ │
             TASK-122 ─────────────────────┘                  ││││ │
                                                              ││││ │
TASK-130 ──► TASK-131 ──► TASK-133 ──► TASK-137 ────────────┐││││ │
                 │             │                             │││││ │
             TASK-132 ─────────┤                             │││││ │
                 │             │                             │││││ │
             TASK-134 ──► TASK-135 ─────────────────────────┘││││ │
                                                             ││││ │
TASK-140 ──► TASK-141 ──► TASK-143 ──► TASK-144 ───────────┐│││││ │
                               │                            ││││││ │
             TASK-142 ─────────┘                            ││││││ │
                                                            ││││││ │
                              ┌──────────────────────────────┴┴┴┴┴┴─┘
                              ▼
TASK-150 ──► TASK-151 ──► TASK-152 ──► TASK-153 ──► TASK-154 ──► TASK-155
                                           │
                                           └─► TASK-165 ──► TASK-168
```
