# tit-cli

Command-line interface for TIT.

## Overview

The main CLI binary for TIT, providing one-shot commands for task management, GitHub integration, and AI orchestration.

## Commands

```bash
# Initialize TIT in the current directory
tit init [--local-only]

# Show current status
tit status [--detailed]

# Show version information
tit version
```

## Options

- `-v, --verbose`: Increase logging verbosity (can be repeated)
- `-q, --quiet`: Suppress non-error output
- `-c, --config <PATH>`: Path to configuration file

## Configuration

The CLI looks for configuration in:
1. Path specified via `--config`
2. `tit.toml` in the current directory
3. `~/.tit/config.toml`

## Examples

```bash
# Initialize with verbose output
tit -v init

# Get detailed status
tit status --detailed

# Use a specific config file
tit --config ./my-config.toml status
```

## License

MIT OR Apache-2.0
