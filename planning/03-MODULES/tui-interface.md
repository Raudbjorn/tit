# TUI Interface Module

## Overview

The TUI (Terminal User Interface) provides an interactive monitoring and control interface for TIT using ratatui. It displays task status, execution logs, review threads, and allows user intervention.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              TUI ARCHITECTURE                                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                          EVENT LOOP                                  │   │
│  │                                                                      │   │
│  │   loop {                                                             │   │
│  │       select! {                                                      │   │
│  │           key = input.recv() => handle_input(key),                  │   │
│  │           event = orchestrator.recv() => update_state(event),       │   │
│  │           _ = tick.tick() => render(),                              │   │
│  │       }                                                              │   │
│  │   }                                                                  │   │
│  │                                                                      │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐               │
│  │  Input Handler │  │  State Manager │  │   Renderer     │               │
│  │                │  │                │  │                │               │
│  │  - Keyboard    │  │  - Views       │  │  - ratatui     │               │
│  │  - Mouse       │  │  - Selection   │  │  - crossterm   │               │
│  │  - Resize      │  │  - Focus       │  │  - Layout      │               │
│  └────────────────┘  └────────────────┘  └────────────────┘               │
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                           VIEWS                                       │  │
│  │                                                                       │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  │  │
│  │  │  Task List  │  │  Execution  │  │   Review    │  │    Diff     │  │  │
│  │  │   View      │  │   Monitor   │  │   Inbox     │  │   Viewer    │  │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘  │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Screen Layout

### Default Layout (Split View)

```
┌────────────────────────────────────────────────────────────────────────────┐
│ TIT - Terminal Issue Tracker                          [Feature: User Auth] │
├─────────────────────────────────────┬──────────────────────────────────────┤
│ Tasks                         [1/5] │ Execution Log                        │
│ ─────────────────────────────────── │ ────────────────────────────────────│
│ ● [Running] Implement login form    │ [14:23:15] Starting task...          │
│ ○ [Pending] Add password hashing    │ [14:23:16] Analyzing codebase...     │
│ ○ [Pending] Create session store    │ [14:23:18] Found 12 relevant files   │
│ ✓ [Done]    Setup auth middleware   │ [14:23:20] Spawning claude-code...   │
│ ✗ [Failed]  Add OAuth provider      │ [14:23:22] Agent output:             │
│                                     │   > Reading src/auth/mod.rs          │
│                                     │   > Creating src/auth/login.rs       │
│                                     │   > Modifying src/routes.rs          │
├─────────────────────────────────────┼──────────────────────────────────────┤
│ Review Threads                [3]   │ Status                               │
│ ─────────────────────────────────── │ ────────────────────────────────────│
│ 🔴 src/auth.rs:42 - "Missing valid" │ Agent: claude-code                   │
│ 🟡 src/login.rs:15 - "Consider u.." │ Tokens: 12,450 / 150,000             │
│ 🟢 src/main.rs:8 - "Looks good!"    │ Elapsed: 2m 34s                      │
│                                     │ Cost: $0.03                          │
├─────────────────────────────────────┴──────────────────────────────────────┤
│ [j/k] Navigate  [Enter] Select  [r] Retry  [a] Approve  [q] Quit  [?] Help │
└────────────────────────────────────────────────────────────────────────────┘
```

---

## Core Types

