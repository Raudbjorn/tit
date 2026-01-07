# Implementation Phases

## Overview

TIT development is organized into five phases, each building on the previous and delivering incrementally valuable functionality. Each phase has clear entry criteria, deliverables, and exit criteria.

## Phase Summary

| Phase | Focus | Key Deliverables | MVP Status |
|-------|-------|------------------|------------|
| 0 | Foundation | Workspace, types, basic CLI | Pre-MVP |
| 1 | Core Loop | Single-agent execution | **MVP** |
| 2 | Intelligence | Multi-agent, conflict resolution | Enhanced |
| 3 | Integration | GitHub sync, pattern detection | Full |
| 4 | Polish | TUI, performance, UX | Production |

## Phase 0: Foundation

**Goal:** Establish project infrastructure and core types.

### Entry Criteria
- Project requirements documented
- Architecture design approved
- Development environment configured

### Deliverables

#### 0.1 Workspace Setup
```
tit/
├── Cargo.toml                 # Workspace root
├── crates/
│   ├── tit-core/             # Core types and orchestration
│   ├── tit-cli/              # CLI interface
│   └── tit-config/           # Configuration management
├── tests/
│   └── fixtures/
└── planning/
```

#### 0.2 Core Types
- [ ] ID types (FeatureId, IssueId, TaskId, ExecutionId, etc.)
- [ ] Entity structs (Feature, Issue, Task, Execution, Plan)
- [ ] Status enums with state machine validation
- [ ] Error types with thiserror
- [ ] Result type alias

#### 0.3 Configuration System
- [ ] TOML configuration parser
- [ ] Default configuration generation
- [ ] Environment variable overrides
- [ ] Configuration validation

#### 0.4 Basic CLI Skeleton
- [ ] Clap argument parsing
- [ ] Subcommand routing
- [ ] `tit init` command
- [ ] `tit version` command
- [ ] `tit help` command

#### 0.5 Logging & Diagnostics
- [ ] Tracing setup with log levels
- [ ] Structured logging output
- [ ] Debug mode for development

### Exit Criteria
- [ ] `cargo build` succeeds for all crates
- [ ] `cargo test` passes with >80% coverage on core types
- [ ] `tit init` creates configuration file
- [ ] CI pipeline configured and green

---

## Phase 1: Core Execution Loop (MVP)

**Goal:** Enable single-agent task execution with local persistence.

### Entry Criteria
- Phase 0 complete
- Claude Code CLI available and tested manually

### Deliverables

#### 1.1 Local Cache (SQLite)
- [ ] Database schema implementation
- [ ] Migration system
- [ ] Repository trait and implementation
- [ ] CRUD operations for all entities
- [ ] WAL mode and performance tuning

#### 1.2 AI Router (Single Agent)
- [ ] Agent trait definition
- [ ] ClaudeCodeAgent implementation
- [ ] Subprocess management with tokio::process
- [ ] Output parsing and extraction
- [ ] Timeout handling
- [ ] Exit code interpretation

#### 1.3 Context Manager (Basic)
- [ ] Token estimation (character-based initially)
- [ ] File content gathering
- [ ] Basic token budgeting
- [ ] Secret pattern scanning
- [ ] Content truncation

#### 1.4 Task Scheduler (Simple)
- [ ] In-memory task queue
- [ ] Sequential execution
- [ ] Status tracking
- [ ] Basic dependency handling

#### 1.5 Core Orchestrator
- [ ] Event bus setup (tokio::sync::mpsc)
- [ ] Task submission flow
- [ ] Execution coordination
- [ ] Result handling
- [ ] Error propagation

#### 1.6 CLI Commands (Core)
- [ ] `tit feature create <title>`
- [ ] `tit feature list`
- [ ] `tit issue create --feature <id> <title>`
- [ ] `tit issue list`
- [ ] `tit task create --issue <id> <title>`
- [ ] `tit run --task <id>`
- [ ] `tit status`
- [ ] `tit log [execution_id]`

### MVP Success Criteria
```bash
# User can:
$ tit init
$ tit feature create "Add authentication"
$ tit issue create --feature feat_xxx "Implement login endpoint"
$ tit task create --issue iss_xxx "Create auth module" --type implement
$ tit run --task tsk_xxx
# Claude Code executes and modifies files
$ tit status
# Shows execution result
```

### Exit Criteria
- [ ] End-to-end workflow completes successfully
- [ ] Task execution produces code changes
- [ ] State persists across CLI invocations
- [ ] Test coverage >75% on new code
- [ ] <100ms startup time
- [ ] <50MB memory baseline

---

## Phase 2: Multi-Agent Intelligence

**Goal:** Enable multiple agents with conflict resolution and planning.

### Entry Criteria
- Phase 1 complete
- Gemini CLI available for testing

### Deliverables

