# Testing Strategy

## Overview

TIT employs a comprehensive testing strategy with multiple layers to ensure reliability, correctness, and maintainability. The strategy emphasizes:

- Fast feedback loops with unit tests
- Realistic integration testing with mocks
- End-to-end testing with recorded fixtures
- Property-based testing for edge cases
- Performance benchmarks for critical paths

## Testing Pyramid

```
                    ┌─────────┐
                    │   E2E   │  ~10 tests
                    │  Tests  │  (minutes)
                    └────┬────┘
                   ┌─────┴─────┐
                   │Integration│  ~100 tests
                   │   Tests   │  (seconds)
                   └─────┬─────┘
              ┌──────────┴──────────┐
              │     Unit Tests      │  ~500 tests
              │   (milliseconds)    │  (< 1 second)
              └─────────────────────┘
```

## Test Categories

### 1. Unit Tests

Fast, isolated tests for individual functions and types.

**Scope:**
- Pure functions
- Data transformations
- State machine transitions
- Parsing logic
- Token estimation
- Configuration validation

**Tools:**
- `#[test]` attribute
- `assert_eq!`, `assert!`
- `proptest` for property-based testing

**Example:**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_status_transitions_are_valid() {
        let task = Task::new("test task");
        assert_eq!(task.status, TaskStatus::Pending);

        // Valid transitions
        assert!(task.can_transition_to(TaskStatus::Ready));
        assert!(task.can_transition_to(TaskStatus::Blocked));

        // Invalid transitions
        assert!(!task.can_transition_to(TaskStatus::Completed));
        assert!(!task.can_transition_to(TaskStatus::InProgress));
    }

    #[test]
    fn token_estimation_accuracy() {
        let estimator = TokenEstimator::new();

        // Known reference strings
        assert_eq!(estimator.estimate("hello"), 1);
        assert_eq!(estimator.estimate("hello world"), 2);

        // Code snippets
        let code = "fn main() { println!(\"Hello\"); }";
        let estimate = estimator.estimate(code);
        assert!(estimate >= 8 && estimate <= 12);
    }

    #[test]
    fn toon_encoding_roundtrip() {
        let feature = Feature {
            id: FeatureId::new(),
            title: "Test Feature".to_string(),
            status: FeatureStatus::Open,
            ..Default::default()
        };

        let encoded = toon::encode(&feature).unwrap();
        let decoded: Feature = toon::decode(&encoded).unwrap();

        assert_eq!(feature.id, decoded.id);
        assert_eq!(feature.title, decoded.title);
        assert_eq!(feature.status, decoded.status);
    }

    #[test]
    fn secret_pattern_detection() {
        let scanner = SecretScanner::default();

        // Should detect
        assert!(scanner.contains_secret("api_key=sk_live_abc123xyz"));
        assert!(scanner.contains_secret("password: secret123"));
        assert!(scanner.contains_secret("ghp_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"));

        // Should not detect
        assert!(!scanner.contains_secret("let api_key = get_from_env()"));
        assert!(!scanner.contains_secret("password field is required"));
    }
}
```

### 2. Integration Tests

Tests that verify module interactions with controlled dependencies.

**Scope:**
- Database operations with SQLite
- Event bus message flow
- Scheduler and task graph
- Context assembly pipeline
- Conflict detection

**Tools:**
- `tempfile` for temporary directories/databases
- `tokio::test` for async tests
- Mock traits for external dependencies

**Example:**

```rust
// tests/integration/scheduler_test.rs

use tempfile::TempDir;
use tit_core::{Scheduler, Task, TaskStatus};

