# GitHub Integration Module

## Overview

The GitHub Integration module provides a robust client for GitHub API interactions, handling both REST and GraphQL endpoints, rate limiting, ETag caching, pagination, and data normalization.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         GITHUB CLIENT                                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                        REQUEST PIPELINE                              │   │
│  │                                                                      │   │
│  │   Request ───► Cache ───► Rate Limiter ───► API ───► Normalize      │   │
│  │       │         │             │               │           │          │   │
│  │       │         │             │               │           │          │   │
│  │       │    ETag Hit?      Throttle?       REST/GQL    Normalize     │   │
│  │       │    (304)          (wait)                      to Model      │   │
│  │       │         │             │               │           │          │   │
│  │       └─────────┴─────────────┴───────────────┴───────────┘          │   │
│  │                                                                      │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐               │
│  │ octocrab       │  │ graphql_client │  │ governor       │               │
│  │ (REST)         │  │ (GraphQL)      │  │ (Rate Limit)   │               │
│  └────────────────┘  └────────────────┘  └────────────────┘               │
│                                                                             │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐               │
│  │ ETag Cache     │  │ Paginator      │  │ Normalizer     │               │
│  └────────────────┘  └────────────────┘  └────────────────┘               │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## API Selection Strategy

GitHub provides both REST and GraphQL APIs. Each has strengths:

| Use Case | API | Rationale |
|----------|-----|-----------|
| Get PR draft status | REST | Simpler, single field |
| Get check-run logs | REST | Easier pagination |
| Simple CRUD (issues, labels) | REST | Well-documented |
| Review thread trees | GraphQL | Nested structure |
| Complex queries | GraphQL | Single request |
| Batch mutations | GraphQL | Atomic operations |
| Timeline traversal | GraphQL | Deep nesting |

```rust
// tit-github/src/api_selector.rs

/// Select optimal API for a given operation.
pub enum ApiChoice {
    Rest,
    GraphQL,
}

pub fn select_api(operation: &Operation) -> ApiChoice {
    match operation {
        Operation::GetPrDraftStatus => ApiChoice::Rest,
        Operation::GetCheckRunLogs => ApiChoice::Rest,
        Operation::ListIssues => ApiChoice::Rest,
        Operation::CreateComment => ApiChoice::Rest,

        Operation::GetReviewThreads => ApiChoice::GraphQL,
        Operation::GetTimelineEvents => ApiChoice::GraphQL,
        Operation::BatchResolveThreads => ApiChoice::GraphQL,
        Operation::GetNestedPrData => ApiChoice::GraphQL,
    }
}
```

---

## Rate Limiting

GitHub has two types of rate limits that we must handle:

### Primary Rate Limit
- 5,000 requests/hour for authenticated users
- Tracked via `X-RateLimit-Remaining` header

### Secondary Rate Limit (Abuse Detection)
- Triggers on "burstiness" and concurrent requests
- Returns 403 with `retry-after` header
- More aggressive than primary limit