```rust
// tit-tui/src/lib.rs

use ratatui::{
    backend::CrosstermBackend,
    Terminal,
    widgets::{Block, Borders, List, ListItem, Paragraph},
    layout::{Layout, Constraint, Direction, Rect},
    style::{Color, Modifier, Style},
};
use crossterm::event::{self, Event, KeyCode, KeyModifiers};

/// The main TUI application.
pub struct App {
    /// Current view
    view: View,

    /// Task list state
    tasks: TaskListState,

    /// Execution log
    execution_log: Vec<LogEntry>,

    /// Review threads
    review_threads: Vec<ReviewThreadState>,

    /// Status information
    status: StatusInfo,

    /// Event receiver from orchestrator
    event_rx: mpsc::Receiver<OrchestratorEvent>,

    /// Command sender to orchestrator
    command_tx: mpsc::Sender<UserCommand>,

    /// Whether app is running
    running: bool,

    /// Focus state
    focus: FocusArea,

    /// Help overlay visible
    show_help: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Main split view
    Main,
    /// Full-screen task list
    TaskList,
    /// Full-screen execution log
    ExecutionLog,
    /// Full-screen review inbox
    ReviewInbox,
    /// Diff viewer
    DiffViewer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusArea {
    Tasks,
    ExecutionLog,
    ReviewThreads,
    Status,
}

/// State for the task list widget.
pub struct TaskListState {
    tasks: Vec<TaskInfo>,
    selected: usize,
    scroll_offset: usize,
}

#[derive(Debug, Clone)]
pub struct TaskInfo {
    pub id: TaskId,
    pub description: String,
    pub status: TaskStatus,
    pub agent: Option<String>,
    pub elapsed: Option<Duration>,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub message: String,
    pub source: LogSource,
}

#[derive(Debug, Clone, Copy)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
    AgentOutput,
}

#[derive(Debug, Clone)]
pub enum LogSource {
    System,
    Agent(String),
    GitHub,
}

#[derive(Debug, Clone)]
pub struct ReviewThreadState {
    pub thread: ReviewThread,
    pub status_color: ThreadColor,
    pub preview: String,
}

#[derive(Debug, Clone, Copy)]
pub enum ThreadColor {
    Red,    // New/unaddressed
    Yellow, // Being processed by LLM
    Green,  // Resolved
}

#[derive(Debug, Clone)]
pub struct StatusInfo {
    pub current_agent: Option<String>,
    pub tokens_used: u64,
    pub token_budget: u64,
    pub elapsed: Duration,
    pub cost_usd: f64,
    pub tasks_completed: usize,
    pub tasks_total: usize,
}
```

---

## Main Event Loop

```rust
// tit-tui/src/app.rs

impl App {
    /// Run the TUI application.
    pub async fn run(&mut self) -> Result<(), TuiError> {
        // Setup terminal
        crossterm::terminal::enable_raw_mode()?;
        let mut stdout = std::io::stdout();
        crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        // Tick rate for rendering
        let tick_rate = Duration::from_millis(100);
        let mut last_tick = Instant::now();

        self.running = true;

        while self.running {
            // Render
            terminal.draw(|f| self.render(f))?;

            // Handle events with timeout
            let timeout = tick_rate.saturating_sub(last_tick.elapsed());

            tokio::select! {
                // Keyboard/mouse input
                _ = tokio::time::sleep(Duration::from_millis(10)) => {
                    if crossterm::event::poll(timeout)? {
                        if let Event::Key(key) = event::read()? {
                            self.handle_key(key).await?;
                        }
                    }
                }

                // Orchestrator events
                Some(event) = self.event_rx.recv() => {
                    self.handle_orchestrator_event(event).await?;
                }
            }

            // Tick
            if last_tick.elapsed() >= tick_rate {
                self.tick();
                last_tick = Instant::now();
            }
        }

        // Cleanup
        crossterm::terminal::disable_raw_mode()?;
        crossterm::execute!(
            terminal.backend_mut(),
            crossterm::terminal::LeaveAlternateScreen
        )?;

        Ok(())
    }

    /// Handle keyboard input.
    async fn handle_key(&mut self, key: crossterm::event::KeyEvent) -> Result<(), TuiError> {
        // Global keys
        match key.code {
            KeyCode::Char('q') => {
                if key.modifiers.contains(KeyModifiers::CONTROL) || !self.show_help {
                    self.running = false;
                }
            }
            KeyCode::Char('?') => {
                self.show_help = !self.show_help;
            }
            KeyCode::Esc => {
                if self.show_help {
                    self.show_help = false;
                }
            }
            KeyCode::Tab => {
                self.cycle_focus();
            }
            _ => {}
        }

        if self.show_help {
            return Ok(());
        }

        // Focus-specific keys
        match self.focus {
            FocusArea::Tasks => self.handle_task_key(key).await?,
            FocusArea::ExecutionLog => self.handle_log_key(key)?,
            FocusArea::ReviewThreads => self.handle_review_key(key).await?,
            FocusArea::Status => {}
        }

        Ok(())
    }

    /// Handle keys in task list.
    async fn handle_task_key(&mut self, key: crossterm::event::KeyEvent) -> Result<(), TuiError> {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                self.tasks.select_next();
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.tasks.select_previous();
            }
            KeyCode::Enter => {
                // Expand task details
                self.view = View::ExecutionLog;
            }
            KeyCode::Char('r') => {
                // Retry failed task
                if let Some(task) = self.tasks.selected_task() {
                    if task.status == TaskStatus::Failed {
                        self.command_tx.send(UserCommand::RetryTask(task.id)).await?;
                    }
                }
            }
            KeyCode::Char('c') => {
                // Cancel running task
                if let Some(task) = self.tasks.selected_task() {
                    if task.status == TaskStatus::Running {
                        self.command_tx.send(UserCommand::CancelTask(task.id)).await?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Handle keys in review threads.
    async fn handle_review_key(&mut self, key: crossterm::event::KeyEvent) -> Result<(), TuiError> {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                // Select next thread
            }
            KeyCode::Char('k') | KeyCode::Up => {
                // Select previous thread
            }
            KeyCode::Enter => {
                // Show full thread
                self.view = View::DiffViewer;
            }
            KeyCode::Char('a') => {
                // Resolve thread
                if let Some(thread) = self.selected_thread() {
                    self.command_tx.send(UserCommand::ResolveThread(thread.thread.id.clone())).await?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Handle orchestrator events.
    async fn handle_orchestrator_event(&mut self, event: OrchestratorEvent) -> Result<(), TuiError> {
        match event {
            OrchestratorEvent::TaskCreated { task_id, description } => {
                self.tasks.tasks.push(TaskInfo {
                    id: task_id,
                    description,
                    status: TaskStatus::Pending,
                    agent: None,
                    elapsed: None,
                });
            }
            OrchestratorEvent::TaskStarted { task_id, .. } => {
                if let Some(task) = self.tasks.find_mut(task_id) {
                    task.status = TaskStatus::Running;
                }
            }
            OrchestratorEvent::TaskCompleted { task_id, duration, .. } => {
                if let Some(task) = self.tasks.find_mut(task_id) {
                    task.status = TaskStatus::Completed;
                    task.elapsed = Some(duration);
                }
            }
            OrchestratorEvent::TaskFailed { task_id, error, .. } => {
                if let Some(task) = self.tasks.find_mut(task_id) {
                    task.status = TaskStatus::Failed;
                }
                self.add_log(LogLevel::Error, &error, LogSource::System);
            }
            OrchestratorEvent::ExecutionOutput { line, is_stderr, .. } => {
                let level = if is_stderr { LogLevel::Warn } else { LogLevel::AgentOutput };
                self.add_log(level, &line, LogSource::Agent(self.status.current_agent.clone().unwrap_or_default()));
            }
            OrchestratorEvent::HumanInterventionRequired { reason, options } => {
                // Show intervention dialog
                self.show_intervention_dialog(&reason, &options);
            }
            _ => {}
        }
        Ok(())
    }
}
```

