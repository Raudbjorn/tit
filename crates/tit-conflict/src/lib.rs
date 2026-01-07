//! TIT Conflict - Conflict detection and resolution.
//!
//! Handles merge conflicts, semantic conflicts, and rollback strategies
//! when multiple agents work on overlapping code.

#![warn(missing_docs)]

use std::path::PathBuf;

/// Conflict type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictType {
    /// Git merge conflict (textual).
    Merge,
    /// Semantic conflict (logical incompatibility).
    Semantic,
    /// Build conflict (compilation error).
    Build,
    /// Test conflict (test failures).
    Test,
}

/// A detected conflict.
#[derive(Debug, Clone)]
pub struct Conflict {
    /// Conflict ID.
    pub id: tit_core::ConflictId,
    /// Conflict type.
    pub conflict_type: ConflictType,
    /// Affected file.
    pub file_path: PathBuf,
    /// Line range (start, end).
    pub line_range: Option<(usize, usize)>,
    /// Description.
    pub description: String,
    /// Execution IDs involved.
    pub executions: Vec<tit_core::ExecutionId>,
}

/// Conflict resolution strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionStrategy {
    /// Accept the first change (ours).
    AcceptOurs,
    /// Accept the second change (theirs).
    AcceptTheirs,
    /// Merge both changes.
    MergeBoth,
    /// Manual resolution required.
    Manual,
    /// Rollback to checkpoint.
    Rollback,
}

/// Resolution result.
#[derive(Debug, Clone)]
pub struct Resolution {
    /// Conflict ID.
    pub conflict_id: tit_core::ConflictId,
    /// Strategy used.
    pub strategy: ResolutionStrategy,
    /// Resulting content (if auto-resolved).
    pub resolved_content: Option<String>,
    /// Whether human review is needed.
    pub needs_review: bool,
}

/// A checkpoint for rollback.
#[derive(Debug, Clone)]
pub struct Checkpoint {
    /// Checkpoint ID.
    pub id: tit_core::CheckpointId,
    /// Git commit SHA.
    pub commit_sha: String,
    /// Description.
    pub description: String,
    /// Timestamp.
    pub created_at: u64,
}

/// Conflict detector and resolver.
#[derive(Debug)]
pub struct ConflictResolver {
    /// Maximum merge attempts before escalating.
    pub max_attempts: usize,
}

impl Default for ConflictResolver {
    fn default() -> Self {
        Self { max_attempts: 3 }
    }
}

impl ConflictResolver {
    /// Create a new conflict resolver.
    #[must_use]
    pub fn new(max_attempts: usize) -> Self {
        Self { max_attempts }
    }

    /// Detect conflicts in a file.
    pub fn detect_conflicts(&self, content: &str) -> Vec<ConflictMarker> {
        let mut markers = Vec::new();
        let mut in_conflict = false;
        let mut start_line = 0;

        for (i, line) in content.lines().enumerate() {
            if line.starts_with("<<<<<<<") {
                in_conflict = true;
                start_line = i;
            } else if line.starts_with(">>>>>>>") && in_conflict {
                markers.push(ConflictMarker {
                    start_line,
                    end_line: i,
                });
                in_conflict = false;
            }
        }

        markers
    }

    /// Attempt automatic resolution.
    pub fn auto_resolve(
        &self,
        _conflict: &Conflict,
        _strategy: ResolutionStrategy,
    ) -> Result<Resolution> {
        // This would implement actual resolution logic
        Err(ConflictError::CannotAutoResolve)
    }
}

/// A merge conflict marker location.
#[derive(Debug, Clone)]
pub struct ConflictMarker {
    /// Start line (<<<<<<< marker).
    pub start_line: usize,
    /// End line (>>>>>>> marker).
    pub end_line: usize,
}

/// Conflict errors.
#[derive(Debug, thiserror::Error)]
pub enum ConflictError {
    /// Cannot auto-resolve conflict.
    #[error("Cannot automatically resolve conflict")]
    CannotAutoResolve,

    /// Checkpoint not found.
    #[error("Checkpoint not found: {0}")]
    CheckpointNotFound(String),

    /// Rollback failed.
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),

    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for conflict operations.
pub type Result<T> = std::result::Result<T, ConflictError>;