```rust
// tit-github/src/rate_limiter.rs

use governor::{Quota, RateLimiter, Jitter};
use std::num::NonZeroU32;

/// Rate limiter for GitHub API.
pub struct GitHubRateLimiter {
    /// Primary rate limiter (requests per hour)
    primary: RateLimiter<NotKeyed, InMemoryState, DefaultClock>,

    /// Secondary rate limiter (anti-burst)
    secondary: RateLimiter<NotKeyed, InMemoryState, DefaultClock>,

    /// Remaining requests from last response
    remaining: AtomicU32,

    /// Reset time from last response
    reset_at: AtomicI64,
}

impl GitHubRateLimiter {
    pub fn new() -> Self {
        // Primary: 5000/hour ≈ 83/minute ≈ 1.4/second
        // We use 1/second to be safe
        let primary = RateLimiter::direct(Quota::per_second(NonZeroU32::new(1).unwrap()));

        // Secondary: Prevent bursts - max 10 concurrent, 100ms between
        let secondary = RateLimiter::direct(
            Quota::per_second(NonZeroU32::new(10).unwrap())
        );

        Self {
            primary,
            secondary,
            remaining: AtomicU32::new(5000),
            reset_at: AtomicI64::new(0),
        }
    }

    /// Wait until request is allowed.
    pub async fn wait(&self) {
        // Add jitter to avoid thundering herd
        let jitter = Jitter::up_to(Duration::from_millis(100));

        self.primary.until_ready_with_jitter(jitter).await;
        self.secondary.until_ready_with_jitter(jitter).await;
    }

    /// Update limits from response headers.
    pub fn update_from_response(&self, headers: &HeaderMap) {
        if let Some(remaining) = headers.get("x-ratelimit-remaining") {
            if let Ok(value) = remaining.to_str().unwrap_or("0").parse() {
                self.remaining.store(value, Ordering::Relaxed);
            }
        }

        if let Some(reset) = headers.get("x-ratelimit-reset") {
            if let Ok(value) = reset.to_str().unwrap_or("0").parse() {
                self.reset_at.store(value, Ordering::Relaxed);
            }
        }
    }

    /// Handle secondary rate limit (403 response).
    pub async fn handle_secondary_limit(&self, retry_after: u64) {
        tracing::warn!(
            retry_after_secs = retry_after,
            "Secondary rate limit hit, waiting"
        );

        tokio::time::sleep(Duration::from_secs(retry_after)).await;
    }

    /// Check if we should poll (adaptive polling).
    pub fn should_poll(&self, last_activity: DateTime<Utc>) -> Duration {
        let remaining = self.remaining.load(Ordering::Relaxed);

        // If low on quota, increase poll interval
        if remaining < 100 {
            Duration::from_secs(300) // 5 minutes
        } else if remaining < 500 {
            Duration::from_secs(120) // 2 minutes
        } else {
            // Adaptive based on activity
            let idle_time = Utc::now() - last_activity;
            if idle_time.num_minutes() > 30 {
                Duration::from_secs(300) // 5 minutes if idle
            } else {
                Duration::from_secs(30) // 30 seconds if active
            }
        }
    }
}
```

---

## ETag Caching

ETags allow conditional requests that don't count against rate limits when data hasn't changed.

```rust
// tit-github/src/cache.rs

use std::collections::HashMap;

/// ETag cache for conditional requests.
pub struct ETagCache {
    /// In-memory cache
    cache: RwLock<HashMap<String, CacheEntry>>,

    /// SQLite for persistence
    db: SqlitePool,
}

#[derive(Debug, Clone)]
struct CacheEntry {
    etag: String,
    data: serde_json::Value,
    cached_at: DateTime<Utc>,
}

impl ETagCache {
    /// Get cached data and ETag for a URL.
    pub async fn get(&self, url: &str) -> Option<(String, serde_json::Value)> {
        // Check memory cache first
        if let Some(entry) = self.cache.read().await.get(url) {
            return Some((entry.etag.clone(), entry.data.clone()));
        }

        // Check SQLite
        let row = sqlx::query!(
            "SELECT etag, data FROM etag_cache WHERE url = ?",
            url
        )
        .fetch_optional(&self.db)
        .await
        .ok()??;

        let data: serde_json::Value = serde_json::from_str(&row.data).ok()?;

        // Populate memory cache
        let entry = CacheEntry {
            etag: row.etag.clone(),
            data: data.clone(),
            cached_at: Utc::now(),
        };
        self.cache.write().await.insert(url.to_string(), entry);

        Some((row.etag, data))
    }

    /// Store data with ETag.
    pub async fn set(
        &self,
        url: &str,
        etag: &str,
        data: &serde_json::Value,
    ) -> Result<(), CacheError> {
        let data_str = serde_json::to_string(data)?;

        // Update SQLite
        sqlx::query!(
            r#"
            INSERT OR REPLACE INTO etag_cache (url, etag, data, cached_at)
            VALUES (?, ?, ?, CURRENT_TIMESTAMP)
            "#,
            url,
            etag,
            data_str,
        )
        .execute(&self.db)
        .await?;

        // Update memory cache
        let entry = CacheEntry {
            etag: etag.to_string(),
            data: data.clone(),
            cached_at: Utc::now(),
        };
        self.cache.write().await.insert(url.to_string(), entry);

        Ok(())
    }

    /// Clear expired entries.
    pub async fn cleanup(&self, max_age: Duration) -> Result<usize, CacheError> {
        let cutoff = Utc::now() - chrono::Duration::from_std(max_age).unwrap();

        let result = sqlx::query!(
            "DELETE FROM etag_cache WHERE cached_at < ?",
            cutoff.to_rfc3339()
        )
        .execute(&self.db)
        .await?;

        // Clear memory cache too
        self.cache.write().await.retain(|_, v| v.cached_at > cutoff);

        Ok(result.rows_affected() as usize)
    }
}
```

