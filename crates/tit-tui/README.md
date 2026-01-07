# tit-tui

Terminal User Interface for TIT.

## Overview

Provides a rich terminal UI using ratatui for monitoring and interacting with TIT operations.

## Views

- **Dashboard**: Overview of current state
- **Features**: Feature list and management
- **Issues**: Issue tracking
- **Tasks**: Task queue and status
- **Executions**: Execution logs and output
- **Agents**: AI agent status and health
- **Help**: Keyboard shortcuts and commands

## Keybindings

| Key | Action |
|-----|--------|
| `d` | Dashboard view |
| `f` | Features view |
| `i` | Issues view |
| `t` | Tasks view |
| `e` | Executions view |
| `a` | Agents view |
| `?` | Help view |
| `q` | Quit |
| `Esc` | Back to Dashboard |

## Usage

```rust
use tit_tui::{App, View, KeyEvent};

let mut app = App::new();

// Handle keyboard input
app.handle_key(KeyEvent::Char('f')); // Switch to Features view
assert_eq!(app.current_view, View::Features);

// Set status message
app.set_status("Task completed successfully");

// Check if should quit
if app.should_quit {
    // Clean up and exit
}
```

## Views

```rust
use tit_tui::View;

let view = View::Dashboard;
println!("Title: {}", view.title());       // "Dashboard"
println!("Keybinding: {}", view.keybinding()); // 'd'
```

## License

MIT OR Apache-2.0