---

## Rendering

```rust
// tit-tui/src/render.rs

impl App {
    /// Render the UI.
    pub fn render(&self, f: &mut ratatui::Frame) {
        // Main layout
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),  // Title bar
                Constraint::Min(10),    // Main content
                Constraint::Length(3),  // Status bar
                Constraint::Length(1),  // Help bar
            ])
            .split(f.area());

        // Title bar
        self.render_title_bar(f, chunks[0]);

        // Main content (split or full-screen)
        match self.view {
            View::Main => self.render_main_view(f, chunks[1]),
            View::TaskList => self.render_task_list_full(f, chunks[1]),
            View::ExecutionLog => self.render_execution_log_full(f, chunks[1]),
            View::ReviewInbox => self.render_review_inbox_full(f, chunks[1]),
            View::DiffViewer => self.render_diff_viewer(f, chunks[1]),
        }

        // Status bar
        self.render_status_bar(f, chunks[2]);

        // Help bar
        self.render_help_bar(f, chunks[3]);

        // Help overlay
        if self.show_help {
            self.render_help_overlay(f);
        }
    }

    fn render_main_view(&self, f: &mut ratatui::Frame, area: Rect) {
        // Split into left (tasks + threads) and right (log + status)
        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(40),
                Constraint::Percentage(60),
            ])
            .split(area);

        // Left side: tasks and review threads
        let left_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(60),
                Constraint::Percentage(40),
            ])
            .split(main_chunks[0]);

        self.render_task_list(f, left_chunks[0]);
        self.render_review_threads(f, left_chunks[1]);

        // Right side: execution log and status
        let right_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(5),
                Constraint::Length(6),
            ])
            .split(main_chunks[1]);

        self.render_execution_log(f, right_chunks[0]);
        self.render_status_panel(f, right_chunks[1]);
    }

    fn render_task_list(&self, f: &mut ratatui::Frame, area: Rect) {
        let is_focused = self.focus == FocusArea::Tasks;

        let items: Vec<ListItem> = self.tasks.tasks.iter()
            .enumerate()
            .map(|(i, task)| {
                let (symbol, style) = match task.status {
                    TaskStatus::Pending => ("○", Style::default().fg(Color::Gray)),
                    TaskStatus::Running => ("●", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                    TaskStatus::Completed => ("✓", Style::default().fg(Color::Green)),
                    TaskStatus::Failed => ("✗", Style::default().fg(Color::Red)),
                    TaskStatus::Blocked => ("◌", Style::default().fg(Color::DarkGray)),
                    _ => ("?", Style::default()),
                };

                let content = format!(
                    "{} [{}] {}",
                    symbol,
                    format!("{:?}", task.status).chars().take(7).collect::<String>(),
                    truncate(&task.description, 30)
                );

                let mut item = ListItem::new(content).style(style);
                if i == self.tasks.selected {
                    item = item.style(style.add_modifier(Modifier::REVERSED));
                }
                item
            })
            .collect();

        let title = format!(" Tasks [{}/{}] ", self.tasks.selected + 1, self.tasks.tasks.len());
        let border_style = if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };

        let list = List::new(items)
            .block(Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(border_style));

        f.render_widget(list, area);
    }

    fn render_execution_log(&self, f: &mut ratatui::Frame, area: Rect) {
        let is_focused = self.focus == FocusArea::ExecutionLog;

        let log_text: String = self.execution_log.iter()
            .rev()
            .take(area.height as usize - 2)
            .rev()
            .map(|entry| {
                let prefix = match entry.level {
                    LogLevel::Info => "[INFO]",
                    LogLevel::Warn => "[WARN]",
                    LogLevel::Error => "[ERR!]",
                    LogLevel::Debug => "[DBUG]",
                    LogLevel::AgentOutput => "  > ",
                };
                format!(
                    "[{}] {} {}",
                    entry.timestamp.format("%H:%M:%S"),
                    prefix,
                    entry.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let border_style = if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };

        let paragraph = Paragraph::new(log_text)
            .block(Block::default()
                .title(" Execution Log ")
                .borders(Borders::ALL)
                .border_style(border_style))
            .wrap(ratatui::widgets::Wrap { trim: true });

        f.render_widget(paragraph, area);
    }

    fn render_review_threads(&self, f: &mut ratatui::Frame, area: Rect) {
        let is_focused = self.focus == FocusArea::ReviewThreads;

        let items: Vec<ListItem> = self.review_threads.iter()
            .map(|thread| {
                let symbol = match thread.status_color {
                    ThreadColor::Red => "🔴",
                    ThreadColor::Yellow => "🟡",
                    ThreadColor::Green => "🟢",
                };

                let content = format!(
                    "{} {}:{} - \"{}\"",
                    symbol,
                    truncate(&thread.thread.path, 15),
                    thread.thread.line.unwrap_or(0),
                    truncate(&thread.preview, 20)
                );

                ListItem::new(content)
            })
            .collect();

        let title = format!(" Review Threads [{}] ", self.review_threads.len());
        let border_style = if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };

        let list = List::new(items)
            .block(Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(border_style));

        f.render_widget(list, area);
    }

    fn render_status_panel(&self, f: &mut ratatui::Frame, area: Rect) {
        let status_text = format!(
            "Agent: {}\nTokens: {} / {}\nElapsed: {}\nCost: ${:.4}\nProgress: {}/{}",
            self.status.current_agent.as_deref().unwrap_or("None"),
            self.status.tokens_used,
            self.status.token_budget,
            format_duration(self.status.elapsed),
            self.status.cost_usd,
            self.status.tasks_completed,
            self.status.tasks_total,
        );

        let paragraph = Paragraph::new(status_text)
            .block(Block::default()
                .title(" Status ")
                .borders(Borders::ALL));

        f.render_widget(paragraph, area);
    }

    fn render_help_bar(&self, f: &mut ratatui::Frame, area: Rect) {
        let help_text = "[j/k] Navigate  [Enter] Select  [r] Retry  [a] Approve  [Tab] Focus  [q] Quit  [?] Help";

        let paragraph = Paragraph::new(help_text)
            .style(Style::default().fg(Color::DarkGray));

        f.render_widget(paragraph, area);
    }

    fn render_help_overlay(&self, f: &mut ratatui::Frame) {
        let area = centered_rect(60, 80, f.area());

        let help_text = r#"
╔═══════════════════════════════════════════════════════════╗
║                    TIT Keyboard Shortcuts                  ║
╠═══════════════════════════════════════════════════════════╣
║                                                            ║
║  NAVIGATION                                                ║
║  ──────────                                                ║
║  j / ↓         Move down                                   ║
║  k / ↑         Move up                                     ║
║  Tab           Cycle focus between panels                  ║
║  Enter         Select / Expand                             ║
║  Esc           Back / Close                                ║
║                                                            ║
║  ACTIONS                                                   ║
║  ───────                                                   ║
║  r             Retry failed task                           ║
║  c             Cancel running task                         ║
║  a             Approve / Resolve thread                    ║
║  p             Pause execution                             ║
║  R             Resume execution                            ║
║                                                            ║
║  VIEWS                                                     ║
║  ─────                                                     ║
║  1             Task list view                              ║
║  2             Execution log view                          ║
║  3             Review inbox view                           ║
║  4             Diff viewer                                 ║
║                                                            ║
║  OTHER                                                     ║
║  ─────                                                     ║
║  ?             Toggle this help                            ║
║  q / Ctrl+C    Quit                                        ║
║                                                            ║
╚═══════════════════════════════════════════════════════════╝
"#;

        let paragraph = Paragraph::new(help_text)
            .style(Style::default().fg(Color::White).bg(Color::DarkGray))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)));

        f.render_widget(ratatui::widgets::Clear, area);
        f.render_widget(paragraph, area);
    }
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    let mins = secs / 60;
    let secs = secs % 60;
    format!("{}m {:02}s", mins, secs)
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
```