#[tokio::test]
async fn scheduler_respects_dependencies() {
    let temp = TempDir::new().unwrap();
    let db = setup_test_db(temp.path()).await;
    let scheduler = Scheduler::new(db);

    // Create tasks with dependencies
    let task_a = Task::new("Task A");
    let task_b = Task::new("Task B").depends_on(&task_a.id);
    let task_c = Task::new("Task C").depends_on(&task_b.id);

    scheduler.enqueue(task_c.clone()).await.unwrap();
    scheduler.enqueue(task_a.clone()).await.unwrap();
    scheduler.enqueue(task_b.clone()).await.unwrap();

    // Should get task_a first (no dependencies)
    let next = scheduler.dequeue().await.unwrap().unwrap();
    assert_eq!(next.id, task_a.id);

    // Complete task_a
    scheduler.complete(&task_a.id, TaskResult::success()).await.unwrap();

    // Now task_b should be ready
    let next = scheduler.dequeue().await.unwrap().unwrap();
    assert_eq!(next.id, task_b.id);
}

#[tokio::test]
async fn cache_repository_crud_operations() {
    let temp = TempDir::new().unwrap();
    let repo = SqliteCache::new(temp.path().join("cache.db")).await.unwrap();

    // Create
    let feature = Feature::new("Test Feature");
    repo.save_feature(&feature).await.unwrap();

    // Read
    let loaded = repo.get_feature(&feature.id).await.unwrap();
    assert!(loaded.is_some());
    assert_eq!(loaded.unwrap().title, "Test Feature");

    // Update
    let mut updated = feature.clone();
    updated.status = FeatureStatus::InProgress;
    repo.save_feature(&updated).await.unwrap();

    let loaded = repo.get_feature(&feature.id).await.unwrap().unwrap();
    assert_eq!(loaded.status, FeatureStatus::InProgress);

    // Delete
    repo.delete_feature(&feature.id).await.unwrap();
    let loaded = repo.get_feature(&feature.id).await.unwrap();
    assert!(loaded.is_none());
}

#[tokio::test]
async fn event_bus_broadcasts_to_all_subscribers() {
    let bus = EventBus::new(100);

    let mut sub1 = bus.subscribe();
    let mut sub2 = bus.subscribe();

    bus.publish(Event::TaskCreated {
        task_id: TaskId::new(),
        issue_id: IssueId::new(),
    }).await.unwrap();

    // Both subscribers should receive the event
    let event1 = tokio::time::timeout(
        Duration::from_millis(100),
        sub1.recv()
    ).await.unwrap().unwrap();

    let event2 = tokio::time::timeout(
        Duration::from_millis(100),
        sub2.recv()
    ).await.unwrap().unwrap();

    assert!(matches!(event1.event, Event::TaskCreated { .. }));
    assert!(matches!(event2.event, Event::TaskCreated { .. }));
}
```

### 3. Mock-Based Tests

Tests using mock implementations for external services.

**Scope:**
- GitHub API interactions
- AI agent execution
- Git operations

**Tools:**
- `mockall` crate for trait mocking
- `wiremock` for HTTP mocking
- Custom mock implementations

**Example:**

```rust
// Mock GitHub client
use mockall::mock;

mock! {
    pub GitHubClient {}

    #[async_trait]
    impl GitHubClient for GitHubClient {
        async fn list_issues(&self, filter: IssueFilter) -> Result<Vec<GitHubIssue>>;
        async fn get_issue(&self, number: u64) -> Result<GitHubIssue>;
        async fn create_issue(&self, request: CreateIssueRequest) -> Result<GitHubIssue>;
        async fn rate_limit(&self) -> Result<GitHubRateLimit>;
    }
}

#[tokio::test]
async fn sync_fetches_issues_respecting_rate_limits() {
    let mut mock_client = MockGitHubClient::new();

    // Set up expectations
    mock_client
        .expect_rate_limit()
        .returning(|| Ok(GitHubRateLimit {
            core: RateLimitResource { remaining: 100, limit: 5000, reset: Utc::now() + Duration::hours(1) },
            ..Default::default()
        }));

    mock_client
        .expect_list_issues()
        .with(predicate::always())
        .times(1)
        .returning(|_| Ok(vec![
            GitHubIssue { number: 1, title: "Issue 1".into(), ..Default::default() },
            GitHubIssue { number: 2, title: "Issue 2".into(), ..Default::default() },
        ]));

    let syncer = GitHubSync::new(Arc::new(mock_client));
    let result = syncer.sync_issues().await.unwrap();

    assert_eq!(result.imported, 2);
}

