# tit-conflict

Conflict detection and resolution for TIT.

## Overview

Handles merge conflicts, semantic conflicts, and rollback strategies when multiple agents work on overlapping code.

## Conflict Types

```rust
use tit_conflict::ConflictType;

ConflictType::Merge     // Git merge conflicts (textual)
ConflictType::Semantic  // Logical incompatibility
ConflictType::Build     // Compilation errors
ConflictType::Test      // Test failures
```

## Resolution Strategies

```rust
use tit_conflict::ResolutionStrategy;

ResolutionStrategy::AcceptOurs    // Keep our changes
ResolutionStrategy::AcceptTheirs  // Keep their changes
ResolutionStrategy::MergeBoth     // Combine both
ResolutionStrategy::Manual        // Human intervention required
ResolutionStrategy::Rollback      // Revert to checkpoint
```

## Conflict Detection

```rust
use tit_conflict::ConflictResolver;

let resolver = ConflictResolver::new(3); // Max 3 resolution attempts

// Detect merge conflict markers
let markers = resolver.detect_conflicts(file_content);
for marker in markers {
    println!("Conflict at lines {}-{}", marker.start_line, marker.end_line);
}
```

## Checkpoints

Checkpoints enable safe rollback:

```rust
use tit_conflict::Checkpoint;

let checkpoint = Checkpoint {
    id: CheckpointId::new(),
    commit_sha: "abc123...".to_string(),
    description: "Before auth refactor".to_string(),
    created_at: timestamp,
};
```

## Usage

```rust
use tit_conflict::{Conflict, ConflictResolver, ResolutionStrategy};

let conflict = Conflict {
    id: ConflictId::new(),
    conflict_type: ConflictType::Merge,
    file_path: "src/auth.rs".into(),
    line_range: Some((45, 67)),
    description: "Conflicting changes to login logic".to_string(),
    executions: vec![exec1, exec2],
};

// Attempt automatic resolution
match resolver.auto_resolve(&conflict, ResolutionStrategy::MergeBoth) {
    Ok(resolution) => {
        if resolution.needs_review {
            println!("Auto-resolved but needs human review");
        }
    }
    Err(_) => {
        println!("Manual resolution required");
    }
}
```

## License

MIT OR Apache-2.0
