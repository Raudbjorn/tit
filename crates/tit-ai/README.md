# tit-ai

AI agent router and subprocess management for TIT.

## Overview

Provides the Agent trait and implementations for various AI coding assistants, managing them as CLI subprocesses rather than API calls.

## Supported Agents

- **Claude Code**: Primary agent for complex reasoning and multi-file refactoring
- **Gemini CLI**: Fast iteration, documentation, and simple features
- **Aider**: Git-aware coding assistant

## Features

- Agent health checking and automatic failover
- Task-based agent selection using scoring
- Subprocess lifecycle management
- Output streaming and parsing
- Timeout handling and cancellation

## Usage

```rust
use tit_ai::{Agent, AgentType, AgentRequest};
use std::time::Duration;

// Create request
let request = AgentRequest {
    execution_id: ExecutionId::new(),
    prompt: "Fix the bug in auth.rs".to_string(),
    working_dir: PathBuf::from("."),
    timeout: Duration::from_secs(300),
    env_vars: HashMap::new(),
};

// Execute via agent
let response = agent.execute(request).await?;

println!("Output: {}", response.output);
println!("Files modified: {:?}", response.files_modified);
```

## Agent Capabilities

```rust
let caps = agent.capabilities();
println!("Max context: {} tokens", caps.max_context_tokens);
println!("Can edit files: {}", caps.supports_file_editing);
println!("Can execute code: {}", caps.supports_code_execution);
```

## Feature Flags

- `claude` (default): Enable Claude Code agent
- `gemini`: Enable Gemini CLI agent
- `aider`: Enable Aider agent
- `all-agents`: Enable all agents

## License

MIT OR Apache-2.0
