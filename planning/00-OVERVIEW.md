# TIT (Terminal Issue Tracker) — Project Overview

## Executive Summary

TIT is a Rust-based TUI+CLI tool that orchestrates multiple AI coding assistants (Claude Code, Gemini CLI, Antigravity) to automate and improve software development workflows. Unlike existing tools that operate at the individual issue level, TIT aggregates related issues into semantic "features" and manages them through intelligent AI delegation, minimizing human oversight while maintaining quality gates.

**Core Innovation**: Treat GitHub PRs and issues as a *dataset*, not isolated events. By building a local "event lake" and using cross-PR pattern detection, TIT becomes a proactive development partner rather than a reactive script runner.

---

## Problem Statement

### Current Pain Points

| Pain Point | Impact | TIT Solution |
|------------|--------|--------------|
| **Oversight Burden** | Current 2-step PLANNING→DEVELOPMENT requires constant human supervision | State machine-driven orchestration with strategic checkpoints |
| **Time Inefficiency** | Small tasks feel like overkill, large tasks lack visibility | Adaptive task sizing with intelligent routing |
| **PR Accumulation** | Generated PRs pile up without intelligent aggregation | Feature-level PR bundling and cross-PR pattern detection |
| **Granularity Mismatch** | Tools work at issue-level, developers think in features | Issue→Feature clustering with semantic grouping |
| **Context Management** | No systematic way to compress/manage LLM context windows | TOON format + tree-sitter semantic pruning |
| **Agent Coordination** | Multiple LLMs can conflict, waste tokens, or create feedback loops | Max-turns protection, reviewer debouncing, cost gates |

---

## Vision