---

## Pagination

Generic paginator that works with both REST and GraphQL.

```rust
// tit-github/src/paginator.rs

/// Generic paginator for GitHub API.
pub struct Paginator<T> {
    _phantom: std::marker::PhantomData<T>,
}

/// REST pagination result.
pub struct RestPage<T> {
    pub items: Vec<T>,
    pub next_url: Option<String>,
}

/// GraphQL pagination result.
pub struct GraphQLPage<T> {
    pub items: Vec<T>,
    pub page_info: PageInfo,
}

#[derive(Debug, Clone)]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

impl<T> Paginator<T>
where
    T: DeserializeOwned,
{
    /// Paginate REST endpoint.
    pub async fn paginate_rest<F, Fut>(
        client: &GitHubClient,
        initial_url: &str,
        per_page: usize,
        f: F,
    ) -> Result<Vec<T>, GitHubError>
    where
        F: Fn(&str) -> Fut,
        Fut: Future<Output = Result<RestPage<T>, GitHubError>>,
    {
        let mut all_items = vec![];
        let mut url = Some(format!("{}?per_page={}", initial_url, per_page));

        while let Some(current_url) = url {
            client.rate_limiter.wait().await;

            let page = f(&current_url).await?;
            all_items.extend(page.items);
            url = page.next_url;

            // Safety limit
            if all_items.len() > 10_000 {
                tracing::warn!("Pagination safety limit reached");
                break;
            }
        }

        Ok(all_items)
    }

    /// Paginate GraphQL query.
    pub async fn paginate_graphql<Q, F, Fut>(
        client: &GitHubClient,
        f: F,
    ) -> Result<Vec<T>, GitHubError>
    where
        F: Fn(Option<String>) -> Fut,
        Fut: Future<Output = Result<GraphQLPage<T>, GitHubError>>,
    {
        let mut all_items = vec![];
        let mut cursor: Option<String> = None;

        loop {
            client.rate_limiter.wait().await;

            let page = f(cursor).await?;
            all_items.extend(page.items);

            if !page.page_info.has_next_page {
                break;
            }

            cursor = page.page_info.end_cursor;

            // Safety limit
            if all_items.len() > 10_000 {
                tracing::warn!("Pagination safety limit reached");
                break;
            }
        }

        Ok(all_items)
    }
}
```

---

## GitHub Client

The main client that coordinates all GitHub interactions.