// Mock AI agent
mock! {
    pub ClaudeAgent {}

    #[async_trait]
    impl Agent for ClaudeAgent {
        fn agent_type(&self) -> AgentType;
        fn capabilities(&self) -> AgentCapabilities;
        async fn execute(&self, request: AgentRequest) -> Result<AgentResponse>;
        async fn health_check(&self) -> Result<HealthStatus>;
        async fn cancel(&self, execution_id: &ExecutionId) -> Result<()>;
    }
}

#[tokio::test]
async fn ai_router_falls_back_on_failure() {
    let mut primary = MockClaudeAgent::new();
    let mut fallback = MockClaudeAgent::new();

    primary
        .expect_agent_type()
        .returning(|| AgentType::ClaudeCode);

    primary
        .expect_execute()
        .returning(|_| Err(TitError::AgentExecutionFailed("timeout".into())));

    fallback
        .expect_agent_type()
        .returning(|| AgentType::GeminiCli);

    fallback
        .expect_execute()
        .returning(|req| Ok(AgentResponse {
            execution_id: req.execution_id,
            agent: AgentType::GeminiCli,
            status: ExecutionStatus::Success,
            output: "Done".into(),
            ..Default::default()
        }));

    let router = AiRouter::new(vec![
        Arc::new(primary) as Arc<dyn Agent>,
        Arc::new(fallback) as Arc<dyn Agent>,
    ]);

    let result = router.execute_with_fallback("test prompt", ExecuteOptions::default()).await.unwrap();

    assert_eq!(result.agent, AgentType::GeminiCli);
    assert_eq!(result.status, ExecutionStatus::Success);
}
```

### 4. Fixture-Based Tests

Tests using recorded responses for reproducibility.

**Scope:**
- GitHub API response parsing
- AI agent output parsing
- Complex workflow scenarios

**Tools:**
- JSON fixtures in `tests/fixtures/`
- Snapshot testing with `insta`

**Example:**

```rust
// tests/fixtures_test.rs

use insta::assert_json_snapshot;

#[test]
fn parse_github_issue_response() {
    let fixture = include_str!("fixtures/github/issue_response.json");
    let issue: GitHubIssue = serde_json::from_str(fixture).unwrap();

    assert_eq!(issue.number, 42);
    assert_eq!(issue.title, "Fix authentication bug");
    assert_eq!(issue.state, IssueState::Open);
    assert_eq!(issue.labels.len(), 2);
}

#[test]
fn parse_claude_code_output() {
    let fixture = include_str!("fixtures/agents/claude_code_output.txt");
    let parsed = ClaudeOutputParser::parse(fixture).unwrap();

    assert!(parsed.files_modified.contains(&PathBuf::from("src/auth.rs")));
    assert!(parsed.summary.contains("authentication"));
}

#[test]
fn plan_generation_snapshot() {
    let issue = Issue {
        id: IssueId::from("test"),
        title: "Add user login".into(),
        body: Some("Implement OAuth login flow".into()),
        ..Default::default()
    };

    let plan = PlanGenerator::generate(&issue);

    assert_json_snapshot!(plan);
}
```

**Fixture Directory Structure:**

```
tests/
├── fixtures/
│   ├── github/
│   │   ├── issue_response.json
│   │   ├── pr_response.json
│   │   ├── rate_limit_response.json
│   │   └── graphql_response.json
│   ├── agents/
│   │   ├── claude_code_output.txt
│   │   ├── gemini_output.txt
│   │   └── aider_output.txt
│   ├── conflicts/
│   │   ├── simple_merge.diff
│   │   ├── complex_merge.diff
│   │   └── semantic_conflict.json
│   └── contexts/
│       ├── small_context.toon
│       └── large_context.toon
├── integration/
├── e2e/
└── snapshots/
```

### 5. End-to-End Tests

Full workflow tests with real (sandboxed) components.

**Scope:**
- Complete issue-to-resolution workflow
- CLI command execution
- TUI interaction flows

**Tools:**
- Docker for isolated environments
- Git test repositories
- Process spawning for CLI tests

**Example:**

```rust
// tests/e2e/workflow_test.rs

