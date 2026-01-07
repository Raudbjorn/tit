# Core Orchestrator Module

## Overview

The Core Orchestrator is the brain of TIT. It manages the entire lifecycle of task execution, from issue ingestion to PR creation, handling dependencies, state transitions, checkpoints, and error recovery.

---

## Responsibilities

1. **Task DAG Management**: Build and maintain the dependency graph of tasks
2. **Scheduling**: Determine which tasks can run and when
3. **State Machine**: Track and transition task/execution states
4. **Event Emission**: Broadcast events for UI updates and logging
5. **Checkpoint Management**: Save and restore state for crash recovery
6. **Human Intervention**: Pause for user input at strategic points

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          CORE ORCHESTRATOR                                   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                         EVENT LOOP                                   │   │
│  │                                                                      │   │
│  │   loop {                                                             │   │
│  │       select! {                                                      │   │
│  │           event = event_rx.recv() => handle_event(event),           │   │
│  │           _ = poll_interval.tick() => poll_github(),                │   │
│  │           _ = checkpoint_interval.tick() => save_checkpoint(),      │   │
│  │       }                                                              │   │
│  │   }                                                                  │   │
│  │                                                                      │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐               │
│  │   Task DAG     │  │   Scheduler    │  │   State        │               │
│  │                │  │                │  │   Manager      │               │
│  │ - Add task     │  │ - Ready queue  │  │ - Transitions  │               │
│  │ - Add dep      │  │ - Concurrency  │  │ - Invariants   │               │
│  │ - Topo sort    │  │ - Priority     │  │ - Persistence  │               │
│  │ - Cycle detect │  │ - Load balance │  │                │               │
│  └────────────────┘  └────────────────┘  └────────────────┘               │
│                                                                             │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐               │
│  │   Checkpoint   │  │   Event Bus    │  │   Intervention │               │
│  │   Manager      │  │                │  │   Handler      │               │
│  │                │  │                │  │                │               │
│  │ - Save state   │  │ - Broadcast    │  │ - Pause/Resume │               │
│  │ - Restore      │  │ - Subscribe    │  │ - Approve      │               │
│  │ - Cleanup      │  │ - Filter       │  │ - Reject       │               │
│  └────────────────┘  └────────────────┘  └────────────────┘               │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Core Types

```rust
// tit-core/src/orchestrator/mod.rs

use tokio::sync::{mpsc, Semaphore};
use std::sync::Arc;

/// The main orchestrator that coordinates all task execution.
pub struct Orchestrator {
    /// Database connection pool
    db: SqlitePool,

    /// GitHub client
    github: Arc<GitHubClient>,

    /// AI router for agent selection
    ai_router: Arc<AiRouter>,

    /// Event sender for broadcasting
    event_tx: mpsc::Sender<OrchestratorEvent>,

    /// Task dependency graph
    task_dag: TaskDag,

    /// Scheduler for determining what runs next
    scheduler: Scheduler,

    /// State manager for transitions
    state_manager: StateManager,

    /// Checkpoint manager for crash recovery
    checkpoint_manager: CheckpointManager,

    /// Concurrency limiter
    concurrency_semaphore: Arc<Semaphore>,

    /// Configuration
    config: OrchestratorConfig,
}

#[derive(Debug, Clone)]
pub struct OrchestratorConfig {
    /// Max concurrent task executions
    pub max_concurrent_tasks: usize,

    /// Poll interval when active
    pub poll_interval_active: Duration,

    /// Poll interval when idle
    pub poll_interval_idle: Duration,

    /// Checkpoint save interval
    pub checkpoint_interval: Duration,

    /// Max retries per task
    pub default_max_retries: u32,

    /// Whether to auto-commit changes
    pub auto_commit: bool,

    /// Whether to pause for human approval at checkpoints
    pub require_human_approval: bool,
}

impl Default for OrchestratorConfig {
    fn default() -> Self {
        Self {
            max_concurrent_tasks: 4,
            poll_interval_active: Duration::from_secs(30),
            poll_interval_idle: Duration::from_secs(300),
            checkpoint_interval: Duration::from_secs(300),
            default_max_retries: 3,
            auto_commit: true,
            require_human_approval: false,
        }
    }
}
```

