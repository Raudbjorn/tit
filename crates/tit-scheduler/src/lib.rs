//! TIT Scheduler - Task scheduling and orchestration.
//!
//! Manages task dependencies, priority queuing, and execution scheduling
//! for AI agent workloads.

#![warn(missing_docs)]

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Scheduler configuration.
#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    /// Maximum concurrent executions.
    pub max_concurrent: usize,
    /// Task timeout in seconds.
    pub task_timeout_secs: u64,
    /// Enable priority scheduling.
    pub priority_enabled: bool,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 3,
            task_timeout_secs: 300,
            priority_enabled: true,
        }
    }
}

/// Task priority levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TaskPriority {
    /// Critical tasks (blockers, regressions).
    Critical = 4,
    /// High priority (user-requested).
    High = 3,
    /// Normal priority (default).
    Normal = 2,
    /// Low priority (background).
    Low = 1,
    /// Idle tasks (when nothing else to do).
    Idle = 0,
}

impl Default for TaskPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// A scheduled task.
#[derive(Debug, Clone)]
pub struct ScheduledTask {
    /// Task ID.
    pub task_id: tit_core::TaskId,
    /// Task priority.
    pub priority: TaskPriority,
    /// Dependencies (task IDs that must complete first).
    pub dependencies: Vec<tit_core::TaskId>,
    /// Assigned agent type (optional).
    pub assigned_agent: Option<String>,
}

/// Task scheduling state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleState {
    /// Waiting for dependencies.
    Pending,
    /// Ready to execute.
    Ready,
    /// Currently executing.
    Running,
    /// Completed successfully.
    Completed,
    /// Failed.
    Failed,
    /// Cancelled.
    Cancelled,
}

/// The task scheduler.
#[derive(Debug)]
pub struct Scheduler {
    config: SchedulerConfig,
    tasks: Arc<RwLock<HashMap<tit_core::TaskId, (ScheduledTask, ScheduleState)>>>,
}

impl Scheduler {
    /// Create a new scheduler with configuration.
    #[must_use]
    pub fn new(config: SchedulerConfig) -> Self {
        Self {
            config,
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Add a task to the scheduler.
    pub async fn add_task(&self, task: ScheduledTask) -> Result<()> {
        let mut tasks = self.tasks.write().await;
        let state = if task.dependencies.is_empty() {
            ScheduleState::Ready
        } else {
            ScheduleState::Pending
        };
        tasks.insert(task.task_id.clone(), (task, state));
        Ok(())
    }

    /// Get the next ready task (highest priority first).
    pub async fn next_ready(&self) -> Option<ScheduledTask> {
        let tasks = self.tasks.read().await;
        tasks
            .values()
            .filter(|(_, state)| *state == ScheduleState::Ready)
            .max_by_key(|(task, _)| task.priority)
            .map(|(task, _)| task.clone())
    }

    /// Mark a task as running.
    pub async fn mark_running(&self, task_id: &tit_core::TaskId) -> Result<()> {
        let mut tasks = self.tasks.write().await;
        if let Some((_, state)) = tasks.get_mut(task_id) {
            *state = ScheduleState::Running;
        }
        Ok(())
    }

    /// Mark a task as completed and update dependents.
    pub async fn mark_completed(&self, task_id: &tit_core::TaskId) -> Result<()> {
        let mut tasks = self.tasks.write().await;
        if let Some((_, state)) = tasks.get_mut(task_id) {
            *state = ScheduleState::Completed;
        }

        // Update dependents
        let completed_id = task_id.clone();
        for (_, (task, state)) in tasks.iter_mut() {
            if *state == ScheduleState::Pending {
                task.dependencies.retain(|d| d != &completed_id);
                if task.dependencies.is_empty() {
                    *state = ScheduleState::Ready;
                }
            }
        }
        Ok(())
    }

    /// Get scheduler configuration.
    #[must_use]
    pub fn config(&self) -> &SchedulerConfig {
        &self.config
    }
}

/// Scheduler errors.
#[derive(Debug, thiserror::Error)]
pub enum SchedulerError {
    /// Task not found.
    #[error("Task not found: {0}")]
    TaskNotFound(String),

    /// Dependency cycle detected.
    #[error("Dependency cycle detected")]
    DependencyCycle,

    /// Scheduler is full.
    #[error("Scheduler at capacity")]
    AtCapacity,
}

/// Result type for scheduler operations.
pub type Result<T> = std::result::Result<T, SchedulerError>;