use std::process::Command;
use tempfile::TempDir;

#[test]
#[ignore] // Run with --ignored flag
fn full_workflow_issue_to_resolution() {
    let temp = TempDir::new().unwrap();
    let work_dir = temp.path();

    // Initialize git repo
    Command::new("git")
        .args(["init"])
        .current_dir(work_dir)
        .output()
        .unwrap();

    // Create initial file
    std::fs::write(work_dir.join("main.rs"), "fn main() {}\n").unwrap();
    git_commit(work_dir, "Initial commit");

    // Initialize TIT
    let output = Command::new(tit_binary())
        .args(["init", "--local-only"])
        .current_dir(work_dir)
        .output()
        .unwrap();
    assert!(output.status.success());

    // Create a feature
    let output = Command::new(tit_binary())
        .args(["feature", "create", "Add logging"])
        .current_dir(work_dir)
        .output()
        .unwrap();
    assert!(output.status.success());

    // Check status
    let output = Command::new(tit_binary())
        .args(["status", "--format", "json"])
        .current_dir(work_dir)
        .output()
        .unwrap();

    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["features"]["total"], 1);
}

fn tit_binary() -> PathBuf {
    // Find the compiled binary
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("target/debug/tit");
    path
}

fn git_commit(dir: &Path, message: &str) {
    Command::new("git")
        .args(["add", "."])
        .current_dir(dir)
        .output()
        .unwrap();
    Command::new("git")
        .args(["commit", "-m", message])
        .current_dir(dir)
        .output()
        .unwrap();
}
```

### 6. Property-Based Tests

Tests that verify properties hold for arbitrary inputs.

**Scope:**
- Serialization roundtrips
- State machine invariants
- Token budget constraints
- Dependency graph properties

**Tools:**
- `proptest` crate
- Custom strategies

**Example:**

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn toon_roundtrip_preserves_data(
        title in "[a-zA-Z0-9 ]{1,100}",
        priority in 0u8..4,
    ) {
        let feature = Feature {
            id: FeatureId::new(),
            title,
            priority: Priority::from(priority),
            ..Default::default()
        };

        let encoded = toon::encode(&feature).unwrap();
        let decoded: Feature = toon::decode(&encoded).unwrap();

        prop_assert_eq!(feature.title, decoded.title);
        prop_assert_eq!(feature.priority, decoded.priority);
    }

    #[test]
    fn token_budget_never_exceeded(
        budget in 1000usize..200000,
        section_counts in prop::collection::vec(100usize..10000, 1..20),
    ) {
        let mut context = ContextBuilder::new(budget);

        for size in section_counts {
            let content = "x".repeat(size);
            let _ = context.add_section(&content, ContextPriority::Medium);
        }

        let built = context.build();
        prop_assert!(built.total_tokens <= budget);
    }

    #[test]
    fn task_graph_is_acyclic(
        task_count in 2usize..20,
        edge_count in 0usize..30,
    ) {
        let mut graph = TaskGraph::new();

        // Add tasks
        let task_ids: Vec<_> = (0..task_count)
            .map(|_| TaskId::new())
            .collect();

        for id in &task_ids {
            graph.add_task(id.clone());
        }

        // Add random edges (dependencies)
        let mut rng = rand::thread_rng();
        for _ in 0..edge_count {
            let from = &task_ids[rng.gen_range(0..task_count)];
            let to = &task_ids[rng.gen_range(0..task_count)];

            // Only add if it wouldn't create a cycle
            if !graph.would_create_cycle(from, to) {
                graph.add_dependency(from.clone(), to.clone());
            }
        }

        // Verify no cycles
        prop_assert!(!graph.has_cycle());
    }
}
```

