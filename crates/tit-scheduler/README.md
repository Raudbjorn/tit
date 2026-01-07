# tit-scheduler

Task scheduling and orchestration for TIT.

## Overview

Manages task dependencies, priority queuing, and execution scheduling for AI agent workloads.

## Features

- Dependency-aware task scheduling
- Priority-based execution ordering
- Configurable concurrency limits
- Task state management

## Task Priority

Tasks are scheduled by priority:

```rust
use tit_scheduler::TaskPriority;

// Priority levels (highest to lowest)
TaskPriority::Critical  // Blockers, regressions
TaskPriority::High      // User-requested
TaskPriority::Normal    // Default
TaskPriority::Low       // Background tasks
TaskPriority::Idle      // When nothing else to do
```

## Usage

```rust
use tit_scheduler::{Scheduler, SchedulerConfig, ScheduledTask, TaskPriority};

// Create scheduler
let config = SchedulerConfig {
    max_concurrent: 3,
    task_timeout_secs: 300,
    priority_enabled: true,
};
let scheduler = Scheduler::new(config);

// Add task with dependencies
let task = ScheduledTask {
    task_id: TaskId::new(),
    priority: TaskPriority::High,
    dependencies: vec![other_task_id],
    assigned_agent: Some("claude_code".to_string()),
};
scheduler.add_task(task).await?;

// Get next ready task
if let Some(task) = scheduler.next_ready().await {
    scheduler.mark_running(&task.task_id).await?;
    // Execute task...
    scheduler.mark_completed(&task.task_id).await?;
}
```

## Configuration

```rust
use tit_scheduler::SchedulerConfig;

let config = SchedulerConfig {
    max_concurrent: 3,       // Max parallel executions
    task_timeout_secs: 300,  // 5 minute timeout
    priority_enabled: true,  // Enable priority scheduling
};
```

## License

MIT OR Apache-2.0
