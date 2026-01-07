# tit-github

GitHub integration for TIT.

## Overview

Provides GitHub API integration via octocrab and local Git operations via gitoxide (gix).

## Features

- Issue and PR management
- Rate limiting and ETag caching
- GraphQL and REST API support
- Local Git repository operations
- Branch and commit management

## GitHub API

```rust
use tit_github::{GitHubConfig, Issue, PullRequest};

let config = GitHubConfig {
    token: Some("ghp_...".to_string()),
    owner: "Raudbjorn".to_string(),
    repo: "tit".to_string(),
    api_base_url: None, // Use default GitHub.com
};
```

### Issues

```rust
// Issue states
IssueState::Open
IssueState::Closed
```

### Pull Requests

```rust
// PR states
PullRequestState::Open
PullRequestState::Closed
PullRequestState::Merged
```

## Local Git Operations

```rust
use tit_github::GitRepo;

// Open repository
let repo = GitRepo::open(".".into())?;

// Get current branch
let branch = repo.current_branch()?;

// Create and checkout branch
repo.create_branch("feature/new-thing")?;
repo.checkout("feature/new-thing")?;
```

## Rate Limiting

The client implements automatic rate limiting to avoid GitHub API limits:
- Primary rate limit: 5,000 requests/hour
- Secondary rate limits: Burst protection
- Automatic retry with backoff

## License

MIT OR Apache-2.0