```rust
// tit-github/src/client.rs

use octocrab::Octocrab;

/// GitHub client with rate limiting, caching, and normalization.
pub struct GitHubClient {
    /// octocrab instance
    octocrab: Octocrab,

    /// Rate limiter
    rate_limiter: GitHubRateLimiter,

    /// ETag cache
    etag_cache: ETagCache,

    /// Current repository
    repo: RepoRef,

    /// Auth token capabilities
    capabilities: TokenCapabilities,
}

#[derive(Debug, Clone)]
pub struct TokenCapabilities {
    pub can_write: bool,
    pub can_admin: bool,
    pub can_push: bool,
}

impl GitHubClient {
    /// Create client from environment/config.
    pub async fn new(repo: RepoRef, db: SqlitePool) -> Result<Self, GitHubError> {
        // Get token from gh CLI or environment
        let token = Self::get_token().await?;

        let octocrab = Octocrab::builder()
            .personal_token(token)
            .build()?;

        // Check token capabilities
        let capabilities = Self::check_capabilities(&octocrab, &repo).await?;

        Ok(Self {
            octocrab,
            rate_limiter: GitHubRateLimiter::new(),
            etag_cache: ETagCache::new(db),
            repo,
            capabilities,
        })
    }

    /// Get token from gh CLI.
    async fn get_token() -> Result<String, GitHubError> {
        let output = tokio::process::Command::new("gh")
            .args(["auth", "token"])
            .output()
            .await?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(GitHubError::AuthFailed(
                "Failed to get token from gh CLI".into()
            ))
        }
    }

    /// Check what this token can do.
    async fn check_capabilities(
        octocrab: &Octocrab,
        repo: &RepoRef,
    ) -> Result<TokenCapabilities, GitHubError> {
        let repo_data = octocrab
            .repos(&repo.owner, &repo.name)
            .get()
            .await?;

        Ok(TokenCapabilities {
            can_write: repo_data.permissions.as_ref()
                .map(|p| p.push.unwrap_or(false))
                .unwrap_or(false),
            can_admin: repo_data.permissions.as_ref()
                .map(|p| p.admin.unwrap_or(false))
                .unwrap_or(false),
            can_push: repo_data.permissions.as_ref()
                .map(|p| p.push.unwrap_or(false))
                .unwrap_or(false),
        })
    }

    // ─────────────────────────────────────────────────────────────────────
    // Issues
    // ─────────────────────────────────────────────────────────────────────

    /// Get issue by number.
    pub async fn get_issue(&self, number: u64) -> Result<Issue, GitHubError> {
        self.rate_limiter.wait().await;

        let issue = self.octocrab
            .issues(&self.repo.owner, &self.repo.name)
            .get(number)
            .await?;

        Ok(self.normalize_issue(issue))
    }

    /// List issues with optional filters.
    pub async fn list_issues(&self, state: IssueState) -> Result<Vec<Issue>, GitHubError> {
        let url = format!(
            "/repos/{}/{}/issues",
            self.repo.owner, self.repo.name
        );

        let issues = Paginator::paginate_rest(
            self,
            &url,
            100,
            |url| async move {
                self.rate_limiter.wait().await;
                // Implementation...
                Ok(RestPage { items: vec![], next_url: None })
            },
        ).await?;

        Ok(issues.into_iter().map(|i| self.normalize_issue(i)).collect())
    }

    // ─────────────────────────────────────────────────────────────────────
    // Pull Requests
    // ─────────────────────────────────────────────────────────────────────

    /// Get PR by number.
    pub async fn get_pr(&self, number: u64) -> Result<PullRequest, GitHubError> {
        self.rate_limiter.wait().await;

        let pr = self.octocrab
            .pulls(&self.repo.owner, &self.repo.name)
            .get(number)
            .await?;

        Ok(self.normalize_pr(pr))
    }

    /// Get PR review threads via GraphQL.
    pub async fn get_review_threads(&self, pr_number: u64) -> Result<Vec<ReviewThread>, GitHubError> {
        let query = r#"
            query($owner: String!, $name: String!, $number: Int!, $cursor: String) {
                repository(owner: $owner, name: $name) {
                    pullRequest(number: $number) {
                        reviewThreads(first: 100, after: $cursor) {
                            pageInfo {
                                hasNextPage
                                endCursor
                            }
                            nodes {
                                id
                                isResolved
                                isOutdated
                                path
                                line
                                comments(first: 100) {
                                    nodes {
                                        id
                                        author { login }
                                        body
                                        createdAt
                                    }
                                }
                            }
                        }
                    }
                }
            }
        "#;

        let threads = Paginator::paginate_graphql(self, |cursor| async move {
            self.rate_limiter.wait().await;

            let response: serde_json::Value = self.octocrab
                .graphql(&serde_json::json!({
                    "query": query,
                    "variables": {
                        "owner": self.repo.owner,
                        "name": self.repo.name,
                        "number": pr_number,
                        "cursor": cursor,
                    }
                }))
                .await?;

            // Parse response into GraphQLPage<ReviewThread>
            self.parse_review_threads_response(response)
        }).await?;

        Ok(threads)
    }

    // ─────────────────────────────────────────────────────────────────────
    // Mutations
    // ─────────────────────────────────────────────────────────────────────

    /// Resolve a review thread.
    pub async fn resolve_thread(&self, thread_id: &str) -> Result<(), GitHubError> {
        if !self.capabilities.can_write {
            return Err(GitHubError::InsufficientPermissions(
                "Token cannot write to repository".into()
            ));
        }

        self.rate_limiter.wait().await;

        let mutation = r#"
            mutation($threadId: ID!) {
                resolveReviewThread(input: {threadId: $threadId}) {
                    thread { id isResolved }
                }
            }
        "#;

        self.octocrab
            .graphql(&serde_json::json!({
                "query": mutation,
                "variables": {
                    "threadId": thread_id,
                }
            }))
            .await?;

        Ok(())
    }

    /// Batch resolve multiple threads.
    pub async fn batch_resolve_threads(&self, thread_ids: &[String]) -> Result<(), GitHubError> {
        if thread_ids.is_empty() {
            return Ok(());
        }

        // Build mutation with aliases for batching
        let mut mutation = String::from("mutation {");
        for (i, id) in thread_ids.iter().enumerate() {
            mutation.push_str(&format!(
                r#"
                r{}: resolveReviewThread(input: {{threadId: "{}"}}) {{
                    thread {{ id }}
                }}
                "#,
                i, id
            ));
        }
        mutation.push('}');

        self.rate_limiter.wait().await;

        self.octocrab
            .graphql(&serde_json::json!({
                "query": mutation,
            }))
            .await?;

        Ok(())
    }

    /// Create a comment on a PR.
    pub async fn create_pr_comment(
        &self,
        pr_number: u64,
        body: &str,
    ) -> Result<(), GitHubError> {
        self.rate_limiter.wait().await;

        self.octocrab
            .issues(&self.repo.owner, &self.repo.name)
            .create_comment(pr_number, body)
            .await?;

        Ok(())
    }

    // ─────────────────────────────────────────────────────────────────────
    // Normalization
    // ─────────────────────────────────────────────────────────────────────

    fn normalize_issue(&self, issue: octocrab::models::issues::Issue) -> Issue {
        Issue {
            id: IssueId(issue.id.0 as i64),
            github_number: issue.number,
            repo: self.repo.clone(),
            title: issue.title,
            body: issue.body,
            state: match issue.state {
                octocrab::models::IssueState::Open => IssueState::Open,
                octocrab::models::IssueState::Closed => IssueState::Closed,
                _ => IssueState::Open,
            },
            labels: issue.labels.into_iter().map(|l| Label {
                name: l.name,
                color: l.color,
                description: l.description,
            }).collect(),
            assignees: issue.assignees.into_iter().map(|a| User {
                login: a.login,
                id: a.id.0 as i64,
                avatar_url: Some(a.avatar_url.to_string()),
            }).collect(),
            milestone: issue.milestone.map(|m| Milestone {
                number: m.number,
                title: m.title,
                due_on: m.due_on,
            }),
            feature_id: None,
            task_ids: vec![],
            etag: None,
            fetched_at: Utc::now(),
            created_at: issue.created_at,
            updated_at: issue.updated_at,
            closed_at: issue.closed_at,
        }
    }

    fn normalize_pr(&self, pr: octocrab::models::pulls::PullRequest) -> PullRequest {
        PullRequest {
            number: pr.number,
            title: pr.title.unwrap_or_default(),
            body: pr.body,
            state: pr.state.map(|s| format!("{:?}", s)).unwrap_or_default(),
            draft: pr.draft.unwrap_or(false),
            head_sha: pr.head.sha,
            base_branch: pr.base.ref_field,
            author: pr.user.map(|u| User {
                login: u.login,
                id: u.id.0 as i64,
                avatar_url: Some(u.avatar_url.to_string()),
            }),
            created_at: pr.created_at,
            updated_at: pr.updated_at,
            merged_at: pr.merged_at,
        }
    }
}
```