---

## Task DAG

The Task DAG (Directed Acyclic Graph) tracks task dependencies and determines execution order.

```rust
// tit-core/src/orchestrator/dag.rs

use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::algo::{toposort, is_cyclic_directed};

/// Dependency graph for tasks.
pub struct TaskDag {
    /// The underlying graph
    graph: DiGraph<TaskId, ()>,

    /// Map from TaskId to graph node
    node_map: HashMap<TaskId, NodeIndex>,

    /// Cached topological order (invalidated on modification)
    topo_order: Option<Vec<TaskId>>,
}

impl TaskDag {
    /// Create a new empty DAG.
    pub fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            node_map: HashMap::new(),
            topo_order: None,
        }
    }

    /// Add a task to the DAG.
    pub fn add_task(&mut self, task_id: TaskId) {
        if !self.node_map.contains_key(&task_id) {
            let idx = self.graph.add_node(task_id);
            self.node_map.insert(task_id, idx);
            self.topo_order = None; // Invalidate cache
        }
    }

    /// Add a dependency: `dependent` depends on `dependency`.
    /// Returns error if this would create a cycle.
    pub fn add_dependency(
        &mut self,
        dependent: TaskId,
        dependency: TaskId,
    ) -> Result<(), DagError> {
        // Ensure both tasks exist
        self.add_task(dependent);
        self.add_task(dependency);

        let dep_idx = self.node_map[&dependency];
        let dependent_idx = self.node_map[&dependent];

        // Add edge: dependency -> dependent (arrows point to dependents)
        self.graph.add_edge(dep_idx, dependent_idx, ());

        // Check for cycles
        if is_cyclic_directed(&self.graph) {
            // Remove the edge we just added
            self.graph.remove_edge(
                self.graph.find_edge(dep_idx, dependent_idx).unwrap()
            );
            return Err(DagError::CycleDetected {
                task: dependent,
                would_depend_on: dependency,
            });
        }

        self.topo_order = None; // Invalidate cache
        Ok(())
    }

    /// Get tasks that are ready to run (all dependencies satisfied).
    pub fn ready_tasks(&self, completed: &HashSet<TaskId>) -> Vec<TaskId> {
        self.node_map
            .iter()
            .filter(|(task_id, node_idx)| {
                // Task is ready if all predecessors are in completed set
                !completed.contains(task_id)
                    && self.graph
                        .neighbors_directed(**node_idx, petgraph::Direction::Incoming)
                        .all(|pred_idx| {
                            let pred_id = self.graph[pred_idx];
                            completed.contains(&pred_id)
                        })
            })
            .map(|(task_id, _)| *task_id)
            .collect()
    }

    /// Get topological order (cached).
    pub fn topological_order(&mut self) -> &[TaskId] {
        if self.topo_order.is_none() {
            let order = toposort(&self.graph, None)
                .expect("DAG should be acyclic")
                .into_iter()
                .map(|idx| self.graph[idx])
                .collect();
            self.topo_order = Some(order);
        }
        self.topo_order.as_ref().unwrap()
    }

    /// Get all dependencies of a task (recursive).
    pub fn all_dependencies(&self, task_id: TaskId) -> HashSet<TaskId> {
        let mut deps = HashSet::new();
        let mut stack = vec![task_id];

        while let Some(current) = stack.pop() {
            if let Some(&node_idx) = self.node_map.get(&current) {
                for pred_idx in self.graph.neighbors_directed(
                    node_idx,
                    petgraph::Direction::Incoming,
                ) {
                    let pred_id = self.graph[pred_idx];
                    if deps.insert(pred_id) {
                        stack.push(pred_id);
                    }
                }
            }
        }

        deps
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DagError {
    #[error("Adding dependency would create cycle: {task:?} -> {would_depend_on:?}")]
    CycleDetected {
        task: TaskId,
        would_depend_on: TaskId,
    },
}
```

