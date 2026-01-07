# tit-core

Core domain models, traits, and utilities for TIT.

## Overview

This crate provides the foundational types and abstractions used throughout the TIT workspace:

- **Entity IDs**: Type-safe, ULID-based identifiers for all entities
- **Status Enums**: State machine definitions with valid transition rules
- **Error Types**: Comprehensive error hierarchy using thiserror
- **Event Types**: Internal event bus message definitions

## Key Types

### Entity IDs

All entities use type-safe wrapper IDs with ULID generation:

```rust
use tit_core::{FeatureId, IssueId, TaskId, ExecutionId};

let feature = FeatureId::new();  // feat_01HXYZ...
let issue = IssueId::new();      // iss_01HXYZ...
let task = TaskId::new();        // tsk_01HXYZ...
let exec = ExecutionId::new();   // exec_01HXYZ...
```

### Status State Machines

Each status enum enforces valid state transitions:

```rust
use tit_core::{TaskStatus, ExecutionStatus};

let status = TaskStatus::Pending;
assert!(status.can_transition_to(&TaskStatus::InProgress));
assert!(!status.can_transition_to(&TaskStatus::Completed)); // Must be InProgress first
```

### Events

The event system enables loose coupling between components:

```rust
use tit_core::Event;

match event {
    Event::TaskCreated { task_id, feature_id } => { /* ... */ }
    Event::ExecutionCompleted { execution_id, status, .. } => { /* ... */ }
    _ => {}
}
```

## Features

This crate has no optional features - it provides the core types required by all other crates.

## License

MIT OR Apache-2.0