#### 2.1 Multi-Agent Support
- [ ] GeminiCliAgent implementation
- [ ] AiderAgent implementation (optional)
- [ ] Agent capability detection
- [ ] Agent selection logic
- [ ] Fallback chain execution

#### 2.2 Conflict Resolver
- [ ] Git conflict detection
- [ ] Conflict classification
- [ ] AI-assisted resolution
- [ ] Max-turns protection
- [ ] Checkpoint management
- [ ] Rollback functionality

#### 2.3 Plan Generator
- [ ] Plan entity and storage
- [ ] AI-generated plan creation
- [ ] Plan approval workflow
- [ ] Plan-to-task conversion
- [ ] Plan versioning

#### 2.4 Advanced Scheduling
- [ ] Dependency graph (petgraph)
- [ ] Topological sorting
- [ ] Concurrent execution
- [ ] Blocked task handling
- [ ] Priority queue

#### 2.5 Enhanced Context Manager
- [ ] tree-sitter integration
- [ ] Semantic code analysis
- [ ] Signature extraction
- [ ] Import/export tracking
- [ ] Smart file selection

#### 2.6 TOON Encoding
- [ ] TOON parser integration
- [ ] Encoding functions
- [ ] Decoding functions
- [ ] Context serialization
- [ ] Compression benchmarks

#### 2.7 CLI Commands (Extended)
- [ ] `tit plan generate --issue <id>`
- [ ] `tit plan show <id>`
- [ ] `tit plan approve <id>`
- [ ] `tit run --issue <id>` (all ready tasks)
- [ ] `tit run --concurrency <n>`
- [ ] `tit conflict list`
- [ ] `tit conflict resolve <id>`
- [ ] `tit rollback <checkpoint_id>`

### Exit Criteria
- [ ] Multiple agents can execute tasks
- [ ] Fallback works when primary agent fails
- [ ] Conflicts detected and resolved automatically
- [ ] Plans generated and approved
- [ ] Concurrent execution works correctly
- [ ] TOON reduces context size by >40%
- [ ] Test coverage >80%

---

## Phase 3: GitHub Integration

**Goal:** Full GitHub synchronization and pattern detection.

### Entry Criteria
- Phase 2 complete
- GitHub token available for testing

### Deliverables

#### 3.1 GitHub Client
- [ ] octocrab integration
- [ ] REST API operations
- [ ] GraphQL queries
- [ ] Pagination handling
- [ ] Rate limiting with governor

#### 3.2 ETag Caching
- [ ] Conditional request support
- [ ] Cache storage in SQLite
- [ ] Cache invalidation
- [ ] Hit rate tracking

#### 3.3 Sync Engine
- [ ] Issue import from GitHub
- [ ] Issue export to GitHub
- [ ] Bidirectional sync
- [ ] Conflict resolution
- [ ] Incremental updates

#### 3.4 Event Lake
- [ ] PR event capture
- [ ] Co-change tracking
- [ ] Hotspot detection
- [ ] Pattern storage

#### 3.5 Pattern Detection
- [ ] Review delay patterns
- [ ] Recurring fix patterns
- [ ] File coupling analysis
- [ ] Complexity hotspots
- [ ] Recommendation generation

#### 3.6 CLI Commands (GitHub)
- [ ] `tit sync [--pull|--push|--both]`
- [ ] `tit import <issue_number>`
- [ ] `tit patterns list`
- [ ] `tit patterns show <id>`
- [ ] `tit hotspots`

### Exit Criteria
- [ ] GitHub issues sync bidirectionally
- [ ] Rate limits respected (no 403s)
- [ ] ETag caching reduces API calls by >50%
- [ ] Patterns detected with >70% confidence
- [ ] Offline mode works after initial sync
- [ ] Test coverage >75%

---

## Phase 4: Polish & Production

**Goal:** Production-ready TUI, performance, and user experience.

### Entry Criteria
- Phase 3 complete
- User feedback collected

### Deliverables

#### 4.1 TUI Interface
- [ ] ratatui integration
- [ ] Dashboard view
- [ ] Feature list view
- [ ] Issue detail view
- [ ] Task detail view
- [ ] Execution log view
- [ ] Conflict resolution view
- [ ] Vim keybindings
- [ ] Theme support

#### 4.2 Performance Optimization
- [ ] Startup time <100ms
- [ ] Memory usage <50MB
- [ ] Database query optimization
- [ ] Lazy loading
- [ ] Caching improvements

#### 4.3 Error Handling
- [ ] User-friendly error messages
- [ ] Suggestions for common issues
- [ ] Recovery procedures
- [ ] Crash reporting (optional)

#### 4.4 Documentation
- [ ] README with quickstart
- [ ] Configuration reference
- [ ] CLI command reference
- [ ] Architecture documentation
- [ ] Contributing guide

#### 4.5 Distribution
- [ ] Cross-platform builds
- [ ] Homebrew formula
- [ ] Cargo installation
- [ ] GitHub releases
- [ ] Version checking