---

## Scheduler

The Scheduler determines which tasks to execute based on readiness, priority, and load.

```rust
// tit-core/src/orchestrator/scheduler.rs

/// Scheduler that determines task execution order.
pub struct Scheduler {
    /// Task DAG reference
    dag: Arc<RwLock<TaskDag>>,

    /// Completed tasks
    completed: HashSet<TaskId>,

    /// Currently running tasks
    running: HashSet<TaskId>,

    /// Failed tasks (with retry info)
    failed: HashMap<TaskId, FailureInfo>,

    /// Priority overrides
    priorities: HashMap<TaskId, i32>,
}

#[derive(Debug, Clone)]
struct FailureInfo {
    pub last_error: String,
    pub retry_count: u32,
    pub next_retry_at: Option<DateTime<Utc>>,
}

impl Scheduler {
    /// Get the next batch of tasks to execute.
    pub fn next_batch(&self, max_count: usize) -> Vec<TaskId> {
        let dag = self.dag.read().unwrap();
        let ready = dag.ready_tasks(&self.completed);

        // Filter out running and failed-beyond-retry tasks
        let mut candidates: Vec<_> = ready
            .into_iter()
            .filter(|t| !self.running.contains(t))
            .filter(|t| {
                self.failed.get(t).map_or(true, |f| {
                    f.next_retry_at.map_or(false, |t| t <= Utc::now())
                })
            })
            .collect();

        // Sort by priority (higher first)
        candidates.sort_by_key(|t| -self.priorities.get(t).copied().unwrap_or(0));

        candidates.into_iter().take(max_count).collect()
    }

    /// Mark a task as started.
    pub fn mark_started(&mut self, task_id: TaskId) {
        self.running.insert(task_id);
    }

    /// Mark a task as completed successfully.
    pub fn mark_completed(&mut self, task_id: TaskId) {
        self.running.remove(&task_id);
        self.completed.insert(task_id);
        self.failed.remove(&task_id);
    }

    /// Mark a task as failed.
    pub fn mark_failed(
        &mut self,
        task_id: TaskId,
        error: String,
        max_retries: u32,
    ) -> FailureOutcome {
        self.running.remove(&task_id);

        let info = self.failed.entry(task_id).or_insert(FailureInfo {
            last_error: String::new(),
            retry_count: 0,
            next_retry_at: None,
        });

        info.last_error = error;
        info.retry_count += 1;

        if info.retry_count < max_retries {
            // Exponential backoff: 30s, 60s, 120s, ...
            let delay = Duration::from_secs(30 * 2_u64.pow(info.retry_count - 1));
            info.next_retry_at = Some(Utc::now() + chrono::Duration::from_std(delay).unwrap());
            FailureOutcome::WillRetry {
                attempt: info.retry_count,
                next_at: info.next_retry_at.unwrap(),
            }
        } else {
            info.next_retry_at = None;
            FailureOutcome::Abandoned {
                total_attempts: info.retry_count,
            }
        }
    }

    /// Check if all tasks are complete or abandoned.
    pub fn is_finished(&self) -> bool {
        let dag = self.dag.read().unwrap();
        let all_tasks: HashSet<_> = dag.node_map.keys().copied().collect();

        all_tasks.iter().all(|t| {
            self.completed.contains(t)
                || self.failed.get(t).map_or(false, |f| f.next_retry_at.is_none())
        })
    }
}

#[derive(Debug)]
pub enum FailureOutcome {
    WillRetry {
        attempt: u32,
        next_at: DateTime<Utc>,
    },
    Abandoned {
        total_attempts: u32,
    },
}
```