### 7. Performance Tests

Benchmarks for performance-critical code paths.

**Scope:**
- Token estimation speed
- TOON encoding/decoding
- Database queries
- File scanning
- Context assembly

**Tools:**
- `criterion` crate
- Custom timing utilities

**Example:**

```rust
// benches/token_estimation.rs

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

fn benchmark_token_estimation(c: &mut Criterion) {
    let estimator = TokenEstimator::new();

    let mut group = c.benchmark_group("token_estimation");

    for size in [100, 1000, 10000, 100000] {
        let content = "fn example() { let x = 42; } ".repeat(size / 30);

        group.bench_with_input(
            BenchmarkId::from_parameter(size),
            &content,
            |b, content| {
                b.iter(|| estimator.estimate(black_box(content)));
            },
        );
    }

    group.finish();
}

fn benchmark_toon_encoding(c: &mut Criterion) {
    let feature = Feature {
        id: FeatureId::new(),
        title: "Test Feature".to_string(),
        description: Some("A".repeat(10000)),
        labels: vec!["label1".into(), "label2".into()],
        ..Default::default()
    };

    c.bench_function("toon_encode_feature", |b| {
        b.iter(|| toon::encode(black_box(&feature)));
    });

    let encoded = toon::encode(&feature).unwrap();

    c.bench_function("toon_decode_feature", |b| {
        b.iter(|| toon::decode::<Feature>(black_box(&encoded)));
    });
}

fn benchmark_context_assembly(c: &mut Criterion) {
    let temp = TempDir::new().unwrap();
    let repo_path = temp.path();

    // Create test files
    for i in 0..100 {
        let content = format!("// File {}\n{}", i, "fn foo() {}\n".repeat(100));
        std::fs::write(repo_path.join(format!("file_{}.rs", i)), content).unwrap();
    }

    let manager = ContextManager::new(repo_path);

    c.bench_function("context_assembly_100_files", |b| {
        b.iter(|| {
            let request = ContextRequest {
                budget: TokenBudget::default(),
                include_files: (0..100)
                    .map(|i| repo_path.join(format!("file_{}.rs", i)))
                    .collect(),
                ..Default::default()
            };
            manager.build_context(black_box(request))
        });
    });
}

criterion_group!(
    benches,
    benchmark_token_estimation,
    benchmark_toon_encoding,
    benchmark_context_assembly,
);
criterion_main!(benches);
```

## Test Configuration

### Cargo.toml Test Dependencies

```toml
[dev-dependencies]
# Testing frameworks
tokio-test = "0.4"
proptest = "1.5"
criterion = { version = "0.5", features = ["html_reports"] }
insta = { version = "1.41", features = ["json", "yaml"] }

# Mocking
mockall = "0.13"
wiremock = "0.6"

# Utilities
tempfile = "3.14"
fake = { version = "3.0", features = ["derive"] }
rand = "0.8"

# Assertion helpers
assert_matches = "1.5"
pretty_assertions = "1.4"

[[bench]]
name = "token_estimation"
harness = false

[[bench]]
name = "toon_encoding"
harness = false

[[bench]]
name = "context_assembly"
harness = false
```

### CI Test Matrix

