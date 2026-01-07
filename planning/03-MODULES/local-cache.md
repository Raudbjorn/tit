# Local Cache Module

## Overview

The Local Cache module provides persistent storage using SQLite. It serves as the "event lake" for cross-PR pattern detection, caches GitHub API responses, stores execution history, and enables offline operation.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              LOCAL CACHE                                     │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ~/.tit/cache/tit.db                                                        │
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                         CORE TABLES                                   │  │
│  │                                                                       │  │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐     │  │
│  │  │  features  │  │   issues   │  │   tasks    │  │ executions │     │  │
│  │  └────────────┘  └────────────┘  └────────────┘  └────────────┘     │  │
│  │                                                                       │  │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐     │  │
│  │  │   plans    │  │ conflicts  │  │ checkpoints│  │ token_usage│     │  │
│  │  └────────────┘  └────────────┘  └────────────┘  └────────────┘     │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                         CACHE TABLES                                  │  │
│  │                                                                       │  │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐                      │  │
│  │  │ etag_cache │  │context_cache│ │pr_checkpoints│                    │  │
│  │  └────────────┘  └────────────┘  └────────────┘                      │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                       EVENT LAKE TABLES                               │  │
│  │                                                                       │  │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐     │  │
│  │  │ pr_events  │  │ co_changes │  │  patterns  │  │  hotspots  │     │  │
│  │  └────────────┘  └────────────┘  └────────────┘  └────────────┘     │  │
│  │                                                                       │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Schema Definition