---

## State Manager

Handles state transitions and persistence.

```rust
// tit-core/src/orchestrator/state.rs

/// Manages state transitions and persistence.
pub struct StateManager {
    db: SqlitePool,
}

impl StateManager {
    /// Transition a task to a new status.
    pub async fn transition_task(
        &self,
        task_id: TaskId,
        new_status: TaskStatus,
    ) -> Result<(), StateError> {
        let task = self.get_task(task_id).await?;

        // Validate transition
        if !Self::is_valid_transition(task.status, new_status) {
            return Err(StateError::InvalidTransition {
                from: task.status,
                to: new_status,
            });
        }

        // Update in database
        sqlx::query!(
            r#"
            UPDATE tasks
            SET status = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ?
            "#,
            new_status.as_str(),
            task_id.0.to_string(),
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    /// Check if a state transition is valid.
    fn is_valid_transition(from: TaskStatus, to: TaskStatus) -> bool {
        use TaskStatus::*;

        matches!(
            (from, to),
            // From Pending
            (Pending, Blocked)
                | (Pending, Running)
                | (Pending, Cancelled)
                // From Blocked
                | (Blocked, Running)
                | (Blocked, Cancelled)
                // From Running
                | (Running, Completed)
                | (Running, Failed)
                | (Running, Cancelled)
                // From Failed
                | (Failed, Retrying)
                | (Failed, Abandoned)
                // From Retrying
                | (Retrying, Running)
        )
    }

    /// Transition an execution to a new status.
    pub async fn transition_execution(
        &self,
        execution_id: ExecutionId,
        new_status: ExecutionStatus,
    ) -> Result<(), StateError> {
        sqlx::query!(
            r#"
            UPDATE executions
            SET status = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ?
            "#,
            new_status.as_str(),
            execution_id.0.to_string(),
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error("Invalid state transition: {from:?} -> {to:?}")]
    InvalidTransition {
        from: TaskStatus,
        to: TaskStatus,
    },

    #[error("Task not found: {0:?}")]
    TaskNotFound(TaskId),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}
```

---

## Checkpoint Manager

Handles saving and restoring state for crash recovery.