```yaml
# .github/workflows/test.yml
name: Tests

on: [push, pull_request]

jobs:
  unit-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Run unit tests
        run: cargo test --lib --all-features

  integration-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Run integration tests
        run: cargo test --test '*' --all-features

  e2e-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Build release binary
        run: cargo build --release

      - name: Run E2E tests
        run: cargo test --test e2e -- --ignored

  property-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Run property tests
        run: cargo test proptest --all-features
        env:
          PROPTEST_CASES: 1000

  benchmarks:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Run benchmarks
        run: cargo bench --no-run

  coverage:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview
      - uses: Swatinem/rust-cache@v2

      - name: Install cargo-llvm-cov
        uses: taiki-e/install-action@cargo-llvm-cov

      - name: Generate coverage
        run: cargo llvm-cov --all-features --lcov --output-path lcov.info

      - name: Upload coverage
        uses: codecov/codecov-action@v4
        with:
          files: lcov.info
```

## Coverage Targets

| Module | Target Coverage | Priority |
|--------|-----------------|----------|
| `tit-core` (orchestrator) | 90% | Critical |
| `tit-scheduler` | 85% | High |
| `tit-ai` (router) | 80% | High |
| `tit-context` | 85% | High |
| `tit-github` | 75% | Medium |
| `tit-cache` | 80% | Medium |
| `tit-conflict` | 85% | High |
| `tit-tui` | 60% | Low |
| `tit-cli` | 70% | Medium |

## Test Naming Conventions

```rust
// Unit tests: test_<function>_<scenario>_<expected>
#[test]
fn test_parse_issue_with_labels_returns_correct_count() {}

#[test]
fn test_estimate_tokens_empty_string_returns_zero() {}

// Integration tests: <module>_<operation>_<scenario>
#[tokio::test]
async fn scheduler_enqueue_with_dependencies_blocks_dependents() {}

#[tokio::test]
async fn cache_save_feature_duplicate_id_updates_existing() {}

// Property tests: prop_<property_name>
proptest! {
    fn prop_toon_encoding_is_reversible(input: String) {}
    fn prop_token_count_is_monotonic(content: String) {}
}

// Benchmarks: bench_<operation>_<context>
fn bench_context_assembly_large_codebase(c: &mut Criterion) {}
```

## Mocking Guidelines

1. **Prefer trait-based mocking** over concrete type mocking
2. **Mock at boundaries** - external services, I/O, time
3. **Use real implementations** for core logic where possible
4. **Record fixtures** for complex external responses
5. **Avoid over-mocking** - if everything is mocked, what are you testing?

## Test Data Management

```rust
// tests/support/factories.rs

pub mod factory {
    use fake::{Fake, Faker};

    pub fn feature() -> Feature {
        Feature {
            id: FeatureId::new(),
            title: Faker.fake(),
            status: FeatureStatus::Open,
            ..Default::default()
        }
    }

    pub fn issue(feature_id: &FeatureId) -> Issue {
        Issue {
            id: IssueId::new(),
            feature_id: feature_id.clone(),
            title: Faker.fake(),
            ..Default::default()
        }
    }

    pub fn task(issue_id: &IssueId) -> Task {
        Task {
            id: TaskId::new(),
            issue_id: issue_id.clone(),
            title: Faker.fake(),
            task_type: TaskType::Implement,
            ..Default::default()
        }
    }

    pub fn execution(task_id: &TaskId) -> Execution {
        Execution {
            id: ExecutionId::new(),
            task_id: task_id.clone(),
            agent: AgentType::ClaudeCode,
            ..Default::default()
        }
    }
}

// Usage:
#[test]
fn test_with_factory_data() {
    let feature = factory::feature();
    let issue = factory::issue(&feature.id);
    let task = factory::task(&issue.id);
    // ...
}
```

## Running Tests

```bash
# All tests
cargo test

# Unit tests only
cargo test --lib

# Integration tests only
cargo test --test '*'

# Specific test file
cargo test --test scheduler_test

# With output
cargo test -- --nocapture

# Property tests with more cases
PROPTEST_CASES=10000 cargo test proptest

# E2E tests (ignored by default)
cargo test -- --ignored

# With coverage
cargo llvm-cov --html

# Benchmarks
cargo bench

# Specific benchmark
cargo bench token_estimation
```