```sql
-- migrations/001_initial_schema.sql

-- ═══════════════════════════════════════════════════════════════════════════
-- CORE TABLES
-- ═══════════════════════════════════════════════════════════════════════════

-- Features (aggregate of related issues)
CREATE TABLE IF NOT EXISTS features (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'backlog'
        CHECK (status IN ('backlog', 'planning', 'in_progress', 'review', 'completed', 'abandoned')),
    repo TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_features_status ON features(status);
CREATE INDEX idx_features_repo ON features(repo);

-- Issues (GitHub issues with local enrichment)
CREATE TABLE IF NOT EXISTS issues (
    id INTEGER PRIMARY KEY,
    github_id INTEGER UNIQUE NOT NULL,
    github_number INTEGER NOT NULL,
    repo TEXT NOT NULL,
    feature_id TEXT REFERENCES features(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    body TEXT,
    state TEXT NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'closed')),
    labels TEXT,  -- JSON array
    assignees TEXT,  -- JSON array
    milestone_number INTEGER,
    milestone_title TEXT,
    etag TEXT,
    fetched_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    closed_at TIMESTAMP
);

CREATE INDEX idx_issues_github ON issues(repo, github_number);
CREATE INDEX idx_issues_feature ON issues(feature_id);
CREATE INDEX idx_issues_state ON issues(state);

-- Tasks (atomic work units)
CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    issue_id INTEGER REFERENCES issues(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    task_type TEXT NOT NULL DEFAULT 'feature'
        CHECK (task_type IN ('bug_fix', 'feature', 'refactor', 'documentation', 'testing', 'infra', 'analysis')),
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'blocked', 'running', 'completed', 'failed', 'retrying', 'abandoned', 'cancelled')),
    complexity INTEGER DEFAULT 5 CHECK (complexity BETWEEN 1 AND 10),
    expected_files TEXT,  -- JSON array
    depends_on TEXT,  -- JSON array of task IDs
    assigned_agent TEXT,
    retry_count INTEGER DEFAULT 0,
    max_retries INTEGER DEFAULT 3,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    started_at TIMESTAMP,
    completed_at TIMESTAMP
);

CREATE INDEX idx_tasks_issue ON tasks(issue_id);
CREATE INDEX idx_tasks_status ON tasks(status);

-- Executions (task execution attempts)
CREATE TABLE IF NOT EXISTS executions (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    agent_id TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'initializing'
        CHECK (status IN ('initializing', 'running', 'succeeded', 'failed', 'timed_out', 'cancelled')),
    context_hash TEXT,
    tokens_input INTEGER,
    tokens_output INTEGER,
    cost_usd REAL,
    stdout TEXT,
    stderr TEXT,
    exit_code INTEGER,
    files_modified TEXT,  -- JSON array
    commit_sha TEXT,
    error_kind TEXT,
    error_message TEXT,
    started_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    completed_at TIMESTAMP
);

CREATE INDEX idx_executions_task ON executions(task_id);
CREATE INDEX idx_executions_agent ON executions(agent_id);
CREATE INDEX idx_executions_status ON executions(status);

-- Plans (versioned feature plans)
CREATE TABLE IF NOT EXISTS plans (
    id TEXT PRIMARY KEY,
    feature_id TEXT NOT NULL REFERENCES features(id) ON DELETE CASCADE,
    version INTEGER NOT NULL DEFAULT 1,
    content TEXT NOT NULL,
    sections TEXT,  -- JSON array
    author_type TEXT NOT NULL CHECK (author_type IN ('human', 'agent')),
    author_id TEXT,
    approval_status TEXT DEFAULT 'draft'
        CHECK (approval_status IN ('draft', 'pending_review', 'approved', 'rejected')),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    approved_at TIMESTAMP,
    UNIQUE(feature_id, version)
);

CREATE INDEX idx_plans_feature ON plans(feature_id);

-- Conflicts
CREATE TABLE IF NOT EXISTS conflicts (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    conflict_type TEXT NOT NULL,
    files TEXT NOT NULL,  -- JSON array
    description TEXT NOT NULL,
    suggested_resolutions TEXT,  -- JSON array
    resolution_strategy TEXT,
    resolution_description TEXT,
    detected_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    resolved_at TIMESTAMP
);

CREATE INDEX idx_conflicts_task ON conflicts(task_id);

-- Checkpoints (crash recovery)
CREATE TABLE IF NOT EXISTS checkpoints (
    id TEXT PRIMARY KEY,
    feature_id TEXT REFERENCES features(id),
    task_states TEXT NOT NULL,  -- JSON object
    execution_states TEXT NOT NULL,  -- JSON object
    completed_task_count INTEGER NOT NULL,
    total_task_count INTEGER NOT NULL,
    repo_head_sha TEXT NOT NULL,
    dirty_files TEXT,  -- JSON array
    file_path TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_checkpoints_feature ON checkpoints(feature_id);
CREATE INDEX idx_checkpoints_created ON checkpoints(created_at DESC);

-- Token usage tracking
CREATE TABLE IF NOT EXISTS token_usage (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider TEXT NOT NULL,
    agent_id TEXT NOT NULL,
    task_id TEXT REFERENCES tasks(id),
    tokens_input INTEGER NOT NULL DEFAULT 0,
    tokens_output INTEGER NOT NULL DEFAULT 0,
    cost_usd REAL NOT NULL DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_token_usage_provider ON token_usage(provider);
CREATE INDEX idx_token_usage_task ON token_usage(task_id);
CREATE INDEX idx_token_usage_date ON token_usage(DATE(created_at));


-- ═══════════════════════════════════════════════════════════════════════════
-- CACHE TABLES
-- ═══════════════════════════════════════════════════════════════════════════

-- ETag cache for GitHub API
CREATE TABLE IF NOT EXISTS etag_cache (
    url TEXT PRIMARY KEY,
    etag TEXT NOT NULL,
    data TEXT NOT NULL,  -- JSON
    cached_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_etag_cache_date ON etag_cache(cached_at);

-- Context cache (semantic caching)
CREATE TABLE IF NOT EXISTS context_cache (
    hash TEXT PRIMARY KEY,
    prompt_template TEXT NOT NULL,
    context_hash TEXT NOT NULL,
    model_version TEXT NOT NULL,
    response TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    ttl_seconds INTEGER DEFAULT 86400
);

CREATE INDEX idx_context_cache_date ON context_cache(created_at);

-- PR checkpoint tracking
CREATE TABLE IF NOT EXISTS pr_checkpoints (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    repo TEXT NOT NULL,
    pr_number INTEGER NOT NULL,
    last_review_id TEXT,
    last_comment_id TEXT,
    last_head_sha TEXT NOT NULL,
    last_event_id TEXT,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(repo, pr_number)
);

CREATE INDEX idx_pr_checkpoints_repo ON pr_checkpoints(repo);


-- ═══════════════════════════════════════════════════════════════════════════
-- EVENT LAKE TABLES (for pattern detection)
-- ═══════════════════════════════════════════════════════════════════════════

-- PR events (normalized)
CREATE TABLE IF NOT EXISTS pr_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    repo TEXT NOT NULL,
    pr_number INTEGER NOT NULL,
    event_type TEXT NOT NULL,
    actor TEXT,
    payload TEXT,  -- JSON
    github_event_id TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_pr_events_repo ON pr_events(repo);
CREATE INDEX idx_pr_events_pr ON pr_events(repo, pr_number);
CREATE INDEX idx_pr_events_type ON pr_events(event_type);
CREATE INDEX idx_pr_events_date ON pr_events(created_at);

-- File co-change relationships
CREATE TABLE IF NOT EXISTS co_changes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    repo TEXT NOT NULL,
    file_a TEXT NOT NULL,
    file_b TEXT NOT NULL,
    co_occurrence_count INTEGER DEFAULT 1,
    last_seen TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(repo, file_a, file_b)
);

CREATE INDEX idx_co_changes_repo ON co_changes(repo);
CREATE INDEX idx_co_changes_file_a ON co_changes(repo, file_a);

-- Detected patterns
CREATE TABLE IF NOT EXISTS patterns (
    id TEXT PRIMARY KEY,
    pattern_type TEXT NOT NULL,
    repo TEXT NOT NULL,
    description TEXT NOT NULL,
    paths TEXT,  -- JSON array
    confidence REAL NOT NULL DEFAULT 0.5,
    evidence TEXT,  -- JSON array
    occurrence_count INTEGER DEFAULT 1,
    first_detected TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    last_confirmed TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_patterns_repo ON patterns(repo);
CREATE INDEX idx_patterns_type ON patterns(pattern_type);

-- Hotspot tracking
CREATE TABLE IF NOT EXISTS hotspots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    repo TEXT NOT NULL,
    path TEXT NOT NULL,
    pr_count_30d INTEGER DEFAULT 0,
    review_thread_count INTEGER DEFAULT 0,
    ci_failure_count INTEGER DEFAULT 0,
    last_updated TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(repo, path)
);

CREATE INDEX idx_hotspots_repo ON hotspots(repo);
CREATE INDEX idx_hotspots_score ON hotspots(pr_count_30d DESC, review_thread_count DESC);


-- ═══════════════════════════════════════════════════════════════════════════
-- TRIGGERS
-- ═══════════════════════════════════════════════════════════════════════════

-- Update timestamps automatically
CREATE TRIGGER update_features_timestamp
    AFTER UPDATE ON features
    BEGIN
        UPDATE features SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
    END;

CREATE TRIGGER update_issues_timestamp
    AFTER UPDATE ON issues
    BEGIN
        UPDATE issues SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
    END;
```