```rust
// tit-core/src/orchestrator/checkpoint.rs

use std::path::PathBuf;

/// Manages checkpoints for crash recovery.
pub struct CheckpointManager {
    /// Directory for checkpoint files
    checkpoint_dir: PathBuf,

    /// Database connection
    db: SqlitePool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Checkpoint {
    /// Unique checkpoint ID
    pub id: Uuid,

    /// When checkpoint was created
    pub created_at: DateTime<Utc>,

    /// Feature being worked on (if any)
    pub feature_id: Option<FeatureId>,

    /// Task states at checkpoint time
    pub task_states: HashMap<TaskId, TaskStatus>,

    /// Execution states at checkpoint time
    pub execution_states: HashMap<ExecutionId, ExecutionStatus>,

    /// Current position in DAG (for progress tracking)
    pub completed_task_count: usize,
    pub total_task_count: usize,

    /// Git state
    pub repo_head_sha: String,
    pub dirty_files: Vec<String>,
}

impl CheckpointManager {
    /// Save a checkpoint.
    pub async fn save(&self, checkpoint: &Checkpoint) -> Result<PathBuf, CheckpointError> {
        let filename = format!("{}.json", checkpoint.id);
        let path = self.checkpoint_dir.join(&filename);

        let json = serde_json::to_string_pretty(checkpoint)?;
        tokio::fs::write(&path, json).await?;

        // Also record in database for listing
        sqlx::query!(
            r#"
            INSERT INTO checkpoints (id, feature_id, created_at, file_path)
            VALUES (?, ?, ?, ?)
            "#,
            checkpoint.id.to_string(),
            checkpoint.feature_id.map(|f| f.0.to_string()),
            checkpoint.created_at.to_rfc3339(),
            path.to_string_lossy().to_string(),
        )
        .execute(&self.db)
        .await?;

        tracing::info!(
            checkpoint_id = %checkpoint.id,
            tasks_completed = checkpoint.completed_task_count,
            tasks_total = checkpoint.total_task_count,
            "Checkpoint saved"
        );

        Ok(path)
    }

    /// Restore from the latest checkpoint.
    pub async fn restore_latest(&self) -> Result<Option<Checkpoint>, CheckpointError> {
        let row = sqlx::query!(
            r#"
            SELECT file_path FROM checkpoints
            ORDER BY created_at DESC
            LIMIT 1
            "#
        )
        .fetch_optional(&self.db)
        .await?;

        match row {
            Some(r) => {
                let path = PathBuf::from(&r.file_path);
                let json = tokio::fs::read_to_string(&path).await?;
                let checkpoint: Checkpoint = serde_json::from_str(&json)?;
                Ok(Some(checkpoint))
            }
            None => Ok(None),
        }
    }

    /// Clean up old checkpoints (keep last N).
    pub async fn cleanup(&self, keep_count: usize) -> Result<usize, CheckpointError> {
        let old_checkpoints = sqlx::query!(
            r#"
            SELECT id, file_path FROM checkpoints
            ORDER BY created_at DESC
            LIMIT -1 OFFSET ?
            "#,
            keep_count as i64,
        )
        .fetch_all(&self.db)
        .await?;

        let mut deleted = 0;
        for row in old_checkpoints {
            // Delete file
            let path = PathBuf::from(&row.file_path);
            if path.exists() {
                tokio::fs::remove_file(&path).await?;
            }

            // Delete from database
            sqlx::query!("DELETE FROM checkpoints WHERE id = ?", row.id)
                .execute(&self.db)
                .await?;

            deleted += 1;
        }

        Ok(deleted)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CheckpointError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}
```

---

## Event Bus

The event bus broadcasts events to subscribers (UI, logging, etc.).

```rust
// tit-core/src/orchestrator/events.rs

/// Events emitted by the orchestrator.
#[derive(Debug, Clone)]
pub enum OrchestratorEvent {
    // Task lifecycle
    TaskCreated {
        task_id: TaskId,
        description: String,
    },
    TaskScheduled {
        task_id: TaskId,
        agent_id: AgentId,
    },
    TaskStarted {
        task_id: TaskId,
        execution_id: ExecutionId,
    },
    TaskCompleted {
        task_id: TaskId,
        execution_id: ExecutionId,
        duration: Duration,
    },
    TaskFailed {
        task_id: TaskId,
        execution_id: ExecutionId,
        error: String,
        will_retry: bool,
    },

    // Execution lifecycle
    ExecutionOutput {
        execution_id: ExecutionId,
        line: String,
        is_stderr: bool,
    },
    ExecutionProgress {
        execution_id: ExecutionId,
        message: String,
    },

    // Conflicts
    ConflictDetected {
        conflict_id: ConflictId,
        conflict_type: String,
        files: Vec<String>,
    },
    ConflictResolved {
        conflict_id: ConflictId,
        resolution: String,
    },

    // Checkpoints
    CheckpointSaved {
        checkpoint_id: Uuid,
        completed: usize,
        total: usize,
    },
    CheckpointRestored {
        checkpoint_id: Uuid,
    },

    // User intervention
    HumanInterventionRequired {
        reason: String,
        options: Vec<String>,
    },
    HumanApproved,
    HumanRejected {
        reason: Option<String>,
    },

    // Orchestrator lifecycle
    OrchestratorStarted,
    OrchestratorPaused,
    OrchestratorResumed,
    OrchestratorFinished {
        success: bool,
        summary: String,
    },
}

/// Event bus for broadcasting orchestrator events.
pub struct EventBus {
    /// Sender for broadcasting events
    tx: broadcast::Sender<OrchestratorEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }

    /// Broadcast an event to all subscribers.
    pub fn emit(&self, event: OrchestratorEvent) {
        // Ignore send errors (no subscribers)
        let _ = self.tx.send(event);
    }

    /// Subscribe to events.
    pub fn subscribe(&self) -> broadcast::Receiver<OrchestratorEvent> {
        self.tx.subscribe()
    }
}
```