---

## User Commands

```rust
// tit-tui/src/commands.rs

/// Commands that can be sent from TUI to orchestrator.
#[derive(Debug, Clone)]
pub enum UserCommand {
    /// Retry a failed task
    RetryTask(TaskId),

    /// Cancel a running task
    CancelTask(TaskId),

    /// Pause all execution
    Pause,

    /// Resume execution
    Resume,

    /// Resolve a review thread
    ResolveThread(String),

    /// Approve intervention request
    ApproveIntervention,

    /// Reject intervention request
    RejectIntervention { reason: Option<String> },

    /// Skip current task
    SkipTask(TaskId),

    /// Abort all tasks
    AbortAll,
}
```

---

## Accessibility

For screen reader compatibility:

```rust
// tit-tui/src/accessibility.rs

/// Generate semantic alt-text for current state.
pub fn generate_alt_text(app: &App) -> String {
    let mut parts = vec![];

    // Task status summary
    let completed = app.tasks.tasks.iter().filter(|t| t.status == TaskStatus::Completed).count();
    let running = app.tasks.tasks.iter().filter(|t| t.status == TaskStatus::Running).count();
    let failed = app.tasks.tasks.iter().filter(|t| t.status == TaskStatus::Failed).count();

    parts.push(format!(
        "Tasks: {} completed, {} running, {} failed out of {}",
        completed, running, failed, app.tasks.tasks.len()
    ));

    // Current task
    if let Some(task) = app.tasks.selected_task() {
        parts.push(format!(
            "Selected task: {} - status: {:?}",
            task.description, task.status
        ));
    }

    // Review threads
    let unresolved = app.review_threads.iter().filter(|t| !t.thread.is_resolved).count();
    parts.push(format!("{} unresolved review threads", unresolved));

    // Status
    parts.push(format!(
        "Progress: {}% ({} of {} tasks)",
        (completed * 100) / app.tasks.tasks.len().max(1),
        completed,
        app.tasks.tasks.len()
    ));

    parts.join(". ")
}
```

---

## Configuration

```toml
# ~/.tit/config.toml

[tui]
# Refresh rate in milliseconds
tick_rate_ms = 100

# Theme
theme = "dark"  # "dark", "light", "auto"

# Colors
[tui.colors]
running = "yellow"
completed = "green"
failed = "red"
pending = "gray"
focus_border = "cyan"

# Layout
[tui.layout]
default_view = "main"
task_list_width_percent = 40
show_status_panel = true

# Keybindings (vim-style by default)
[tui.keys]
down = ["j", "Down"]
up = ["k", "Up"]
select = ["Enter", "l"]
back = ["Esc", "h"]
quit = ["q", "Ctrl+C"]
help = ["?"]
retry = ["r"]
cancel = ["c"]
approve = ["a"]
pause = ["p"]
resume = ["R"]
```