---

## Repository Layer

```rust
// tit-core/src/cache/repository.rs

use sqlx::{SqlitePool, Row};

/// Repository for database operations.
pub struct Repository {
    pool: SqlitePool,
}

impl Repository {
    /// Create repository from connection pool.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // ─────────────────────────────────────────────────────────────────────
    // Features
    // ─────────────────────────────────────────────────────────────────────

    pub async fn get_feature(&self, id: &FeatureId) -> Result<Option<Feature>, DbError> {
        sqlx::query_as!(
            Feature,
            r#"
            SELECT
                id, name, description, status as "status: _",
                repo, created_at, updated_at
            FROM features
            WHERE id = ?
            "#,
            id.0.to_string()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(DbError::from)
    }

    pub async fn save_feature(&self, feature: &Feature) -> Result<(), DbError> {
        sqlx::query!(
            r#"
            INSERT INTO features (id, name, description, status, repo, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                status = excluded.status,
                updated_at = CURRENT_TIMESTAMP
            "#,
            feature.id.0.to_string(),
            feature.name,
            feature.description,
            feature.status.as_str(),
            feature.repo.full_name(),
            feature.created_at,
            feature.updated_at,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_features(&self, repo: &RepoRef, status: Option<FeatureStatus>) -> Result<Vec<Feature>, DbError> {
        let repo_name = repo.full_name();

        if let Some(status) = status {
            sqlx::query_as!(
                Feature,
                r#"
                SELECT id, name, description, status as "status: _", repo, created_at, updated_at
                FROM features
                WHERE repo = ? AND status = ?
                ORDER BY updated_at DESC
                "#,
                repo_name,
                status.as_str()
            )
            .fetch_all(&self.pool)
            .await
            .map_err(DbError::from)
        } else {
            sqlx::query_as!(
                Feature,
                r#"
                SELECT id, name, description, status as "status: _", repo, created_at, updated_at
                FROM features
                WHERE repo = ?
                ORDER BY updated_at DESC
                "#,
                repo_name
            )
            .fetch_all(&self.pool)
            .await
            .map_err(DbError::from)
        }
    }

    // ─────────────────────────────────────────────────────────────────────
    // Tasks
    // ─────────────────────────────────────────────────────────────────────

    pub async fn get_task(&self, id: &TaskId) -> Result<Option<Task>, DbError> {
        sqlx::query_as!(
            Task,
            r#"
            SELECT
                id, issue_id, description, task_type as "task_type: _",
                status as "status: _", complexity, expected_files,
                depends_on, assigned_agent, retry_count, max_retries,
                created_at, started_at, completed_at
            FROM tasks
            WHERE id = ?
            "#,
            id.0.to_string()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(DbError::from)
    }

    pub async fn save_task(&self, task: &Task) -> Result<(), DbError> {
        let expected_files = serde_json::to_string(&task.expected_files)?;
        let depends_on = serde_json::to_string(&task.depends_on)?;

        sqlx::query!(
            r#"
            INSERT INTO tasks (
                id, issue_id, description, task_type, status, complexity,
                expected_files, depends_on, assigned_agent, retry_count,
                max_retries, created_at, started_at, completed_at
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                status = excluded.status,
                assigned_agent = excluded.assigned_agent,
                retry_count = excluded.retry_count,
                started_at = excluded.started_at,
                completed_at = excluded.completed_at
            "#,
            task.id.0.to_string(),
            task.issue_id.0,
            task.description,
            task.task_type.as_str(),
            task.status.as_str(),
            task.complexity as i32,
            expected_files,
            depends_on,
            task.assigned_agent.as_ref().map(|a| a.0.as_str()),
            task.retry_count as i32,
            task.max_retries as i32,
            task.created_at,
            task.started_at,
            task.completed_at,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_tasks_for_issue(&self, issue_id: &IssueId) -> Result<Vec<Task>, DbError> {
        sqlx::query_as!(
            Task,
            r#"
            SELECT
                id, issue_id, description, task_type as "task_type: _",
                status as "status: _", complexity, expected_files,
                depends_on, assigned_agent, retry_count, max_retries,
                created_at, started_at, completed_at
            FROM tasks
            WHERE issue_id = ?
            ORDER BY created_at
            "#,
            issue_id.0
        )
        .fetch_all(&self.pool)
        .await
        .map_err(DbError::from)
    }

    pub async fn update_task_status(&self, id: &TaskId, status: TaskStatus) -> Result<(), DbError> {
        let now = if status == TaskStatus::Running {
            Some(Utc::now())
        } else {
            None
        };

        let completed = if matches!(status, TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Abandoned) {
            Some(Utc::now())
        } else {
            None
        };

        sqlx::query!(
            r#"
            UPDATE tasks
            SET status = ?,
                started_at = COALESCE(?, started_at),
                completed_at = ?
            WHERE id = ?
            "#,
            status.as_str(),
            now,
            completed,
            id.0.to_string()
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // ─────────────────────────────────────────────────────────────────────
    // Executions
    // ─────────────────────────────────────────────────────────────────────

    pub async fn save_execution(&self, exec: &Execution) -> Result<(), DbError> {
        let files_modified = serde_json::to_string(&exec.files_modified)?;

        sqlx::query!(
            r#"
            INSERT INTO executions (
                id, task_id, agent_id, status, context_hash,
                tokens_input, tokens_output, cost_usd,
                stdout, stderr, exit_code, files_modified, commit_sha,
                error_kind, error_message, started_at, completed_at
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                status = excluded.status,
                tokens_input = excluded.tokens_input,
                tokens_output = excluded.tokens_output,
                cost_usd = excluded.cost_usd,
                stdout = excluded.stdout,
                stderr = excluded.stderr,
                exit_code = excluded.exit_code,
                files_modified = excluded.files_modified,
                commit_sha = excluded.commit_sha,
                error_kind = excluded.error_kind,
                error_message = excluded.error_message,
                completed_at = excluded.completed_at
            "#,
            exec.id.0.to_string(),
            exec.task_id.0.to_string(),
            exec.agent_id.0,
            exec.status.as_str(),
            exec.context_hash,
            exec.tokens_input.map(|t| t as i64),
            exec.tokens_output.map(|t| t as i64),
            exec.cost_usd,
            exec.output.as_ref().map(|o| &o.stdout),
            exec.output.as_ref().map(|o| &o.stderr),
            exec.output.as_ref().map(|o| o.exit_code),
            files_modified,
            exec.commit_sha,
            exec.error.as_ref().map(|e| e.kind.as_str()),
            exec.error.as_ref().map(|e| &e.message),
            exec.started_at,
            exec.completed_at,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // ─────────────────────────────────────────────────────────────────────
    // Token Usage
    // ─────────────────────────────────────────────────────────────────────

    pub async fn record_token_usage(&self, usage: &TokenUsageRecord) -> Result<(), DbError> {
        sqlx::query!(
            r#"
            INSERT INTO token_usage (provider, agent_id, task_id, tokens_input, tokens_output, cost_usd)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
            usage.provider,
            usage.agent_id,
            usage.task_id.map(|t| t.0.to_string()),
            usage.tokens_input as i64,
            usage.tokens_output as i64,
            usage.cost_usd,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_daily_usage(&self, date: NaiveDate) -> Result<DailyUsage, DbError> {
        let row = sqlx::query!(
            r#"
            SELECT
                COALESCE(SUM(tokens_input), 0) as total_input,
                COALESCE(SUM(tokens_output), 0) as total_output,
                COALESCE(SUM(cost_usd), 0.0) as total_cost
            FROM token_usage
            WHERE DATE(created_at) = ?
            "#,
            date.to_string()
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(DailyUsage {
            date,
            tokens_input: row.total_input.unwrap_or(0) as u64,
            tokens_output: row.total_output.unwrap_or(0) as u64,
            cost_usd: row.total_cost.unwrap_or(0.0),
        })
    }

    pub async fn get_monthly_usage(&self, year: i32, month: u32) -> Result<f64, DbError> {
        let start = format!("{:04}-{:02}-01", year, month);
        let end = format!("{:04}-{:02}-01", if month == 12 { year + 1 } else { year }, if month == 12 { 1 } else { month + 1 });

        let row = sqlx::query!(
            r#"
            SELECT COALESCE(SUM(cost_usd), 0.0) as total_cost
            FROM token_usage
            WHERE created_at >= ? AND created_at < ?
            "#,
            start,
            end
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(row.total_cost.unwrap_or(0.0))
    }

    // ─────────────────────────────────────────────────────────────────────
    // Pattern Detection
    // ─────────────────────────────────────────────────────────────────────

    pub async fn record_pr_event(&self, event: &PrEvent) -> Result<(), DbError> {
        let payload = serde_json::to_string(&event.payload)?;

        sqlx::query!(
            r#"
            INSERT INTO pr_events (repo, pr_number, event_type, actor, payload, github_event_id)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
            event.repo,
            event.pr_number as i64,
            event.event_type,
            event.actor,
            payload,
            event.github_event_id,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_co_change(&self, repo: &str, file_a: &str, file_b: &str) -> Result<(), DbError> {
        // Ensure consistent ordering
        let (a, b) = if file_a < file_b { (file_a, file_b) } else { (file_b, file_a) };

        sqlx::query!(
            r#"
            INSERT INTO co_changes (repo, file_a, file_b, co_occurrence_count, last_seen)
            VALUES (?, ?, ?, 1, CURRENT_TIMESTAMP)
            ON CONFLICT(repo, file_a, file_b) DO UPDATE SET
                co_occurrence_count = co_occurrence_count + 1,
                last_seen = CURRENT_TIMESTAMP
            "#,
            repo,
            a,
            b,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_co_changed_files(&self, repo: &str, file: &str, min_count: i32) -> Result<Vec<(String, i32)>, DbError> {
        let rows = sqlx::query!(
            r#"
            SELECT
                CASE WHEN file_a = ? THEN file_b ELSE file_a END as related_file,
                co_occurrence_count
            FROM co_changes
            WHERE repo = ? AND (file_a = ? OR file_b = ?) AND co_occurrence_count >= ?
            ORDER BY co_occurrence_count DESC
            LIMIT 20
            "#,
            file,
            repo,
            file,
            file,
            min_count,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter()
            .filter_map(|r| r.related_file.map(|f| (f, r.co_occurrence_count)))
            .collect())
    }

    pub async fn update_hotspot(&self, repo: &str, path: &str, updates: HotspotUpdate) -> Result<(), DbError> {
        sqlx::query!(
            r#"
            INSERT INTO hotspots (repo, path, pr_count_30d, review_thread_count, ci_failure_count)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(repo, path) DO UPDATE SET
                pr_count_30d = hotspots.pr_count_30d + excluded.pr_count_30d,
                review_thread_count = hotspots.review_thread_count + excluded.review_thread_count,
                ci_failure_count = hotspots.ci_failure_count + excluded.ci_failure_count,
                last_updated = CURRENT_TIMESTAMP
            "#,
            repo,
            path,
            updates.pr_count_delta,
            updates.review_thread_delta,
            updates.ci_failure_delta,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_hotspots(&self, repo: &str, limit: i32) -> Result<Vec<Hotspot>, DbError> {
        sqlx::query_as!(
            Hotspot,
            r#"
            SELECT path, pr_count_30d, review_thread_count, ci_failure_count, last_updated
            FROM hotspots
            WHERE repo = ?
            ORDER BY (pr_count_30d * 2 + review_thread_count + ci_failure_count) DESC
            LIMIT ?
            "#,
            repo,
            limit,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(DbError::from)
    }
}

#[derive(Debug)]
pub struct TokenUsageRecord {
    pub provider: String,
    pub agent_id: String,
    pub task_id: Option<TaskId>,
    pub tokens_input: u64,
    pub tokens_output: u64,
    pub cost_usd: f64,
}

#[derive(Debug)]
pub struct DailyUsage {
    pub date: NaiveDate,
    pub tokens_input: u64,
    pub tokens_output: u64,
    pub cost_usd: f64,
}

#[derive(Debug)]
pub struct PrEvent {
    pub repo: String,
    pub pr_number: u64,
    pub event_type: String,
    pub actor: Option<String>,
    pub payload: serde_json::Value,
    pub github_event_id: Option<String>,
}

#[derive(Debug)]
pub struct HotspotUpdate {
    pub pr_count_delta: i32,
    pub review_thread_delta: i32,
    pub ci_failure_delta: i32,
}

#[derive(Debug)]
pub struct Hotspot {
    pub path: String,
    pub pr_count_30d: i32,
    pub review_thread_count: i32,
    pub ci_failure_count: i32,
    pub last_updated: DateTime<Utc>,
}
```