---

## Main Orchestrator Implementation

```rust
// tit-core/src/orchestrator/mod.rs

impl Orchestrator {
    /// Create a new orchestrator.
    pub async fn new(
        db: SqlitePool,
        github: Arc<GitHubClient>,
        ai_router: Arc<AiRouter>,
        config: OrchestratorConfig,
    ) -> Result<Self, OrchestratorError> {
        let (event_tx, _) = mpsc::channel(1000);

        Ok(Self {
            db,
            github,
            ai_router,
            event_tx,
            task_dag: TaskDag::new(),
            scheduler: Scheduler::new(),
            state_manager: StateManager::new(db.clone()),
            checkpoint_manager: CheckpointManager::new(db.clone()),
            concurrency_semaphore: Arc::new(Semaphore::new(config.max_concurrent_tasks)),
            config,
        })
    }

    /// Run the orchestrator main loop.
    pub async fn run(&mut self) -> Result<(), OrchestratorError> {
        self.event_bus.emit(OrchestratorEvent::OrchestratorStarted);

        // Try to restore from checkpoint
        if let Some(checkpoint) = self.checkpoint_manager.restore_latest().await? {
            self.restore_from_checkpoint(checkpoint).await?;
            self.event_bus.emit(OrchestratorEvent::CheckpointRestored {
                checkpoint_id: checkpoint.id,
            });
        }

        let mut poll_interval = tokio::time::interval(self.config.poll_interval_active);
        let mut checkpoint_interval = tokio::time::interval(self.config.checkpoint_interval);

        loop {
            tokio::select! {
                // Handle incoming events
                Some(event) = self.event_rx.recv() => {
                    self.handle_event(event).await?;
                }

                // Poll for new work
                _ = poll_interval.tick() => {
                    self.process_ready_tasks().await?;
                }

                // Save checkpoint periodically
                _ = checkpoint_interval.tick() => {
                    self.save_checkpoint().await?;
                }

                // Check for completion
                else => break,
            }

            // Check if we're done
            if self.scheduler.is_finished() {
                break;
            }
        }

        self.event_bus.emit(OrchestratorEvent::OrchestratorFinished {
            success: true,
            summary: self.generate_summary(),
        });

        Ok(())
    }

    /// Process all tasks that are ready to run.
    async fn process_ready_tasks(&mut self) -> Result<(), OrchestratorError> {
        let available_slots = self.concurrency_semaphore.available_permits();
        let batch = self.scheduler.next_batch(available_slots);

        for task_id in batch {
            let permit = self.concurrency_semaphore.clone().acquire_owned().await?;

            // Load task
            let task = self.state_manager.get_task(task_id).await?;

            // Select agent
            let agent = self.ai_router.select_agent(&task).await?;

            // Emit event
            self.event_bus.emit(OrchestratorEvent::TaskScheduled {
                task_id,
                agent_id: agent.id.clone(),
            });

            // Spawn execution
            let orchestrator = self.clone();
            tokio::spawn(async move {
                let _permit = permit; // Hold permit until done

                let result = orchestrator.execute_task(&task, &agent).await;

                match result {
                    Ok(execution) => {
                        orchestrator.handle_execution_success(task_id, execution).await;
                    }
                    Err(e) => {
                        orchestrator.handle_execution_failure(task_id, e).await;
                    }
                }
            });

            self.scheduler.mark_started(task_id);
        }

        Ok(())
    }

    /// Execute a single task.
    async fn execute_task(
        &self,
        task: &Task,
        agent: &Agent,
    ) -> Result<Execution, ExecutionError> {
        // Build context
        let context = self.context_manager.build_context(task).await?;

        // Check for secrets
        self.secret_scanner.scan(&context)?;

        // Create execution record
        let execution_id = ExecutionId(Uuid::now_v7());
        let execution = Execution {
            id: execution_id,
            task_id: task.id,
            agent_id: agent.id.clone(),
            status: ExecutionStatus::Initializing,
            context_hash: context.hash.clone(),
            tokens_input: None,
            tokens_output: None,
            cost_usd: None,
            output: None,
            error: None,
            files_modified: vec![],
            commit_sha: None,
            started_at: Utc::now(),
            completed_at: None,
        };

        self.state_manager.save_execution(&execution).await?;

        self.event_bus.emit(OrchestratorEvent::TaskStarted {
            task_id: task.id,
            execution_id,
        });

        // Spawn agent process
        let mut process = self.ai_router.spawn_agent(agent, &context).await?;

        // Stream output
        let output = self.stream_output(&mut process, execution_id).await?;

        // Parse and apply changes
        let files_modified = self.apply_changes(&output, task).await?;

        // Update execution
        let execution = Execution {
            status: ExecutionStatus::Succeeded,
            output: Some(output),
            files_modified,
            completed_at: Some(Utc::now()),
            ..execution
        };

        self.state_manager.save_execution(&execution).await?;

        Ok(execution)
    }

    /// Stream output from agent process to event bus.
    async fn stream_output(
        &self,
        process: &mut AgentProcess,
        execution_id: ExecutionId,
    ) -> Result<ExecutionOutput, ExecutionError> {
        let mut stdout_lines = vec![];
        let mut stderr_lines = vec![];

        loop {
            tokio::select! {
                Some(line) = process.stdout_rx.recv() => {
                    self.event_bus.emit(OrchestratorEvent::ExecutionOutput {
                        execution_id,
                        line: line.clone(),
                        is_stderr: false,
                    });
                    stdout_lines.push(line);
                }
                Some(line) = process.stderr_rx.recv() => {
                    self.event_bus.emit(OrchestratorEvent::ExecutionOutput {
                        execution_id,
                        line: line.clone(),
                        is_stderr: true,
                    });
                    stderr_lines.push(line);
                }
                status = process.child.wait() => {
                    let status = status?;
                    return Ok(ExecutionOutput {
                        stdout: stdout_lines.join("\n"),
                        stderr: stderr_lines.join("\n"),
                        structured: None, // Parsed later
                        exit_code: status.code().unwrap_or(-1),
                    });
                }
            }
        }
    }
}
```