#### 4.6 CLI Commands (Polish)
- [ ] `tit tui` (launch TUI)
- [ ] `tit config edit`
- [ ] `tit cache stats`
- [ ] `tit cache clear`
- [ ] `tit doctor` (health check)
- [ ] Shell completions (bash, zsh, fish)

### Exit Criteria
- [ ] TUI fully functional
- [ ] All performance targets met
- [ ] Documentation complete
- [ ] Cross-platform builds working
- [ ] User acceptance testing passed
- [ ] Production deployment checklist complete

---

## Dependency Graph

```
Phase 0 ─────────────────────────────────────────────────────────────┐
│                                                                    │
├── 0.1 Workspace ──┬──► 0.2 Core Types ──┬──► 0.3 Config           │
│                   │                      │                         │
│                   └──► 0.4 CLI Skeleton ─┴──► 0.5 Logging         │
│                                                                    │
Phase 1 ─────────────────────────────────────────────────────────────┤
│                                                                    │
├── 1.1 Local Cache ──┬──► 1.4 Scheduler ──┬──► 1.5 Orchestrator    │
│                     │                     │                        │
├── 1.2 AI Router ────┤                     │                        │
│                     │                     │                        │
├── 1.3 Context Mgr ──┘                     └──► 1.6 CLI Commands   │
│                                                                    │
Phase 2 ─────────────────────────────────────────────────────────────┤
│                                                                    │
├── 2.1 Multi-Agent ──┬──► 2.2 Conflict Resolver                    │
│                     │                                              │
├── 2.3 Plan Gen ─────┼──► 2.4 Advanced Scheduling                  │
│                     │                                              │
├── 2.5 Enhanced Ctx ─┤                                              │
│                     │                                              │
├── 2.6 TOON ─────────┴──► 2.7 CLI Commands                         │
│                                                                    │
Phase 3 ─────────────────────────────────────────────────────────────┤
│                                                                    │
├── 3.1 GitHub Client ──┬──► 3.2 ETag Cache ──► 3.3 Sync Engine     │
│                       │                                            │
│                       └──► 3.4 Event Lake ──► 3.5 Patterns        │
│                                                                    │
├── 3.6 CLI Commands                                                 │
│                                                                    │
Phase 4 ─────────────────────────────────────────────────────────────┤
│                                                                    │
├── 4.1 TUI Interface                                                │
│                                                                    │
├── 4.2 Performance ──► 4.3 Error Handling ──► 4.4 Documentation    │
│                                                                    │
├── 4.5 Distribution ──► 4.6 CLI Commands                           │
│                                                                    │
└────────────────────────────────────────────────────────────────────┘
```

## Risk Mitigation by Phase

### Phase 0 Risks
| Risk | Mitigation |
|------|------------|
| Type design flaws | Prototype with tests first |
| Configuration complexity | Start minimal, extend later |

### Phase 1 Risks
| Risk | Mitigation |
|------|------------|
| Claude Code CLI changes | Abstract behind Agent trait |
| SQLite performance | Use WAL mode, add indexes |
| Token estimation accuracy | Allow margin, refine later |

### Phase 2 Risks
| Risk | Mitigation |
|------|------------|
| Conflict resolution loops | Max-turns hard limit |
| Agent incompatibility | Fallback chain |
| tree-sitter complexity | Incremental adoption |

### Phase 3 Risks
| Risk | Mitigation |
|------|------------|
| Rate limit exhaustion | Exponential backoff, ETag caching |
| Sync conflicts | Timestamp-based resolution |
| Pattern false positives | Confidence threshold tuning |

### Phase 4 Risks
| Risk | Mitigation |
|------|------------|
| TUI complexity | Start with read-only views |
| Cross-platform issues | CI matrix testing |
| Performance regression | Automated benchmarks |

## Milestone Checkpoints

### M1: Foundation Complete
- [ ] All Phase 0 items checked off
- [ ] CI pipeline green
- [ ] Core types documented

### M2: MVP Ready
- [ ] All Phase 1 items checked off
- [ ] End-to-end demo working
- [ ] Performance targets met

### M3: Intelligence Layer
- [ ] All Phase 2 items checked off
- [ ] Multi-agent switching works
- [ ] Conflict resolution tested

### M4: GitHub Connected
- [ ] All Phase 3 items checked off
- [ ] Full sync cycle demonstrated
- [ ] Patterns being detected

### M5: Production Ready
- [ ] All Phase 4 items checked off
- [ ] Documentation complete
- [ ] Distribution tested
- [ ] User feedback incorporated

## Version Planning

| Version | Phase | Focus |
|---------|-------|-------|
| 0.1.0 | Phase 0 | Initial structure |
| 0.2.0 | Phase 1 | MVP release |
| 0.3.0 | Phase 2 | Multi-agent |
| 0.4.0 | Phase 3 | GitHub integration |
| 1.0.0 | Phase 4 | Production release |