---

## Database Setup

```rust
// tit-core/src/cache/setup.rs

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::path::Path;

/// Set up the database with connection pool and migrations.
pub async fn setup_database(data_dir: &Path) -> Result<SqlitePool, DbError> {
    // Ensure directory exists
    tokio::fs::create_dir_all(data_dir).await?;

    let db_path = data_dir.join("tit.db");

    let options = SqliteConnectOptions::new()
        .filename(&db_path)
        .create_if_missing(true)
        // WAL mode for better concurrency
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        // Synchronous NORMAL for balance of safety and speed
        .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
        // Increase cache size (negative = KB)
        .pragma("cache_size", "-64000")  // 64MB cache
        // Foreign key enforcement
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    Ok(pool)
}

/// Cleanup old cache entries.
pub async fn cleanup_cache(pool: &SqlitePool, max_age_days: i32) -> Result<CleanupStats, DbError> {
    let cutoff = Utc::now() - chrono::Duration::days(max_age_days as i64);

    // Clean ETag cache
    let etag_deleted = sqlx::query!(
        "DELETE FROM etag_cache WHERE cached_at < ?",
        cutoff.to_rfc3339()
    )
    .execute(pool)
    .await?
    .rows_affected();

    // Clean context cache
    let context_deleted = sqlx::query!(
        "DELETE FROM context_cache WHERE created_at < ?",
        cutoff.to_rfc3339()
    )
    .execute(pool)
    .await?
    .rows_affected();

    // Clean old PR events (keep 90 days for pattern detection)
    let events_cutoff = Utc::now() - chrono::Duration::days(90);
    let events_deleted = sqlx::query!(
        "DELETE FROM pr_events WHERE created_at < ?",
        events_cutoff.to_rfc3339()
    )
    .execute(pool)
    .await?
    .rows_affected();

    // Vacuum to reclaim space
    sqlx::query("VACUUM")
        .execute(pool)
        .await?;

    Ok(CleanupStats {
        etag_entries_deleted: etag_deleted as usize,
        context_entries_deleted: context_deleted as usize,
        events_deleted: events_deleted as usize,
    })
}

#[derive(Debug)]
pub struct CleanupStats {
    pub etag_entries_deleted: usize,
    pub context_entries_deleted: usize,
    pub events_deleted: usize,
}
```

---

## Configuration

```toml
# ~/.tit/config.toml

[cache]
# Database location
data_dir = "~/.tit/cache"

# Maximum cache age in days
max_age_days = 30

# ETag cache max entries
max_etag_entries = 10000

# Context cache TTL in seconds
context_cache_ttl = 86400  # 24 hours

# Cleanup interval (run on startup if last cleanup > this)
cleanup_interval_hours = 24

# Event lake retention in days
event_retention_days = 90
```