---

## Human Intervention

Strategic points where human approval is required.

```rust
// tit-core/src/orchestrator/intervention.rs

/// Points where human intervention may be required.
#[derive(Debug, Clone)]
pub enum InterventionPoint {
    /// Before starting execution of a feature
    BeforeFeatureStart,

    /// Before applying changes to repository
    BeforeApplyChanges,

    /// After a conflict is detected
    OnConflict,

    /// After max retries exceeded
    OnMaxRetries,

    /// Before pushing to remote
    BeforePush,

    /// Explicit user-configured checkpoint
    ConfiguredCheckpoint { name: String },
}

impl Orchestrator {
    /// Request human intervention.
    pub async fn request_intervention(
        &self,
        point: InterventionPoint,
        context: &str,
    ) -> Result<InterventionResponse, OrchestratorError> {
        if !self.config.require_human_approval {
            return Ok(InterventionResponse::AutoApproved);
        }

        let options = match &point {
            InterventionPoint::OnConflict => {
                vec!["Resolve manually", "Abort", "Skip this task"]
            }
            InterventionPoint::OnMaxRetries => {
                vec!["Retry again", "Skip", "Abort all"]
            }
            _ => vec!["Approve", "Reject"],
        };

        self.event_bus.emit(OrchestratorEvent::HumanInterventionRequired {
            reason: format!("{:?}: {}", point, context),
            options: options.iter().map(|s| s.to_string()).collect(),
        });

        // Wait for response (via channel from UI)
        let response = self.intervention_rx.recv().await
            .ok_or(OrchestratorError::InterventionChannelClosed)?;

        match &response {
            InterventionResponse::Approved => {
                self.event_bus.emit(OrchestratorEvent::HumanApproved);
            }
            InterventionResponse::Rejected { reason } => {
                self.event_bus.emit(OrchestratorEvent::HumanRejected {
                    reason: reason.clone(),
                });
            }
            _ => {}
        }

        Ok(response)
    }
}

#[derive(Debug, Clone)]
pub enum InterventionResponse {
    Approved,
    Rejected { reason: Option<String> },
    AutoApproved,
    Skip,
    Abort,
}
```

