//! TIT GitHub - GitHub integration and Git operations.
//!
//! Provides GitHub API integration via octocrab and local Git operations
//! via gitoxide (gix).

#![warn(missing_docs)]

use std::path::PathBuf;

/// GitHub configuration.
#[derive(Debug, Clone)]
pub struct GitHubConfig {
    /// GitHub token for API access.
    pub token: Option<String>,
    /// Repository owner.
    pub owner: String,
    /// Repository name.
    pub repo: String,
    /// Base URL for GitHub API (for enterprise).
    pub api_base_url: Option<String>,
}

/// A GitHub issue.
#[derive(Debug, Clone)]
pub struct Issue {
    /// Issue number.
    pub number: u64,
    /// Issue title.
    pub title: String,
    /// Issue body.
    pub body: Option<String>,
    /// Issue state.
    pub state: IssueState,
    /// Labels.
    pub labels: Vec<String>,
    /// Assignees.
    pub assignees: Vec<String>,
}

/// Issue state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueState {
    /// Open issue.
    Open,
    /// Closed issue.
    Closed,
}

/// A pull request.
#[derive(Debug, Clone)]
pub struct PullRequest {
    /// PR number.
    pub number: u64,
    /// PR title.
    pub title: String,
    /// PR body.
    pub body: Option<String>,
    /// PR state.
    pub state: PullRequestState,
    /// Head branch.
    pub head_branch: String,
    /// Base branch.
    pub base_branch: String,
    /// Whether it's a draft.
    pub draft: bool,
}

/// Pull request state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullRequestState {
    /// Open PR.
    Open,
    /// Closed PR (not merged).
    Closed,
    /// Merged PR.
    Merged,
}

/// Git branch information.
#[derive(Debug, Clone)]
pub struct Branch {
    /// Branch name.
    pub name: String,
    /// HEAD commit SHA.
    pub head_sha: String,
    /// Whether it's the current branch.
    pub is_current: bool,
}

/// Git commit information.
#[derive(Debug, Clone)]
pub struct Commit {
    /// Commit SHA.
    pub sha: String,
    /// Commit message.
    pub message: String,
    /// Author name.
    pub author: String,
    /// Author email.
    pub author_email: String,
}

/// Local Git repository wrapper.
#[derive(Debug)]
pub struct GitRepo {
    /// Repository path.
    pub path: PathBuf,
}

impl GitRepo {
    /// Open a Git repository at the given path.
    pub fn open(path: PathBuf) -> Result<Self> {
        // Verify it's a git repository
        if !path.join(".git").exists() && !path.join("HEAD").exists() {
            return Err(GitHubError::NotARepository(path));
        }
        Ok(Self { path })
    }

    /// Get the current branch name.
    pub fn current_branch(&self) -> Result<String> {
        // This would use gix in the actual implementation
        Ok("main".to_string())
    }

    /// Create a new branch.
    pub fn create_branch(&self, _name: &str) -> Result<()> {
        // This would use gix in the actual implementation
        Ok(())
    }

    /// Checkout a branch.
    pub fn checkout(&self, _branch: &str) -> Result<()> {
        // This would use gix in the actual implementation
        Ok(())
    }
}

/// GitHub/Git errors.
#[derive(Debug, thiserror::Error)]
pub enum GitHubError {
    /// Not a Git repository.
    #[error("Not a Git repository: {0}")]
    NotARepository(PathBuf),

    /// GitHub API error.
    #[error("GitHub API error: {0}")]
    ApiError(String),

    /// Git operation error.
    #[error("Git operation failed: {0}")]
    GitError(String),

    /// Authentication error.
    #[error("Authentication required")]
    AuthRequired,

    /// Rate limited.
    #[error("Rate limited, retry after {0} seconds")]
    RateLimited(u64),
}

/// Result type for GitHub operations.
pub type Result<T> = std::result::Result<T, GitHubError>;
