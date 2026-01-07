# TIT - Terminal Issue Tracker

A Rust-based TUI+CLI tool that orchestrates multiple AI coding assistants to automate software development workflows.

## Overview

TIT aggregates GitHub issues into semantic "features" and manages them through intelligent AI delegation, minimizing human oversight while maintaining quality gates. Unlike existing tools that operate at the individual issue level, TIT treats GitHub PRs and issues as a *dataset*, enabling cross-PR pattern detection and proactive development assistance.

### Core Innovation

- **CLI-First AI Interaction**: All LLM interactions via CLI subprocesses (`claude`, `gemini`), not API calls
- **Feature-Level Orchestration**: Issue-to-Feature clustering with semantic grouping
- **Context-Aware Routing**: Intelligent task routing based on complexity, agent strengths, and cost
- **Quality-First Context Management**: Tiered tool system (INDEX → PEEK → FETCH → FULL) for optimal token usage

## Features

- **Task DAG Orchestration**: Build and execute dependency-aware task graphs
- **Multi-AI Pipeline**: Support for Claude Code, Gemini CLI, and Aider with automatic failover
- **GitHub Integration**: Full GitHub API integration with rate limiting and ETag caching
- **Local SQLite Cache**: Offline-capable with persistent storage for all entities
- **Rich TUI**: Interactive terminal UI for monitoring and intervention
- **Secret Scanning**: Automatic detection and redaction of sensitive data
- **Conflict Resolution**: Semantic and merge conflict detection with rollback support

## Architecture

```
tit/
├── Cargo.toml                 # Workspace root
├── crates/
│   ├── tit-core/              # Domain models, traits, state machines
│   ├── tit-cli/               # CLI binary
│   ├── tit-config/            # Configuration management
│   ├── tit-cache/             # SQLite persistence layer
│   ├── tit-ai/                # AI agent router and subprocess management
│   ├── tit-context/           # Context assembly and token budgeting
│   ├── tit-scheduler/         # Task scheduling and orchestration
│   ├── tit-github/            # GitHub API client
│   ├── tit-conflict/          # Conflict detection and resolution
│   ├── tit-tui/               # Terminal UI
│   ├── tit-patterns/          # Secret detection patterns
│   └── tit-skills/            # Claude Code Skills and MCP server
└── planning/                  # Design documents
```

## Installation

```bash
# Clone the repository
git clone https://github.com/Raudbjorn/tit.git
cd tit

# Build in release mode
cargo build --release

# Install to PATH
cargo install --path crates/tit-cli
```

## Quick Start

```bash
# Initialize TIT in your project
tit init

# Check status
tit status

# Run a task from a GitHub issue
tit run issue-123

# Launch interactive TUI
tit-tui
```

## Configuration

TIT uses a TOML configuration file at `~/.tit/config.toml` or `tit.toml` in your project root:

```toml
[general]
log_level = "info"
data_dir = ".tit"

[agents]
default_agent = "claude_code"
default_timeout_secs = 300

[cache]
db_path = ".tit/cache.db"
max_size_mb = 500
```

## Design Principles

1. **Offline-First**: Local SQLite cache enables work without connectivity
2. **Event-Driven Core**: Async message passing, not blocking calls
3. **Plugin Architecture**: AI providers and VCS providers are swappable traits
4. **Observability from Day 1**: Tracing, metrics, structured logging built-in
5. **Graceful Degradation**: If Claude is down, fall back to Gemini automatically

## Technology Stack

| Component | Choice |
|-----------|--------|
| Language | Rust 2024 Edition |
| Async Runtime | Tokio |
| GitHub API | octocrab |
| Local Git | gix |
| TUI | ratatui + crossterm |
| Database | SQLite via sqlx |
| Rate Limiting | governor |
| CLI Parsing | clap |

## Development

```bash
# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run -p tit-cli -- status

# Check lints
cargo clippy --all-targets

# Format code
cargo fmt
```

## License

MIT OR Apache-2.0

## Contributing

Contributions are welcome! Please see the planning documents in `planning/` for architectural context before making significant changes.