---

## Comment Positioning

Handle the complexity of PR comment line positioning.

```rust
// tit-github/src/comments.rs

/// Handle PR comment positioning (outdated hunks, rebases).
pub struct CommentPositioner {
    git: GitClient,
}

impl CommentPositioner {
    /// Map old comment position to current code.
    pub async fn map_position(
        &self,
        comment: &ReviewComment,
        current_head: &str,
    ) -> Result<Option<MappedPosition>, PositioningError> {
        // If comment is not outdated, use original position
        if !comment.is_outdated {
            return Ok(Some(MappedPosition {
                path: comment.path.clone(),
                line: comment.line,
                is_exact: true,
            }));
        }

        // Try to map via diff
        let original_sha = comment.original_commit_sha.as_ref()
            .ok_or(PositioningError::MissingOriginalSha)?;

        // Get diff between original commit and current head
        let diff = self.git.diff(original_sha, current_head).await?;

        // Find the hunk containing the original line
        if let Some(mapping) = self.find_line_in_diff(&diff, &comment.path, comment.line) {
            Ok(Some(MappedPosition {
                path: comment.path.clone(),
                line: Some(mapping.new_line),
                is_exact: mapping.is_exact,
            }))
        } else {
            // Line was deleted or significantly changed
            Ok(None)
        }
    }

    /// Create comment with correct positioning.
    pub async fn create_positioned_comment(
        &self,
        client: &GitHubClient,
        pr_number: u64,
        path: &str,
        line: u32,
        side: DiffSide,
        body: &str,
    ) -> Result<(), GitHubError> {
        // Use new-style positioning (line/side) instead of deprecated position
        let params = serde_json::json!({
            "body": body,
            "path": path,
            "line": line,
            "side": match side {
                DiffSide::Left => "LEFT",
                DiffSide::Right => "RIGHT",
            },
        });

        client.octocrab
            .pulls(&client.repo.owner, &client.repo.name)
            .create_review_comment(pr_number, params)
            .await?;

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct MappedPosition {
    pub path: String,
    pub line: Option<u32>,
    pub is_exact: bool, // True if exact line mapping, false if approximate
}

#[derive(Debug, Clone, Copy)]
pub enum DiffSide {
    Left,  // Original/base
    Right, // New/head
}
```