---

## Configuration

```toml
# ~/.tit/config.toml

[orchestrator]
# Maximum concurrent task executions
max_concurrent_tasks = 4

# Poll interval when actively working (seconds)
poll_interval_active = 30

# Poll interval when idle (seconds)
poll_interval_idle = 300

# Checkpoint save interval (seconds)
checkpoint_interval = 300

# Default max retries per task
default_max_retries = 3

# Auto-commit changes after successful execution
auto_commit = true

# Require human approval at checkpoints
require_human_approval = false

# Intervention points requiring approval
[orchestrator.intervention_points]
before_feature_start = false
before_apply_changes = false
on_conflict = true
on_max_retries = true
before_push = true
```

---

## Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dag_cycle_detection() {
        let mut dag = TaskDag::new();
        let t1 = TaskId(Uuid::new_v4());
        let t2 = TaskId(Uuid::new_v4());
        let t3 = TaskId(Uuid::new_v4());

        // t1 -> t2 -> t3
        dag.add_dependency(t2, t1).unwrap();
        dag.add_dependency(t3, t2).unwrap();

        // t3 -> t1 would create a cycle
        let result = dag.add_dependency(t1, t3);
        assert!(matches!(result, Err(DagError::CycleDetected { .. })));
    }

    #[test]
    fn test_dag_ready_tasks() {
        let mut dag = TaskDag::new();
        let t1 = TaskId(Uuid::new_v4());
        let t2 = TaskId(Uuid::new_v4());
        let t3 = TaskId(Uuid::new_v4());

        dag.add_task(t1);
        dag.add_task(t2);
        dag.add_task(t3);

        // t2 depends on t1, t3 is independent
        dag.add_dependency(t2, t1).unwrap();

        let completed = HashSet::new();
        let ready = dag.ready_tasks(&completed);

        // t1 and t3 should be ready (no dependencies)
        assert!(ready.contains(&t1));
        assert!(ready.contains(&t3));
        assert!(!ready.contains(&t2));

        // After t1 completes, t2 should be ready
        let mut completed = HashSet::new();
        completed.insert(t1);
        let ready = dag.ready_tasks(&completed);
        assert!(ready.contains(&t2));
    }

    #[tokio::test]
    async fn test_scheduler_retry_backoff() {
        let dag = Arc::new(RwLock::new(TaskDag::new()));
        let mut scheduler = Scheduler::new(dag);

        let task_id = TaskId(Uuid::new_v4());

        // First failure
        let outcome = scheduler.mark_failed(task_id, "Error".into(), 3);
        assert!(matches!(outcome, FailureOutcome::WillRetry { attempt: 1, .. }));

        // Second failure
        let outcome = scheduler.mark_failed(task_id, "Error".into(), 3);
        assert!(matches!(outcome, FailureOutcome::WillRetry { attempt: 2, .. }));

        // Third failure - should abandon
        let outcome = scheduler.mark_failed(task_id, "Error".into(), 3);
        assert!(matches!(outcome, FailureOutcome::Abandoned { total_attempts: 3 }));
    }
}
```
