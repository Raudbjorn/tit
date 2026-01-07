//! TIT TUI - Terminal User Interface.
//!
//! Provides a rich terminal UI using ratatui for monitoring and interacting
//! with TIT operations.

#![warn(missing_docs)]

use std::io;

/// TUI application state.
#[derive(Debug, Default)]
pub struct App {
    /// Current view.
    pub current_view: View,
    /// Whether the app should quit.
    pub should_quit: bool,
    /// Status message.
    pub status_message: Option<String>,
}

/// Available views in the TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    /// Dashboard overview.
    #[default]
    Dashboard,
    /// Feature list.
    Features,
    /// Issue list.
    Issues,
    /// Task list.
    Tasks,
    /// Execution log.
    Executions,
    /// Agent status.
    Agents,
    /// Help screen.
    Help,
}

impl View {
    /// Get the view title.
    #[must_use]
    pub fn title(&self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Features => "Features",
            Self::Issues => "Issues",
            Self::Tasks => "Tasks",
            Self::Executions => "Executions",
            Self::Agents => "Agents",
            Self::Help => "Help",
        }
    }

    /// Get the keybinding for this view.
    #[must_use]
    pub fn keybinding(&self) -> char {
        match self {
            Self::Dashboard => 'd',
            Self::Features => 'f',
            Self::Issues => 'i',
            Self::Tasks => 't',
            Self::Executions => 'e',
            Self::Agents => 'a',
            Self::Help => '?',
        }
    }
}

/// Key event.
#[derive(Debug, Clone, Copy)]
pub enum KeyEvent {
    /// Character key.
    Char(char),
    /// Enter key.
    Enter,
    /// Escape key.
    Escape,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Tab key.
    Tab,
    /// Backspace key.
    Backspace,
}

impl App {
    /// Create a new TUI app.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Handle a key event.
    pub fn handle_key(&mut self, key: KeyEvent) {
        match key {
            KeyEvent::Char('q') => self.should_quit = true,
            KeyEvent::Char('d') => self.current_view = View::Dashboard,
            KeyEvent::Char('f') => self.current_view = View::Features,
            KeyEvent::Char('i') => self.current_view = View::Issues,
            KeyEvent::Char('t') => self.current_view = View::Tasks,
            KeyEvent::Char('e') => self.current_view = View::Executions,
            KeyEvent::Char('a') => self.current_view = View::Agents,
            KeyEvent::Char('?') => self.current_view = View::Help,
            KeyEvent::Escape => {
                if self.current_view != View::Dashboard {
                    self.current_view = View::Dashboard;
                }
            }
            _ => {}
        }
    }

    /// Set status message.
    pub fn set_status(&mut self, message: impl Into<String>) {
        self.status_message = Some(message.into());
    }

    /// Clear status message.
    pub fn clear_status(&mut self) {
        self.status_message = None;
    }
}

/// TUI errors.
#[derive(Debug, thiserror::Error)]
pub enum TuiError {
    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    /// Terminal error.
    #[error("Terminal error: {0}")]
    Terminal(String),

    /// Render error.
    #[error("Render error: {0}")]
    Render(String),
}

/// Result type for TUI operations.
pub type Result<T> = std::result::Result<T, TuiError>;
