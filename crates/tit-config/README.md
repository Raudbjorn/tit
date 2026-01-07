# tit-config

Configuration management for TIT.

## Overview

Handles loading, validation, and management of TIT configuration from TOML files.

## Configuration Schema

```toml
[general]
name = "my-project"           # Optional project name
log_level = "info"            # Log level: trace, debug, info, warn, error
data_dir = ".tit"             # Data directory path

[agents]
default_agent = "claude_code" # Default AI agent
default_timeout_secs = 300    # Execution timeout in seconds

[cache]
db_path = ".tit/cache.db"     # SQLite database path
max_size_mb = 500             # Maximum cache size in MB
```

## Usage

```rust
use tit_config::Config;

// Load from default location (tit.toml or ~/.tit/config.toml)
let config = Config::load()?;

// Load from specific path
let config = Config::load_from("./my-config.toml".into())?;

// Save configuration
config.save()?;
```

## File Locations

The configuration system searches for files in this order:
1. Explicit path if provided
2. `tit.toml` in the current directory
3. `~/.tit/config.toml`

If no configuration file is found, default values are used.

## License

MIT OR Apache-2.0