---

## Checkpoint Tracking

Track what we've seen to avoid reprocessing.

```rust
// tit-github/src/checkpoints.rs

/// Track PR state for incremental updates.
pub struct PrCheckpoint {
    pub pr_number: u64,
    pub repo: RepoRef,
    pub last_review_id: Option<String>,
    pub last_comment_id: Option<String>,
    pub last_head_sha: String,
    pub last_event_id: Option<String>,
    pub updated_at: DateTime<Utc>,
}

impl PrCheckpoint {
    /// Load checkpoint from database.
    pub async fn load(
        db: &SqlitePool,
        repo: &RepoRef,
        pr_number: u64,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(
            PrCheckpoint,
            r#"
            SELECT
                pr_number,
                repo,
                last_review_id,
                last_comment_id,
                last_head_sha,
                last_event_id,
                updated_at
            FROM pr_checkpoints
            WHERE repo = ? AND pr_number = ?
            "#,
            repo.full_name(),
            pr_number as i64,
        )
        .fetch_optional(db)
        .await
    }

    /// Save checkpoint to database.
    pub async fn save(&self, db: &SqlitePool) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT OR REPLACE INTO pr_checkpoints
            (pr_number, repo, last_review_id, last_comment_id, last_head_sha, last_event_id, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP)
            "#,
            self.pr_number as i64,
            self.repo.full_name(),
            self.last_review_id,
            self.last_comment_id,
            self.last_head_sha,
            self.last_event_id,
        )
        .execute(db)
        .await?;

        Ok(())
    }

    /// Get new events since checkpoint.
    pub async fn get_delta(
        &self,
        client: &GitHubClient,
    ) -> Result<PrDelta, GitHubError> {
        let mut delta = PrDelta::default();

        // Check if HEAD changed
        let pr = client.get_pr(self.pr_number).await?;
        if pr.head_sha != self.last_head_sha {
            delta.head_changed = true;
            delta.new_head_sha = Some(pr.head_sha.clone());
        }

        // Get new reviews
        let reviews = client.get_reviews(self.pr_number).await?;
        for review in reviews {
            if self.last_review_id.as_ref().map_or(true, |last| review.id > *last) {
                delta.new_reviews.push(review);
            }
        }

        // Get new review threads
        let threads = client.get_review_threads(self.pr_number).await?;
        for thread in threads {
            if !thread.is_resolved {
                // Check if any comment is new
                let has_new_comment = thread.comments.iter().any(|c| {
                    self.last_comment_id.as_ref().map_or(true, |last| c.id > *last)
                });
                if has_new_comment {
                    delta.new_threads.push(thread);
                }
            }
        }

        Ok(delta)
    }
}

#[derive(Debug, Default)]
pub struct PrDelta {
    pub head_changed: bool,
    pub new_head_sha: Option<String>,
    pub new_reviews: Vec<Review>,
    pub new_threads: Vec<ReviewThread>,
}
```

---

## Configuration

```toml
# ~/.tit/config.toml

[github]
# Token source: "gh" (use gh CLI), "env" (GITHUB_TOKEN env var), or explicit token
token_source = "gh"

# API preference
prefer_graphql = false

# Rate limiting
requests_per_second = 1
max_burst = 10

# Caching
etag_cache_max_age_hours = 24
max_cache_entries = 10000

# Polling
poll_interval_active_secs = 30
poll_interval_idle_secs = 300

# Pagination
default_page_size = 100
max_items_per_query = 10000
```
