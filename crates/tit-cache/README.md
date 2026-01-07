# tit-cache

Local SQLite cache and persistence layer for TIT.

## Overview

Provides persistent storage for features, issues, tasks, executions, and other TIT entities using SQLite. Enables offline operation and efficient data access.

## Features

- SQLite-based persistent storage
- Entity CRUD operations
- Query builders for complex lookups
- Transaction support
- Migration management

## Schema

The cache stores:
- Features and their metadata
- Issues linked to features
- Tasks derived from issues
- Execution history and outputs
- Checkpoints for crash recovery
- GitHub entity cache (PRs, comments, reviews)

## Usage

```rust
use tit_cache::{Cache, CacheConfig};

// Open or create cache
let cache = Cache::open(&config).await?;

// Store entities
cache.save_feature(&feature).await?;

// Query entities
let features = cache.list_features(FeatureStatus::Active).await?;
```

## Configuration

```toml
[cache]
db_path = ".tit/cache.db"
max_size_mb = 500
```

## License

MIT OR Apache-2.0
