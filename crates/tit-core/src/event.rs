//! Event types for the TIT event bus.

use serde::{Deserialize, Serialize};

use crate::ids::*;
use crate::status::*;

/// Events emitted through the internal event bus.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Event {
    // === Feature Events ===
    /// A new feature was created.
    FeatureCreated {
        /// The feature ID.
        feature_id: FeatureId,
    },
    /// A feature was updated.
    FeatureUpdated {
        /// The feature ID.
        feature_id: FeatureId,
        /// Fields that changed.
        changes: Vec<String>,
    },
    /// A feature's status changed.
    FeatureStatusChanged {
        /// The feature ID.
        feature_id: FeatureId,
        /// Previous status.
        from: FeatureStatus,
        /// New status.
        to: FeatureStatus,
    },

    // === Issue Events ===
    /// A new issue was created.
    IssueCreated {
        /// The issue ID.
        issue_id: IssueId,
        /// Parent feature ID.
        feature_id: FeatureId,
    },
    /// An issue's status changed.
    IssueStatusChanged {
        /// The issue ID.
        issue_id: IssueId,
        /// Previous status.
        from: IssueStatus,
        /// New status.
        to: IssueStatus,
    },
    /// An issue was closed.
    IssueClosed {
        /// The issue ID.
        issue_id: IssueId,
        /// Resolution description.
        resolution: String,
    },

    // === Task Events ===
    /// A new task was created.
    TaskCreated {
        /// The task ID.
        task_id: TaskId,
        /// Parent issue ID.
        issue_id: IssueId,
    },
    /// A task was assigned to an agent.
    TaskAssigned {
        /// The task ID.
        task_id: TaskId,
        /// Agent name.
        agent: String,
    },
    /// A task execution started.
    TaskStarted {
        /// The task ID.
        task_id: TaskId,
        /// The execution ID.
        execution_id: ExecutionId,
    },
    /// A task completed successfully.
    TaskCompleted {
        /// The task ID.
        task_id: TaskId,
        /// The execution ID.
        execution_id: ExecutionId,
    },
    /// A task failed.
    TaskFailed {
        /// The task ID.
        task_id: TaskId,
        /// Error message.
        error: String,
    },
    /// A task was blocked by dependencies.
    TaskBlocked {
        /// The task ID.
        task_id: TaskId,
        /// Blocking task IDs.
        blocked_by: Vec<TaskId>,
    },

    // === Execution Events ===
    /// An execution started.
    ExecutionStarted {
        /// The execution ID.
        execution_id: ExecutionId,
        /// Agent name.
        agent: String,
    },
    /// Execution progress update.
    ExecutionProgress {
        /// The execution ID.
        execution_id: ExecutionId,
        /// Progress message.
        progress: String,
    },
    /// An execution completed.
    ExecutionCompleted {
        /// The execution ID.
        execution_id: ExecutionId,
        /// Whether it succeeded.
        success: bool,
    },
    /// An execution failed.
    ExecutionFailed {
        /// The execution ID.
        execution_id: ExecutionId,
        /// Error message.
        error: String,
    },
    /// An execution timed out.
    ExecutionTimeout {
        /// The execution ID.
        execution_id: ExecutionId,
        /// Elapsed time in milliseconds.
        elapsed_ms: u64,
    },

    // === Plan Events ===
    /// A plan was generated.
    PlanGenerated {
        /// The plan ID.
        plan_id: PlanId,
        /// Parent issue ID.
        issue_id: IssueId,
    },
    /// A plan was approved.
    PlanApproved {
        /// The plan ID.
        plan_id: PlanId,
        /// Who approved it.
        approved_by: String,
    },
    /// A plan was abandoned.
    PlanAbandoned {
        /// The plan ID.
        plan_id: PlanId,
        /// Reason for abandonment.
        reason: String,
    },

    // === Conflict Events ===
    /// A conflict was detected.
    ConflictDetected {
        /// The conflict ID.
        conflict_id: ConflictId,
        /// Type of conflict.
        conflict_type: String,
    },
    /// A conflict was resolved.
    ConflictResolved {
        /// The conflict ID.
        conflict_id: ConflictId,
        /// Who/what resolved it.
        resolved_by: String,
    },
    /// A conflict was escalated to manual resolution.
    ConflictEscalated {
        /// The conflict ID.
        conflict_id: ConflictId,
        /// Reason for escalation.
        reason: String,
    },

    // === Checkpoint Events ===
    /// A checkpoint was created.
    CheckpointCreated {
        /// The checkpoint ID.
        checkpoint_id: CheckpointId,
        /// Description.
        description: String,
    },
    /// A rollback was performed.
    RollbackPerformed {
        /// The checkpoint ID.
        checkpoint_id: CheckpointId,
    },

    // === System Events ===
    /// Sync started.
    SyncStarted {
        /// Source of sync.
        source: String,
    },
    /// Sync completed.
    SyncCompleted {
        /// Source of sync.
        source: String,
        /// Number of changes.
        changes: u32,
    },
    /// Sync failed.
    SyncFailed {
        /// Source of sync.
        source: String,
        /// Error message.
        error: String,
    },
    /// Cache was cleared.
    CacheCleared {
        /// Bytes freed.
        bytes_freed: u64,
    },
}
