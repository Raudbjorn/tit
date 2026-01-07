# tit-context

Context management and token budgeting for TIT.

## Overview

Handles assembly of context windows for AI agents, including:
- Token estimation and budgeting
- File content gathering
- Secret scanning and redaction
- Semantic code analysis (with tree-sitter)

## Token Budgeting

Context is assembled within a configurable token budget:

```rust
use tit_context::TokenBudget;

let budget = TokenBudget {
    total: 128_000,
    instruction: 2_000,
    primary_file: 16_000,
    related_files: 32_000,
    documentation: 8_000,
    history: 4_000,
    reserved: 8_000,
};
```

## Context Sections

Content is organized into prioritized sections:

```rust
use tit_context::{ContextSection, ContextPriority};

// Critical sections are always included
let instruction = ContextSection {
    name: "instructions".to_string(),
    priority: ContextPriority::Critical,
    content: "Fix the authentication bug...".to_string(),
    token_count: estimate_tokens(&content),
    source: ContextSource::Generated { generator: "tit".to_string() },
};
```

### Priority Levels

- **Critical**: Must include (instructions, primary file)
- **High**: Should include (related files, recent changes)
- **Medium**: Include if space (documentation, examples)
- **Low**: Defer (historical context)

## Token Estimation

```rust
use tit_context::estimate_tokens;

let content = "function foo() { return 42; }";
let tokens = estimate_tokens(content); // ~7 tokens
```

## Features

- `tree-sitter`: Enable semantic code analysis for intelligent pruning

## License

MIT OR Apache-2.0
