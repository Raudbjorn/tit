//! Status enums with state machine validation.

use serde::{Deserialize, Serialize};

/// Status of a feature (top-level work item).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FeatureStatus {
    /// Feature is open and not yet started.
    #[default]
    Open,
    /// Feature is actively being worked on.
    InProgress,
    /// Feature work is complete, awaiting verification.
    Resolved,
    /// Feature is closed (completed or abandoned).
    Closed,
}

impl FeatureStatus {
    /// Check if a transition to the target status is valid.
    #[must_use]
    pub fn can_transition_to(self, target: Self) -> bool {
        use FeatureStatus::*;
        matches!(
            (self, target),
            (Open, InProgress)
                | (Open, Closed)
                | (InProgress, Resolved)
                | (InProgress, Open)
                | (InProgress, Closed)
                | (Resolved, Closed)
                | (Resolved, InProgress)
                | (Closed, Open)
        )
    }

    /// Check if the feature is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Closed)
    }
}

/// Status of an issue (concrete problem to solve).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum IssueStatus {
    /// Issue is open, not yet analyzed.
    #[default]
    Open,
    /// Issue is being analyzed for complexity and approach.
    Analyzing,
    /// Issue is being implemented.
    Implementing,
    /// Issue implementation is under review.
    Reviewing,
    /// Issue is resolved.
    Resolved,
    /// Issue is closed.
    Closed,
}

impl IssueStatus {
    /// Check if a transition to the target status is valid.
    #[must_use]
    pub fn can_transition_to(self, target: Self) -> bool {
        use IssueStatus::*;
        matches!(
            (self, target),
            (Open, Analyzing)
                | (Open, Closed)
                | (Analyzing, Implementing)
                | (Analyzing, Open)
                | (Implementing, Reviewing)
                | (Implementing, Analyzing)
                | (Reviewing, Resolved)
                | (Reviewing, Implementing)
                | (Resolved, Closed)
                | (Resolved, Reviewing)
                | (Closed, Open)
        )
    }

    /// Check if the issue is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Closed)
    }
}

/// Status of a task (atomic unit of work).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    /// Task is created but dependencies not met.
    #[default]
    Pending,
    /// Task dependencies are met, ready to execute.
    Ready,
    /// Task is blocked by dependencies.
    Blocked,
    /// Task is currently executing.
    InProgress,
    /// Task completed successfully.
    Completed,
    /// Task execution failed.
    Failed,
    /// Task was cancelled.
    Cancelled,
}

impl TaskStatus {
    /// Check if a transition to the target status is valid.
    #[must_use]
    pub fn can_transition_to(self, target: Self) -> bool {
        use TaskStatus::*;
        matches!(
            (self, target),
            (Pending, Ready)
                | (Pending, Blocked)
                | (Pending, Cancelled)
                | (Ready, InProgress)
                | (Ready, Blocked)
                | (Ready, Cancelled)
                | (Blocked, Ready)
                | (Blocked, Cancelled)
                | (InProgress, Completed)
                | (InProgress, Failed)
                | (InProgress, Cancelled)
                | (Failed, Ready)
                | (Failed, Cancelled)
        )
    }

    /// Check if the task is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled)
    }

    /// Check if the task can be executed.
    #[must_use]
    pub fn is_executable(self) -> bool {
        matches!(self, Self::Ready)
    }
}

/// Status of an execution (single AI agent run).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    /// Execution is queued.
    #[default]
    Pending,
    /// Execution is running.
    Running,
    /// Execution completed successfully.
    Success,
    /// Execution failed.
    Failed,
    /// Execution timed out.
    Timeout,
    /// Execution was cancelled.
    Cancelled,
}

impl ExecutionStatus {
    /// Check if a transition to the target status is valid.
    #[must_use]
    pub fn can_transition_to(self, target: Self) -> bool {
        use ExecutionStatus::*;
        matches!(
            (self, target),
            (Pending, Running)
                | (Pending, Cancelled)
                | (Running, Success)
                | (Running, Failed)
                | (Running, Timeout)
                | (Running, Cancelled)
        )
    }

    /// Check if the execution is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Success | Self::Failed | Self::Timeout | Self::Cancelled
        )
    }

    /// Check if the execution succeeded.
    #[must_use]
    pub fn is_success(self) -> bool {
        matches!(self, Self::Success)
    }
}

/// Status of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    /// Plan is in draft state.
    #[default]
    Draft,
    /// Plan has been approved.
    Approved,
    /// Plan is being executed.
    Active,
    /// Plan execution is complete.
    Completed,
    /// Plan was abandoned.
    Abandoned,
}

impl PlanStatus {
    /// Check if a transition to the target status is valid.
    #[must_use]
    pub fn can_transition_to(self, target: Self) -> bool {
        use PlanStatus::*;
        matches!(
            (self, target),
            (Draft, Approved)
                | (Draft, Abandoned)
                | (Approved, Active)
                | (Approved, Abandoned)
                | (Active, Completed)
                | (Active, Abandoned)
        )
    }

    /// Check if the plan is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Abandoned)
    }
}

/// Status of a conflict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConflictStatus {
    /// Conflict has been detected.
    #[default]
    Detected,
    /// Conflict is being resolved.
    Resolving,
    /// Conflict has been resolved.
    Resolved,
    /// Conflict was escalated to manual resolution.
    Escalated,
}

impl ConflictStatus {
    /// Check if a transition to the target status is valid.
    #[must_use]
    pub fn can_transition_to(self, target: Self) -> bool {
        use ConflictStatus::*;
        matches!(
            (self, target),
            (Detected, Resolving)
                | (Detected, Escalated)
                | (Resolving, Resolved)
                | (Resolving, Escalated)
                | (Resolving, Detected)
        )
    }

    /// Check if the conflict is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Resolved | Self::Escalated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_status_transitions() {
        assert!(FeatureStatus::Open.can_transition_to(FeatureStatus::InProgress));
        assert!(FeatureStatus::InProgress.can_transition_to(FeatureStatus::Resolved));
        assert!(!FeatureStatus::Open.can_transition_to(FeatureStatus::Resolved));
    }

    #[test]
    fn test_task_status_transitions() {
        assert!(TaskStatus::Pending.can_transition_to(TaskStatus::Ready));
        assert!(TaskStatus::Ready.can_transition_to(TaskStatus::InProgress));
        assert!(TaskStatus::InProgress.can_transition_to(TaskStatus::Completed));
        assert!(!TaskStatus::Pending.can_transition_to(TaskStatus::Completed));
        assert!(!TaskStatus::Pending.can_transition_to(TaskStatus::InProgress));
    }

    #[test]
    fn test_execution_status_transitions() {
        assert!(ExecutionStatus::Pending.can_transition_to(ExecutionStatus::Running));
        assert!(ExecutionStatus::Running.can_transition_to(ExecutionStatus::Success));
        assert!(!ExecutionStatus::Pending.can_transition_to(ExecutionStatus::Success));
    }

    #[test]
    fn test_status_serialization() {
        let status = TaskStatus::InProgress;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"in_progress\"");

        let parsed: TaskStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, status);
    }
}
