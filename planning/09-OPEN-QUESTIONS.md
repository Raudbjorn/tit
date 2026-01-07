# Open Questions

## Overview

This document tracks unresolved design decisions, technical uncertainties, and questions requiring investigation or stakeholder input.

## Question Categories

- **A**: Architecture
- **D**: Design
- **T**: Technical
- **U**: UX/Usability
- **P**: Process

---

## High Priority Questions

### Q-001: Agent Selection Strategy

| Attribute | Value |
|-----------|-------|
| **ID** | Q-001 |
| **Category** | Design (D) |
| **Priority** | High |
| **Phase** | 2 |
| **Status** | Open |

**Question:**
How should TIT select which AI agent to use for a given task? Should it be purely user-configured, task-type based, or should TIT attempt to learn optimal agent-task mappings?

**Context:**
Different agents have different strengths:
- Claude Code: Strong at complex refactoring, architectural decisions
- Gemini CLI: Large context window (1M tokens), good for broad codebase analysis
- Aider: Fast iteration, lightweight changes

**Options:**
1. **User-configured default** - User picks preferred agent globally
2. **Task-type mapping** - Configure agent per task type (implement → Claude, review → Gemini)
3. **Adaptive selection** - Learn from success rates which agent works best for which patterns
4. **Complexity-based** - Estimate task complexity, use appropriate agent

**Recommendation:**
Start with option 2 (task-type mapping) as it's predictable and explainable, with option 4 as enhancement.

**Decision:** TBD

**Decision Maker:** Project maintainer

---

### Q-002: Sync Conflict Resolution

| Attribute | Value |
|-----------|-------|
| **ID** | Q-002 |
| **Category** | Design (D) |
| **Priority** | High |
| **Phase** | 3 |
| **Status** | Open |

**Question:**
When local state and GitHub state conflict (e.g., issue edited both locally and on GitHub), how should TIT resolve the conflict?

**Context:**
Scenarios:
- Issue title changed locally, different title on GitHub
- Issue closed locally but still open on GitHub
- New comments added on both sides

**Options:**
1. **Last-write-wins** - Most recent timestamp wins
2. **GitHub-wins** - GitHub is source of truth
3. **Local-wins** - Local changes take precedence
4. **Merge** - Attempt to merge changes, prompt user if unable
5. **User prompt** - Always ask user to resolve

**Recommendation:**
Option 4 (Merge) with fallback to option 5 (User prompt) for unresolvable conflicts.

**Decision:** TBD

**Decision Maker:** Project maintainer

---

### Q-003: Token Estimation Approach

| Attribute | Value |
|-----------|-------|
| **ID** | Q-003 |
| **Category** | Technical (T) |
| **Priority** | High |
| **Phase** | 1 |
| **Status** | Open |

**Question:**
What token estimation approach should TIT use? Simple character-based estimation, or proper tokenizer integration?

**Context:**
- Character-based: ~4 chars/token, simple but inaccurate
- tiktoken: OpenAI's tokenizer, accurate for GPT models
- Claude tokenizer: Different from tiktoken, not publicly available
- TOON has its own token counting

**Options:**
1. **Character-based** - 4 chars/token, simple, fast
2. **tiktoken** - Use OpenAI's tokenizer as approximation
3. **Hybrid** - Character-based with correction factor per agent
4. **Conservative** - Use most pessimistic estimate across agents

**Recommendation:**
Option 3 (Hybrid) - Start with character-based, apply agent-specific correction factors learned from actual usage.

**Decision:** TBD

**Decision Maker:** Technical lead

---

### Q-004: Checkpoint Storage Strategy

| Attribute | Value |
|-----------|-------|
| **ID** | Q-004 |
| **Category** | Technical (T) |
| **Priority** | Medium |
| **Phase** | 2 |
| **Status** | Open |

**Question:**
How should checkpoints for rollback be stored? Git refs, stash, or separate backup mechanism?

**Context:**
Requirements:
- Must be able to restore working directory state
- Should handle uncommitted changes
- Should not pollute git history
- Must work across TIT restarts