```
┌─────────────────────────────────────────────────────────────────────────┐
│                                                                         │
│    Developer                      TIT                    AI Assistants  │
│    ─────────                      ───                    ─────────────  │
│                                                                         │
│    "Ship user auth"  ────────►  ┌─────────────┐                         │
│                                 │ ORCHESTRATOR │                         │
│                                 │  - Features  │  ────► Claude Code     │
│    ◄──── Progress TUI ─────────│  - Tasks     │  ────► Gemini CLI      │
│                                 │  - Context   │  ────► Antigravity     │
│    ◄──── Review Inbox ─────────│  - Routing   │                         │
│                                 │  - Patterns  │  ◄──── GitHub API      │
│    "Approve / Intervene" ──────│              │                         │
│                                 └─────────────┘                         │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### Design Principles

1. **CLI-First AI Interaction**: All LLM interactions via CLI subprocesses (`claude`, `gemini`), not API calls
2. **Offline-First**: Local SQLite cache enables work without connectivity
3. **Event-Driven Core**: Async message passing, not blocking calls
4. **Plugin Architecture**: AI providers and VCS providers are swappable traits
5. **Observability from Day 1**: Tracing, metrics, structured logging built-in
6. **Graceful Degradation**: If Claude is down, fall back to Gemini automatically

---

## Key Features

### Phase 1: Foundation (MVP)
- **Task DAG Orchestration**: Build and execute dependency-aware task graphs
- **Single-AI Pipeline**: Claude Code integration via subprocess
- **GitHub Integration**: octocrab + rate limiting + ETag caching
- **Local Cache**: SQLite for issues, PRs, executions, checkpoints
- **Basic TUI**: Task list, execution monitor, keybindings

### Phase 2: Multi-AI
- **AI Router**: Intelligent routing between Claude, Gemini, Antigravity
- **Fallback Chains**: Automatic failover when primary AI unavailable
- **Cost Tracking**: Token/dollar budget per provider

### Phase 3: Intelligence
- **Context Manager**: TOON compression + tree-sitter semantic pruning
- **Feature Aggregation**: Issue→Feature clustering
- **Cross-PR Pattern Detection**: Hotspots, flake radar, review theme mining
- **Conflict Resolution**: Semantic conflicts, merge conflicts, rollback

### Phase 4: Polish
- **Full TUI**: Split-screen views, diff viewer, inline comments
- **Daemon Mode**: Webhook receiver + background monitoring
- **PR Analytics**: Time-to-merge, hotspot heatmaps, reviewer load

---

## Success Criteria

### Functional Requirements

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| FR-01 | Single-AI task execution | Execute task via Claude CLI, capture output, apply changes |
| FR-02 | Multi-AI routing | Route tasks to optimal AI based on task profile |
| FR-03 | GitHub sync | Fetch/cache issues, PRs, comments with ETag caching |
| FR-04 | Context compression | Reduce context size by 40-60% via TOON encoding |
| FR-05 | Task DAG execution | Execute tasks respecting dependencies, parallel where possible |
| FR-06 | Conflict detection | Detect merge and semantic conflicts before they break builds |
| FR-07 | TUI interaction | Navigate tasks, view logs, intervene/approve via keyboard |
| FR-08 | Offline operation | Full functionality with cached data when offline |

### Non-Functional Requirements

| ID | Requirement | Target |
|----|-------------|--------|
| NFR-01 | Startup time | < 100ms cold start |
| NFR-02 | Memory baseline | < 50MB at idle |
| NFR-03 | Rate limit compliance | Zero secondary rate limit hits under normal operation |
| NFR-04 | Crash recovery | Resume from last checkpoint after unexpected termination |
| NFR-05 | Accessibility | TUI compatible with screen readers |

### Exit Criteria for Each Phase

**Phase 0 (Foundation)**:
- [ ] `cargo build` succeeds for all workspace members
- [ ] CI pipeline passes (clippy, fmt, test)
- [ ] SQLite migrations apply cleanly

**Phase 1 (GitHub Core)**:
- [ ] Can fetch and cache 100 PRs without rate limit issues
- [ ] ETag caching reduces API calls by >50%
- [ ] Snapshot tests pass for API responses

**Phase 2 (Single-AI Pipeline)**:
- [ ] Execute simple task via Claude CLI
- [ ] Stream output to terminal in real-time
- [ ] Apply generated changes to local repository

**Phase 3 (Multi-AI)**:
- [ ] Route tasks to appropriate AI based on scoring
- [ ] Fallback from Claude to Gemini on timeout
- [ ] Cost tracking accurate to within 10%

**Phase 4+ (Advanced)**:
- [ ] TUI renders correctly in 80x24 terminal
- [ ] Cross-PR pattern detection identifies known hotspots
- [ ] Feature aggregation groups related issues correctly

---

## Technology Stack

| Component | Choice | Rationale |
|-----------|--------|-----------|
| Language | Rust 2021 | Performance, safety, ecosystem |
| Async Runtime | Tokio | Industry standard, process spawning support |
| GitHub API | octocrab + graphql_client | Best Rust GitHub library |
| Local Git | gix | Faster than git2, pure Rust |
| TUI | ratatui + crossterm | Mature, cross-platform |
| Database | SQLite via sqlx | Embedded, zero-config, migrations |
| Context Compression | TOON format | 40-60% token savings |
| Code Parsing | tree-sitter | Language-agnostic AST |
| Rate Limiting | governor | Token bucket, production-ready |
| CLI Parsing | clap | Derive macros, env support |
| Error Handling | anyhow + thiserror | Idiomatic Rust patterns |
| Observability | tracing + tracing-appender | Structured logging, spans |

---

## Workspace Structure

```
tit/
├── Cargo.toml                 # Workspace root
├── crates/
│   ├── tit-core/              # Domain models, traits, utilities
│   ├── tit-cli/               # CLI binary (one-shot commands)
│   ├── tit-tui/               # TUI binary (interactive mode)
│   ├── tit-agents/            # AI agent abstractions + subprocess management
│   └── tit-github/            # GitHub API client, caching, pagination
├── planning/                  # This directory
├── resources/                 # Reference docs, library sources
└── tests/                     # Integration tests
```

---

## Stakeholders

| Role | Responsibilities |
|------|-----------------|
| **Developer (User)** | Use TIT to manage development workflow, approve checkpoints |
| **AI Assistants** | Execute tasks, provide code changes, reviews |
| **GitHub** | Source of truth for issues, PRs, reviews |
| **TIT Orchestrator** | Route tasks, manage state, compress context |

---

## Constraints

- **Platforms**: Linux (primary), macOS (secondary)
- **Dependencies**: Prefer well-maintained, minimal crates
- **Performance**: Sub-100ms startup, <50MB memory baseline
- **Security**: No secrets sent to LLMs, audit trail for mutations

---

## Document Index

| Document | Purpose |
|----------|---------|
| [01-ARCHITECTURE.md](./01-ARCHITECTURE.md) | System architecture, component diagram, data flow |
| [02-DOMAIN-MODEL.md](./02-DOMAIN-MODEL.md) | Core entities, relationships, state machines |
| [03-MODULES/](./03-MODULES/) | Detailed specs for each major module |
| [04-DATA-SCHEMAS.md](./04-DATA-SCHEMAS.md) | SQLite tables, JSON structures, config formats |
| [05-API-CONTRACTS.md](./05-API-CONTRACTS.md) | Internal APIs, CLI interface, TUI commands |
| [06-TESTING-STRATEGY.md](./06-TESTING-STRATEGY.md) | Unit, integration, snapshot, property-based tests |
| [07-IMPLEMENTATION-PHASES.md](./07-IMPLEMENTATION-PHASES.md) | Phased rollout with milestones |
| [08-RISK-REGISTER.md](./08-RISK-REGISTER.md) | Known risks, mitigations, contingencies |
| [09-OPEN-QUESTIONS.md](./09-OPEN-QUESTIONS.md) | Decisions deferred, research needed |
| [10-TASK-BREAKDOWN.md](./10-TASK-BREAKDOWN.md) | Atomic, de-coupled tasks ready for development |
| [cargo_workspace.toml](./cargo_workspace.toml) | Workspace definition with feature flags |

---

## Glossary

| Term | Definition |
|------|------------|
| **Feature** | Aggregate of related issues; the unit of work developers think in |
| **Task** | Atomic unit of work assigned to an AI; derived from Issue |
| **Execution** | A Task being worked on; has state machine (Pending→Running→Done) |
| **Agent** | An AI assistant (Claude Code, Gemini CLI) invoked via CLI subprocess |
| **Context** | The information sent to an AI for a task; compressed via TOON |
| **TOON** | Token-Oriented Object Notation; 40-60% more efficient than JSON |
| **Checkpoint** | Saved state enabling resume after crash or interruption |
| **Event Lake** | SQLite tables storing normalized PR/issue/comment events |
| **Hotspot** | File/directory with unusually high churn or review density |
| **Semantic Conflict** | Code that compiles but has incompatible behavioral changes |
