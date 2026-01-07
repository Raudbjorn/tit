# tit-skills

Claude Code Skills and MCP server implementation for TIT.

## Overview

Provides a tiered tool system for context-aware AI interactions, implementing the Model Context Protocol (MCP) for Claude Code integration.

## Tool Tiers

The tiered system enables progressive context disclosure:

| Tier | Token Budget | Use Case |
|------|-------------|----------|
| INDEX | ~10-20 | List available resources |
| PEEK | ~30-100 | Get metadata without content |
| FETCH | ~50-500 | Get specific content |
| FULL | 500-5000+ | Complete data (requires justification) |

```rust
use tit_skills::ToolTier;

let tier = ToolTier::Fetch;
let (min, max) = tier.token_budget(); // (50, 500)
assert!(!tier.requires_justification());

let full = ToolTier::Full;
assert!(full.requires_justification()); // FULL tier requires explanation
```

## Skill Definition

```rust
use tit_skills::{Skill, ToolDefinition, ToolTier};

let skill = Skill {
    name: "tit".to_string(),
    description: "Terminal Issue Tracker skill".to_string(),
    instructions: "Use tiered tools to gather context efficiently...".to_string(),
    tools: vec![
        ToolDefinition {
            name: "tit_list_features".to_string(),
            description: "List all features (INDEX tier)".to_string(),
            tier: ToolTier::Index,
            input_schema: serde_json::json!({ /* ... */ }),
        },
        // ...
    ],
};
```

## MCP Server

```rust
use tit_skills::{McpServer, ToolRequest};

let mut server = McpServer::new();
server.register_skill(tit_skill());

// List available tools
let tools = server.list_tools();

// Handle tool request
let request = ToolRequest {
    name: "tit_list_features".to_string(),
    arguments: HashMap::new(),
    justification: None,
};
let response = server.handle_request(request).await?;
```

## Design Philosophy

**Quality-First Context Management**:
- Output Quality > Latency > Cost
- Skills teach *how* to behave, not inject data
- Tools are pull-based (agent requests what it needs)
- FULL tier requires justification to prevent token waste

## License

MIT OR Apache-2.0