**Options:**
1. **Git refs only** - Use refs/tit/checkpoints/*, limited to committed state
2. **Git stash** - Use stash for uncommitted, refs for committed
3. **File backup** - Copy files to .tit/checkpoints/ directory
4. **Hybrid** - Git refs + file backup for modified files

**Recommendation:**
Option 2 (Git stash) - Leverages git's capabilities, handles both committed and uncommitted changes.

**Decision:** TBD

**Decision Maker:** Technical lead

---

### Q-005: TUI Framework Choice

| Attribute | Value |
|-----------|-------|
| **ID** | Q-005 |
| **Category** | Technical (T) |
| **Priority** | Medium |
| **Phase** | 4 |
| **Status** | Open |

**Question:**
Should TIT use ratatui directly, or a higher-level framework like tui-realm or cursive?

**Context:**
- ratatui: Low-level, full control, more code to write
- tui-realm: Component-based, built on ratatui
- cursive: Different paradigm, dialog-based

**Options:**
1. **ratatui** - Direct use, maximum flexibility
2. **tui-realm** - Component model, less boilerplate
3. **cursive** - Different approach, may not fit

**Recommendation:**
Option 1 (ratatui) - Direct control, well-documented, most examples available.

**Decision:** TBD

**Decision Maker:** TUI module owner

---

## Medium Priority Questions

### Q-006: Plan Format

| Attribute | Value |
|-----------|-------|
| **ID** | Q-006 |
| **Category** | Design (D) |
| **Priority** | Medium |
| **Phase** | 2 |
| **Status** | Open |

**Question:**
What format should plans be stored in for human readability and machine parseability?

**Options:**
1. **YAML** - Human readable, widely supported
2. **TOML** - Consistent with config, Rust-friendly
3. **JSON** - Universal, but verbose
4. **Markdown** - Most human-friendly, needs structured parsing
5. **TOON** - Compact, but less readable

**Recommendation:**
Option 1 (YAML) for storage/display, convert to TOON for context window.

**Decision:** TBD

---

### Q-007: Event Persistence

| Attribute | Value |
|-----------|-------|
| **ID** | Q-007 |
| **Category** | Architecture (A) |
| **Priority** | Medium |
| **Phase** | 3 |
| **Status** | Open |

**Question:**
Should all events be persisted to the event lake, or only specific event types?

**Context:**
- Full persistence: Complete audit trail, larger storage
- Selective: Only pattern-relevant events, smaller footprint
- Concerns: Privacy, storage growth, query performance

**Options:**
1. **All events** - Complete history
2. **Configurable filter** - User chooses what to persist
3. **Pre-defined set** - Only events needed for patterns
4. **Tiered** - Recent events in full, older events summarized

**Recommendation:**
Option 3 (Pre-defined set) for MVP, evolve to option 2 (Configurable) later.

**Decision:** TBD

---

### Q-008: Multi-Repository Support

| Attribute | Value |
|-----------|-------|
| **ID** | Q-008 |
| **Category** | Architecture (A) |
| **Priority** | Medium |
| **Phase** | Future |
| **Status** | Open |

**Question:**
Should TIT support multiple repositories from a single instance?

**Context:**
Use cases:
- Monorepo with subprojects
- Related microservices
- Cross-repo dependencies

**Options:**
1. **Single repo only** - One TIT instance per repo
2. **Multi-repo** - Single instance manages multiple repos
3. **Federation** - Multiple instances with shared pattern data

**Recommendation:**
Option 1 (Single repo) for MVP. Design for future option 3 compatibility.

**Decision:** TBD

---

### Q-009: Plugin Architecture

| Attribute | Value |
|-----------|-------|
| **ID** | Q-009 |
| **Category** | Architecture (A) |
| **Priority** | Medium |
| **Phase** | Future |
| **Status** | Open |

**Question:**
Should TIT support plugins for custom agents, patterns, or integrations?

**Context:**
Potential plugins:
- Custom AI agents
- Additional VCS providers (GitLab, Bitbucket)
- Custom pattern detectors
- Notification integrations

**Options:**
1. **No plugins** - All functionality built-in
2. **Rust plugins** - Dynamic libraries (.so/.dylib)
3. **WASM plugins** - Sandboxed, portable
4. **Script plugins** - Lua/Python for simple extensions
5. **External process** - Communicate via stdin/stdout

**Recommendation:**
Option 1 (No plugins) for MVP. Design traits to allow future option 5 (External process).

**Decision:** TBD

---

### Q-010: Execution Isolation

| Attribute | Value |
|-----------|-------|
| **ID** | Q-010 |
| **Category** | Technical (T) |
| **Priority** | Medium |
| **Phase** | 2 |
| **Status** | Open |

**Question:**
Should agent executions run in isolated environments (containers, temp directories)?

**Context:**
Trade-offs:
- Isolation: Safer, reproducible, slower
- Direct: Faster, simpler, risk of interference

**Options:**
1. **Direct execution** - Run in current working directory
2. **Temp directory** - Copy relevant files, run in temp
3. **Container** - Full isolation via Docker/Podman
4. **Configurable** - User chooses isolation level

**Recommendation:**
Option 1 (Direct) for MVP with checkpoint safety net. Option 4 for future.

**Decision:** TBD

---

## Low Priority Questions

### Q-011: Telemetry/Analytics

| Attribute | Value |
|-----------|-------|
| **ID** | Q-011 |
| **Category** | Design (D) |
| **Priority** | Low |
| **Phase** | Future |
| **Status** | Open |

**Question:**
Should TIT collect anonymous usage telemetry?

**Options:**
1. **No telemetry** - Privacy-first
2. **Opt-in telemetry** - User must enable
3. **Opt-out telemetry** - Enabled by default, can disable

**Recommendation:**
Option 1 (No telemetry) or strict Option 2 (Opt-in only).

**Decision:** TBD

---

### Q-012: License Choice

| Attribute | Value |
|-----------|-------|
| **ID** | Q-012 |
| **Category** | Process (P) |
| **Priority** | Low |
| **Phase** | 0 |
| **Status** | Open |

**Question:**
What license should TIT use?

**Options:**
1. **MIT** - Permissive, business-friendly
2. **Apache 2.0** - Permissive with patent protection
3. **GPL v3** - Copyleft, ensures openness
4. **AGPL v3** - Copyleft including network use
5. **Dual license** - MIT/Apache dual license

**Recommendation:**
Option 5 (MIT/Apache dual) - Common in Rust ecosystem.

**Decision:** TBD

---

### Q-013: Documentation Platform

| Attribute | Value |
|-----------|-------|
| **ID** | Q-013 |
| **Category** | Process (P) |
| **Priority** | Low |
| **Phase** | 4 |
| **Status** | Open |

**Question:**
Where should TIT documentation be hosted?

**Options:**
1. **GitHub README + Wiki**
2. **mdBook** - Rust-native, GitHub Pages
3. **Docusaurus** - React-based, feature-rich
4. **GitBook** - Hosted, easy editing
5. **Notion** - Easy collaboration

**Recommendation:**
Option 2 (mdBook) - Fits Rust ecosystem, simple, can host on GitHub Pages.

**Decision:** TBD

---

## Resolved Questions

### Q-R001: Primary Programming Language

| Attribute | Value |
|-----------|-------|
| **ID** | Q-R001 |
| **Category** | Technical (T) |
| **Priority** | High |
| **Phase** | 0 |
| **Status** | Resolved |

**Question:**
What programming language should TIT be written in?

**Resolution:**
Rust - For performance (sub-100ms startup), safety, and strong async support.

**Decided:** 2024-01-15

---

### Q-R002: Database Choice

| Attribute | Value |
|-----------|-------|
| **ID** | Q-R002 |
| **Category** | Technical (T) |
| **Priority** | High |
| **Phase** | 1 |
| **Status** | Resolved |

**Question:**
What database should TIT use for local cache?

**Resolution:**
SQLite - Zero-configuration, single-file, excellent Rust support via sqlx.

**Decided:** 2024-01-15

---

### Q-R003: CLI Framework

| Attribute | Value |
|-----------|-------|
| **ID** | Q-R003 |
| **Category** | Technical (T) |
| **Priority** | Medium |
| **Phase** | 0 |
| **Status** | Resolved |

**Question:**
Which CLI argument parsing framework to use?

**Resolution:**
Clap v4 - De facto standard for Rust CLIs, derive macros, shell completions.

**Decided:** 2024-01-15

---

## Question Template

```markdown
### Q-XXX: [Question Title]

| Attribute | Value |
|-----------|-------|
| **ID** | Q-XXX |
| **Category** | [A/D/T/U/P] |
| **Priority** | [High/Medium/Low] |
| **Phase** | [Phase number] |
| **Status** | [Open/In Discussion/Resolved] |

**Question:**
[Clear statement of the question]

**Context:**
[Background information, constraints, considerations]

**Options:**
1. **Option A** - [Description]
2. **Option B** - [Description]
3. **Option C** - [Description]

**Recommendation:**
[If any, with rationale]

**Decision:** [TBD/Selected option]

**Decision Maker:** [Role/Person]
```
