# Module: Conflict Resolver

## Overview

The Conflict Resolver module handles merge conflicts, semantic conflicts, and coordination failures that arise when multiple AI agents work on related code. It provides detection, resolution strategies, rollback mechanisms, and max-turns protection to prevent infinite loops.

## Responsibilities

1. **Conflict Detection**: Identify git merge conflicts and semantic conflicts
2. **Resolution Strategy Selection**: Choose appropriate resolution approach
3. **AI-Assisted Resolution**: Coordinate agents to resolve conflicts
4. **Rollback Management**: Restore previous state when resolution fails
5. **Max-Turns Protection**: Prevent infinite resolution loops
6. **Learning from Patterns**: Track resolution patterns for improvement

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    Conflict Resolver Module                      │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │   Detector   │  │  Classifier  │  │  Resolution Engine   │  │
│  │              │  │              │  │                      │  │
│  │ - Git merge  │  │ - Textual    │  │ - Auto-merge         │  │
│  │ - Semantic   │  │ - Semantic   │  │ - AI-assisted        │  │
│  │ - API breaks │  │ - Breaking   │  │ - Manual escalation  │  │
│  │ - Test fails │  │ - Recoverable│  │ - Rollback           │  │
│  └──────┬───────┘  └──────┬───────┘  └──────────┬───────────┘  │
│         │                 │                      │              │
│         └─────────────────┼──────────────────────┘              │
│                           │                                      │
│  ┌────────────────────────▼─────────────────────────────────┐   │
│  │                   Strategy Selector                       │   │
│  │                                                           │   │
│  │  Conflict Type → Resolution Strategy → Max Turns Config   │   │
│  └───────────────────────────┬───────────────────────────────┘   │
│                              │                                   │
│  ┌───────────────────────────▼───────────────────────────────┐  │
│  │                   Rollback Manager                         │  │
│  │                                                            │  │
│  │  Checkpoints ← Git Refs ← Execution States ← File Backups │  │
│  └────────────────────────────────────────────────────────────┘  │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

## Conflict Types

### Git Merge Conflicts

Standard textual conflicts detected by git:

```rust
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct GitMergeConflict {
    pub file_path: PathBuf,
    pub ours_ref: String,
    pub theirs_ref: String,
    pub base_ref: Option<String>,
    pub conflict_markers: Vec<ConflictMarker>,
    pub complexity: ConflictComplexity,
}

#[derive(Debug, Clone)]
pub struct ConflictMarker {
    pub start_line: usize,
    pub end_line: usize,
    pub ours_content: String,
    pub theirs_content: String,
    pub base_content: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictComplexity {
    /// Single hunk, non-overlapping changes
    Simple,
    /// Multiple hunks or overlapping in same function
    Moderate,
    /// Structural changes, refactoring conflicts
    Complex,
    /// Conflicting architectural decisions
    Severe,
}
```

### Semantic Conflicts

Conflicts that don't manifest as git merge conflicts but break functionality:

```rust
#[derive(Debug, Clone)]
pub enum SemanticConflict {
    /// Function signature changed, callers not updated
    SignatureMismatch {
        function: String,
        file: PathBuf,
        expected_signature: String,
        actual_signature: String,
        affected_callers: Vec<PathBuf>,
    },

    /// Type definition changed, usages incompatible
    TypeIncompatibility {
        type_name: String,
        change_location: PathBuf,
        incompatible_usages: Vec<(PathBuf, String)>,
    },

    /// Import/dependency conflict
    DependencyConflict {
        module: String,
        conflicting_versions: Vec<String>,
    },

    /// Test failures after merge
    TestRegression {
        failing_tests: Vec<String>,
        likely_cause: Option<String>,
    },

    /// API contract broken
    ApiBreakingChange {
        endpoint: String,
        breaking_changes: Vec<String>,
    },
}
```

## Conflict Detection

### Git Conflict Detector

```rust
use gix::Repository;
use std::process::Command;

pub struct GitConflictDetector {
    repo: Repository,
}

impl GitConflictDetector {
    pub fn new(repo_path: &Path) -> Result<Self> {
        let repo = gix::open(repo_path)?;
        Ok(Self { repo })
    }

    /// Check for conflicts before merge
    pub async fn preview_merge(
        &self,
        source: &str,
        target: &str,
    ) -> Result<MergePreview> {
        // Use git merge-tree for conflict preview without affecting worktree
        let output = Command::new("git")
            .args(["merge-tree", "--write-tree", target, source])
            .current_dir(self.repo.path())
            .output()
            .await?;

        if output.status.success() {
            Ok(MergePreview::Clean)
        } else {
            let conflicts = self.parse_merge_tree_output(&output.stdout)?;
            Ok(MergePreview::Conflicts(conflicts))
        }
    }

    /// Detect conflicts in current worktree
    pub async fn detect_current_conflicts(&self) -> Result<Vec<GitMergeConflict>> {
        let output = Command::new("git")
            .args(["diff", "--name-only", "--diff-filter=U"])
            .current_dir(self.repo.path())
            .output()
            .await?;

        let conflicted_files: Vec<PathBuf> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(PathBuf::from)
            .collect();

        let mut conflicts = Vec::new();
        for file in conflicted_files {
            let conflict = self.parse_conflict_file(&file).await?;
            conflicts.push(conflict);
        }

        Ok(conflicts)
    }

    fn parse_conflict_file(&self, path: &Path) -> Result<GitMergeConflict> {
        let content = std::fs::read_to_string(
            self.repo.path().join(path)
        )?;

        let markers = self.extract_conflict_markers(&content)?;
        let complexity = self.assess_complexity(&markers);

        Ok(GitMergeConflict {
            file_path: path.to_owned(),
            ours_ref: self.get_head_ref()?,
            theirs_ref: self.get_merge_head_ref()?,
            base_ref: self.get_merge_base()?,
            conflict_markers: markers,
            complexity,
        })
    }

    fn assess_complexity(&self, markers: &[ConflictMarker]) -> ConflictComplexity {
        let total_lines: usize = markers.iter()
            .map(|m| m.end_line - m.start_line)
            .sum();

        match (markers.len(), total_lines) {
            (1, lines) if lines < 10 => ConflictComplexity::Simple,
            (n, lines) if n <= 3 && lines < 50 => ConflictComplexity::Moderate,
            (n, lines) if n <= 5 && lines < 100 => ConflictComplexity::Complex,
            _ => ConflictComplexity::Severe,
        }
    }
}

#[derive(Debug)]
pub enum MergePreview {
    Clean,
    Conflicts(Vec<GitMergeConflict>),
}
```

### Semantic Conflict Detector

```rust
use tree_sitter::{Parser, Language};

pub struct SemanticConflictDetector {
    parser: Parser,
    language: Language,
}

impl SemanticConflictDetector {
    /// Detect signature mismatches after merge
    pub async fn detect_signature_mismatches(
        &self,
        changed_files: &[PathBuf],
    ) -> Result<Vec<SemanticConflict>> {
        let mut conflicts = Vec::new();

        for file in changed_files {
            let content = tokio::fs::read_to_string(file).await?;
            let tree = self.parser.parse(&content, None)?;

            // Extract function signatures
            let signatures = self.extract_signatures(&tree, &content)?;

            // Find callers and check compatibility
            for sig in signatures {
                let callers = self.find_callers(&sig.name).await?;
                for caller in callers {
                    if !self.is_call_compatible(&sig, &caller)? {
                        conflicts.push(SemanticConflict::SignatureMismatch {
                            function: sig.name.clone(),
                            file: file.clone(),
                            expected_signature: caller.expected_sig.clone(),
                            actual_signature: sig.full_signature.clone(),
                            affected_callers: vec![caller.file.clone()],
                        });
                    }
                }
            }
        }

        Ok(conflicts)
    }

    /// Run tests and detect regressions
    pub async fn detect_test_regressions(
        &self,
        test_command: &str,
    ) -> Result<Option<SemanticConflict>> {
        let output = Command::new("sh")
            .args(["-c", test_command])
            .output()
            .await?;

        if output.status.success() {
            return Ok(None);
        }

        let stderr = String::from_utf8_lossy(&output.stderr);
        let failing_tests = self.parse_test_failures(&stderr)?;
        let likely_cause = self.analyze_failure_cause(&failing_tests).await?;

        Ok(Some(SemanticConflict::TestRegression {
            failing_tests,
            likely_cause,
        }))
    }
}
```

## Resolution Strategies

### Strategy Selection

```rust
#[derive(Debug, Clone)]
pub enum ResolutionStrategy {
    /// Git's built-in merge strategies
    AutoMerge {
        strategy: GitMergeStrategy,
    },

    /// Let AI analyze and resolve
    AiAssisted {
        agent: AgentType,
        max_turns: u32,
        context_budget: usize,
    },

    /// Accept one side entirely
    TakeSide {
        side: ConflictSide,
    },

    /// Escalate to human
    ManualEscalation {
        reason: String,
        suggested_resolution: Option<String>,
    },

    /// Restore from checkpoint
    Rollback {
        checkpoint_id: CheckpointId,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum GitMergeStrategy {
    Recursive,
    Ours,
    Theirs,
    Patience,
    Histogram,
}

#[derive(Debug, Clone, Copy)]
pub enum ConflictSide {
    Ours,
    Theirs,
}

pub struct StrategySelector {
    config: ConflictConfig,
}

impl StrategySelector {
    pub fn select_strategy(
        &self,
        conflict: &Conflict,
        context: &ResolutionContext,
    ) -> ResolutionStrategy {
        match conflict {
            Conflict::GitMerge(git_conflict) => {
                self.select_for_git_conflict(git_conflict, context)
            }
            Conflict::Semantic(semantic_conflict) => {
                self.select_for_semantic_conflict(semantic_conflict, context)
            }
        }
    }

    fn select_for_git_conflict(
        &self,
        conflict: &GitMergeConflict,
        context: &ResolutionContext,
    ) -> ResolutionStrategy {
        match conflict.complexity {
            ConflictComplexity::Simple => {
                // Try auto-merge first for simple conflicts
                ResolutionStrategy::AutoMerge {
                    strategy: GitMergeStrategy::Patience,
                }
            }
            ConflictComplexity::Moderate => {
                // AI can handle moderate conflicts
                ResolutionStrategy::AiAssisted {
                    agent: AgentType::ClaudeCode,
                    max_turns: self.config.max_turns_moderate,
                    context_budget: 8_000,
                }
            }
            ConflictComplexity::Complex => {
                // Complex needs more context and turns
                ResolutionStrategy::AiAssisted {
                    agent: AgentType::ClaudeCode,
                    max_turns: self.config.max_turns_complex,
                    context_budget: 16_000,
                }
            }
            ConflictComplexity::Severe => {
                // Severe conflicts need human review
                if context.attempts >= self.config.max_auto_attempts {
                    ResolutionStrategy::ManualEscalation {
                        reason: "Severe conflict exceeds auto-resolution capability".into(),
                        suggested_resolution: self.generate_suggestion(conflict),
                    }
                } else {
                    ResolutionStrategy::AiAssisted {
                        agent: AgentType::ClaudeCode,
                        max_turns: self.config.max_turns_severe,
                        context_budget: 32_000,
                    }
                }
            }
        }
    }
}
```

### AI-Assisted Resolution

```rust
pub struct AiResolutionEngine {
    ai_router: Arc<AiRouter>,
    context_manager: Arc<ContextManager>,
}

impl AiResolutionEngine {
    pub async fn resolve_conflict(
        &self,
        conflict: &GitMergeConflict,
        strategy: &ResolutionStrategy,
    ) -> Result<ResolutionResult> {
        let ResolutionStrategy::AiAssisted {
            agent,
            max_turns,
            context_budget
        } = strategy else {
            return Err(Error::InvalidStrategy);
        };

        let mut turns = 0;
        let mut last_result = None;

        while turns < *max_turns {
            turns += 1;

            // Build conflict context
            let context = self.build_conflict_context(
                conflict,
                *context_budget,
                last_result.as_ref(),
            ).await?;

            // Generate resolution prompt
            let prompt = self.generate_resolution_prompt(conflict, &context, turns)?;

            // Execute AI resolution
            let response = self.ai_router
                .execute(*agent, &prompt)
                .await?;

            // Parse and validate resolution
            match self.parse_resolution(&response, conflict).await? {
                ParsedResolution::Valid(resolution) => {
                    // Apply resolution
                    let apply_result = self.apply_resolution(conflict, &resolution).await?;

                    if apply_result.is_clean() {
                        return Ok(ResolutionResult::Resolved {
                            turns_used: turns,
                            resolution,
                        });
                    } else {
                        last_result = Some(apply_result);
                    }
                }
                ParsedResolution::Invalid(reason) => {
                    last_result = Some(ApplyResult::ParseError(reason));
                }
                ParsedResolution::NeedsMoreContext => {
                    // AI needs more information
                    last_result = Some(ApplyResult::NeedsContext);
                }
            }
        }

        // Max turns exceeded
        Ok(ResolutionResult::MaxTurnsExceeded {
            turns_used: turns,
            last_result,
        })
    }

    fn generate_resolution_prompt(
        &self,
        conflict: &GitMergeConflict,
        context: &ConflictContext,
        turn: u32,
    ) -> Result<String> {
        let mut prompt = String::new();

        prompt.push_str(&format!(
            "# Merge Conflict Resolution (Turn {}/{})\n\n",
            turn, context.max_turns
        ));

        prompt.push_str("## Conflict Location\n");
        prompt.push_str(&format!("File: {}\n\n", conflict.file_path.display()));

        prompt.push_str("## Our Changes (HEAD)\n```\n");
        for marker in &conflict.conflict_markers {
            prompt.push_str(&marker.ours_content);
        }
        prompt.push_str("\n```\n\n");

        prompt.push_str("## Their Changes (incoming)\n```\n");
        for marker in &conflict.conflict_markers {
            prompt.push_str(&marker.theirs_content);
        }
        prompt.push_str("\n```\n\n");

        if let Some(base) = &conflict.base_ref {
            prompt.push_str("## Common Ancestor\n```\n");
            for marker in &conflict.conflict_markers {
                if let Some(base_content) = &marker.base_content {
                    prompt.push_str(base_content);
                }
            }
            prompt.push_str("\n```\n\n");
        }

        prompt.push_str("## Related Context\n");
        prompt.push_str(&context.related_code);
        prompt.push_str("\n\n");

        prompt.push_str("## Instructions\n");
        prompt.push_str("Analyze both changes and produce a merged version that:\n");
        prompt.push_str("1. Preserves the intent of both changes\n");
        prompt.push_str("2. Maintains code correctness and style\n");
        prompt.push_str("3. Resolves any semantic conflicts\n\n");
        prompt.push_str("Respond with the resolved code in a ```resolved block.\n");

        Ok(prompt)
    }

    async fn apply_resolution(
        &self,
        conflict: &GitMergeConflict,
        resolution: &Resolution,
    ) -> Result<ApplyResult> {
        // Read current file
        let file_path = &conflict.file_path;
        let content = tokio::fs::read_to_string(file_path).await?;

        // Replace conflict markers with resolution
        let resolved_content = self.replace_conflicts(&content, resolution)?;

        // Write resolved file
        tokio::fs::write(file_path, &resolved_content).await?;

        // Verify no conflict markers remain
        if resolved_content.contains("<<<<<<<") {
            return Ok(ApplyResult::PartialResolution);
        }

        // Run syntax check
        if !self.syntax_check(file_path).await? {
            return Ok(ApplyResult::SyntaxError);
        }

        // Stage the resolved file
        Command::new("git")
            .args(["add", &file_path.to_string_lossy()])
            .output()
            .await?;

        Ok(ApplyResult::Success)
    }
}

#[derive(Debug)]
pub enum ResolutionResult {
    Resolved {
        turns_used: u32,
        resolution: Resolution,
    },
    MaxTurnsExceeded {
        turns_used: u32,
        last_result: Option<ApplyResult>,
    },
    EscalatedToManual {
        reason: String,
    },
    RolledBack {
        checkpoint_id: CheckpointId,
    },
}

#[derive(Debug)]
pub enum ApplyResult {
    Success,
    PartialResolution,
    SyntaxError,
    ParseError(String),
    NeedsContext,
}
```

## Rollback Management

```rust
use chrono::{DateTime, Utc};
use std::collections::HashMap;

pub struct RollbackManager {
    repo_path: PathBuf,
    checkpoints: HashMap<CheckpointId, Checkpoint>,
}

#[derive(Debug, Clone)]
pub struct Checkpoint {
    pub id: CheckpointId,
    pub created_at: DateTime<Utc>,
    pub git_ref: String,
    pub stash_ref: Option<String>,
    pub execution_id: ExecutionId,
    pub description: String,
    pub file_states: Vec<FileState>,
}

#[derive(Debug, Clone)]
pub struct FileState {
    pub path: PathBuf,
    pub content_hash: String,
    pub permissions: u32,
}

impl RollbackManager {
    /// Create checkpoint before risky operation
    pub async fn create_checkpoint(
        &mut self,
        execution_id: ExecutionId,
        description: &str,
    ) -> Result<CheckpointId> {
        let id = CheckpointId::new();

        // Create git ref for current HEAD
        let git_ref = format!("refs/tit/checkpoints/{}", id);
        Command::new("git")
            .args(["update-ref", &git_ref, "HEAD"])
            .current_dir(&self.repo_path)
            .output()
            .await?;

        // Stash any uncommitted changes
        let stash_output = Command::new("git")
            .args(["stash", "push", "-m", &format!("tit-checkpoint-{}", id)])
            .current_dir(&self.repo_path)
            .output()
            .await?;

        let stash_ref = if !stash_output.stdout.is_empty() {
            Some(format!("stash@{{0}}"))
        } else {
            None
        };

        // Record file states
        let file_states = self.capture_file_states().await?;

        let checkpoint = Checkpoint {
            id: id.clone(),
            created_at: Utc::now(),
            git_ref,
            stash_ref,
            execution_id,
            description: description.to_string(),
            file_states,
        };

        self.checkpoints.insert(id.clone(), checkpoint);

        Ok(id)
    }

    /// Rollback to checkpoint
    pub async fn rollback(&self, checkpoint_id: &CheckpointId) -> Result<RollbackResult> {
        let checkpoint = self.checkpoints.get(checkpoint_id)
            .ok_or(Error::CheckpointNotFound)?;

        // Abort any in-progress merge
        let _ = Command::new("git")
            .args(["merge", "--abort"])
            .current_dir(&self.repo_path)
            .output()
            .await;

        // Reset to checkpoint ref
        Command::new("git")
            .args(["reset", "--hard", &checkpoint.git_ref])
            .current_dir(&self.repo_path)
            .output()
            .await?;

        // Restore stashed changes if any
        if let Some(stash_ref) = &checkpoint.stash_ref {
            let _ = Command::new("git")
                .args(["stash", "pop", stash_ref])
                .current_dir(&self.repo_path)
                .output()
                .await;
        }

        // Verify file states match
        let current_states = self.capture_file_states().await?;
        let mismatches = self.compare_states(&checkpoint.file_states, &current_states);

        if mismatches.is_empty() {
            Ok(RollbackResult::Success)
        } else {
            Ok(RollbackResult::PartialSuccess { mismatches })
        }
    }

    /// Clean old checkpoints
    pub async fn cleanup_old_checkpoints(&mut self, max_age_hours: u64) -> Result<u32> {
        let cutoff = Utc::now() - chrono::Duration::hours(max_age_hours as i64);
        let mut cleaned = 0;

        let old_ids: Vec<_> = self.checkpoints
            .iter()
            .filter(|(_, cp)| cp.created_at < cutoff)
            .map(|(id, _)| id.clone())
            .collect();

        for id in old_ids {
            if let Some(checkpoint) = self.checkpoints.remove(&id) {
                // Delete git ref
                let _ = Command::new("git")
                    .args(["update-ref", "-d", &checkpoint.git_ref])
                    .current_dir(&self.repo_path)
                    .output()
                    .await;

                cleaned += 1;
            }
        }

        Ok(cleaned)
    }
}

#[derive(Debug)]
pub enum RollbackResult {
    Success,
    PartialSuccess { mismatches: Vec<PathBuf> },
    Failed { reason: String },
}
```

## Max-Turns Protection

```rust
pub struct TurnTracker {
    config: TurnConfig,
    execution_turns: HashMap<ExecutionId, TurnState>,
}

#[derive(Debug, Clone)]
pub struct TurnConfig {
    /// Maximum turns for simple conflicts
    pub max_turns_simple: u32,
    /// Maximum turns for moderate conflicts
    pub max_turns_moderate: u32,
    /// Maximum turns for complex conflicts
    pub max_turns_complex: u32,
    /// Maximum turns for severe conflicts
    pub max_turns_severe: u32,
    /// Global maximum across all conflicts in one execution
    pub global_max_turns: u32,
    /// Cooldown between resolution attempts (seconds)
    pub attempt_cooldown_secs: u64,
}

impl Default for TurnConfig {
    fn default() -> Self {
        Self {
            max_turns_simple: 2,
            max_turns_moderate: 3,
            max_turns_complex: 5,
            max_turns_severe: 7,
            global_max_turns: 15,
            attempt_cooldown_secs: 5,
        }
    }
}

#[derive(Debug)]
pub struct TurnState {
    pub total_turns: u32,
    pub per_conflict_turns: HashMap<ConflictId, u32>,
    pub last_attempt: DateTime<Utc>,
    pub escalated: bool,
}

impl TurnTracker {
    pub fn can_attempt(
        &self,
        execution_id: &ExecutionId,
        conflict_id: &ConflictId,
        max_for_conflict: u32,
    ) -> TurnDecision {
        let Some(state) = self.execution_turns.get(execution_id) else {
            return TurnDecision::Allowed;
        };

        // Check global limit
        if state.total_turns >= self.config.global_max_turns {
            return TurnDecision::GlobalLimitReached {
                total: state.total_turns,
                limit: self.config.global_max_turns,
            };
        }

        // Check per-conflict limit
        let conflict_turns = state.per_conflict_turns
            .get(conflict_id)
            .copied()
            .unwrap_or(0);

        if conflict_turns >= max_for_conflict {
            return TurnDecision::ConflictLimitReached {
                turns: conflict_turns,
                limit: max_for_conflict,
            };
        }

        // Check cooldown
        let elapsed = Utc::now()
            .signed_duration_since(state.last_attempt)
            .num_seconds() as u64;

        if elapsed < self.config.attempt_cooldown_secs {
            return TurnDecision::CooldownActive {
                remaining_secs: self.config.attempt_cooldown_secs - elapsed,
            };
        }

        TurnDecision::Allowed
    }

    pub fn record_attempt(
        &mut self,
        execution_id: &ExecutionId,
        conflict_id: &ConflictId,
    ) {
        let state = self.execution_turns
            .entry(execution_id.clone())
            .or_insert_with(|| TurnState {
                total_turns: 0,
                per_conflict_turns: HashMap::new(),
                last_attempt: Utc::now(),
                escalated: false,
            });

        state.total_turns += 1;
        *state.per_conflict_turns
            .entry(conflict_id.clone())
            .or_insert(0) += 1;
        state.last_attempt = Utc::now();
    }

    pub fn mark_escalated(&mut self, execution_id: &ExecutionId) {
        if let Some(state) = self.execution_turns.get_mut(execution_id) {
            state.escalated = true;
        }
    }
}

#[derive(Debug)]
pub enum TurnDecision {
    Allowed,
    GlobalLimitReached { total: u32, limit: u32 },
    ConflictLimitReached { turns: u32, limit: u32 },
    CooldownActive { remaining_secs: u64 },
}
```

## Conflict Resolution Pipeline

```rust
pub struct ConflictResolutionPipeline {
    detector: GitConflictDetector,
    semantic_detector: SemanticConflictDetector,
    strategy_selector: StrategySelector,
    ai_engine: AiResolutionEngine,
    rollback_manager: RollbackManager,
    turn_tracker: TurnTracker,
    event_tx: mpsc::Sender<Event>,
}

impl ConflictResolutionPipeline {
    pub async fn resolve_all_conflicts(
        &mut self,
        execution_id: ExecutionId,
    ) -> Result<PipelineResult> {
        // Create checkpoint before resolution
        let checkpoint_id = self.rollback_manager
            .create_checkpoint(execution_id.clone(), "pre-conflict-resolution")
            .await?;

        // Detect git conflicts
        let git_conflicts = self.detector.detect_current_conflicts().await?;

        let mut results = Vec::new();
        let mut all_resolved = true;

        for conflict in git_conflicts {
            let conflict_id = ConflictId::from(&conflict);

            // Build resolution context
            let context = ResolutionContext {
                execution_id: execution_id.clone(),
                conflict_id: conflict_id.clone(),
                attempts: self.turn_tracker
                    .execution_turns
                    .get(&execution_id)
                    .and_then(|s| s.per_conflict_turns.get(&conflict_id))
                    .copied()
                    .unwrap_or(0),
            };

            // Select strategy
            let strategy = self.strategy_selector.select_strategy(
                &Conflict::GitMerge(conflict.clone()),
                &context,
            );

            // Check turn limits
            let max_turns = match &strategy {
                ResolutionStrategy::AiAssisted { max_turns, .. } => *max_turns,
                _ => 1,
            };

            match self.turn_tracker.can_attempt(&execution_id, &conflict_id, max_turns) {
                TurnDecision::Allowed => {
                    // Record attempt
                    self.turn_tracker.record_attempt(&execution_id, &conflict_id);

                    // Execute resolution
                    let result = self.execute_strategy(&conflict, &strategy).await?;

                    match &result {
                        ResolutionResult::Resolved { .. } => {
                            self.emit_event(Event::ConflictResolved {
                                execution_id: execution_id.clone(),
                                conflict_id: conflict_id.clone(),
                            }).await;
                        }
                        ResolutionResult::MaxTurnsExceeded { .. } => {
                            all_resolved = false;
                        }
                        ResolutionResult::EscalatedToManual { .. } => {
                            self.turn_tracker.mark_escalated(&execution_id);
                            all_resolved = false;
                        }
                        _ => {
                            all_resolved = false;
                        }
                    }

                    results.push((conflict_id, result));
                }
                decision => {
                    // Turn limit reached
                    self.emit_event(Event::TurnLimitReached {
                        execution_id: execution_id.clone(),
                        conflict_id: conflict_id.clone(),
                        decision: decision.clone(),
                    }).await;

                    all_resolved = false;
                    results.push((
                        conflict_id,
                        ResolutionResult::EscalatedToManual {
                            reason: format!("Turn limit: {:?}", decision),
                        },
                    ));
                }
            }
        }

        // Check semantic conflicts after git resolution
        if all_resolved {
            let changed_files = self.get_changed_files().await?;
            let semantic_conflicts = self.semantic_detector
                .detect_signature_mismatches(&changed_files)
                .await?;

            if !semantic_conflicts.is_empty() {
                // Handle semantic conflicts
                for conflict in semantic_conflicts {
                    let result = self.resolve_semantic_conflict(&conflict, &execution_id).await?;
                    all_resolved &= matches!(result, ResolutionResult::Resolved { .. });
                }
            }
        }

        // If not all resolved, offer rollback
        if !all_resolved {
            Ok(PipelineResult::PartialSuccess {
                checkpoint_id,
                results,
                can_rollback: true,
            })
        } else {
            Ok(PipelineResult::Success { results })
        }
    }

    async fn execute_strategy(
        &self,
        conflict: &GitMergeConflict,
        strategy: &ResolutionStrategy,
    ) -> Result<ResolutionResult> {
        match strategy {
            ResolutionStrategy::AutoMerge { strategy: git_strategy } => {
                self.auto_merge(conflict, git_strategy).await
            }
            ResolutionStrategy::AiAssisted { .. } => {
                self.ai_engine.resolve_conflict(conflict, strategy).await
            }
            ResolutionStrategy::TakeSide { side } => {
                self.take_side(conflict, side).await
            }
            ResolutionStrategy::ManualEscalation { reason, .. } => {
                Ok(ResolutionResult::EscalatedToManual {
                    reason: reason.clone(),
                })
            }
            ResolutionStrategy::Rollback { checkpoint_id } => {
                self.rollback_manager.rollback(checkpoint_id).await?;
                Ok(ResolutionResult::RolledBack {
                    checkpoint_id: checkpoint_id.clone(),
                })
            }
        }
    }
}

#[derive(Debug)]
pub enum PipelineResult {
    Success {
        results: Vec<(ConflictId, ResolutionResult)>,
    },
    PartialSuccess {
        checkpoint_id: CheckpointId,
        results: Vec<(ConflictId, ResolutionResult)>,
        can_rollback: bool,
    },
    RolledBack {
        checkpoint_id: CheckpointId,
    },
}
```

## Configuration

```toml
[conflict_resolver]
# Turn limits
max_turns_simple = 2
max_turns_moderate = 3
max_turns_complex = 5
max_turns_severe = 7
global_max_turns = 15

# Cooldown between attempts (seconds)
attempt_cooldown_secs = 5

# Auto-escalation thresholds
auto_escalate_after_turns = 10
auto_rollback_on_failure = true

# Checkpoint retention (hours)
checkpoint_retention_hours = 72

# AI resolution settings
ai_context_budget_simple = 4000
ai_context_budget_moderate = 8000
ai_context_budget_complex = 16000
ai_context_budget_severe = 32000

# Semantic conflict detection
enable_semantic_detection = true
run_tests_after_resolution = true
test_command = "cargo test"

[conflict_resolver.auto_merge]
# Git merge strategies to try
strategies = ["patience", "histogram", "recursive"]

[conflict_resolver.rollback]
# Max checkpoints to keep
max_checkpoints = 50
# Auto-cleanup enabled
auto_cleanup = true
```

## Events Emitted

```rust
pub enum ConflictEvent {
    ConflictDetected {
        execution_id: ExecutionId,
        conflict_id: ConflictId,
        conflict_type: String,
        complexity: ConflictComplexity,
    },
    ResolutionAttempted {
        execution_id: ExecutionId,
        conflict_id: ConflictId,
        strategy: String,
        turn: u32,
    },
    ConflictResolved {
        execution_id: ExecutionId,
        conflict_id: ConflictId,
        turns_used: u32,
        strategy_used: String,
    },
    ResolutionFailed {
        execution_id: ExecutionId,
        conflict_id: ConflictId,
        reason: String,
    },
    TurnLimitReached {
        execution_id: ExecutionId,
        conflict_id: ConflictId,
        decision: TurnDecision,
    },
    EscalatedToManual {
        execution_id: ExecutionId,
        conflict_id: ConflictId,
        reason: String,
    },
    CheckpointCreated {
        execution_id: ExecutionId,
        checkpoint_id: CheckpointId,
    },
    RollbackPerformed {
        execution_id: ExecutionId,
        checkpoint_id: CheckpointId,
        result: RollbackResult,
    },
}
```

## Testing Strategy

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_repo() -> (TempDir, PathBuf) {
        let temp = TempDir::new().unwrap();
        let path = temp.path().to_owned();

        Command::new("git")
            .args(["init"])
            .current_dir(&path)
            .output()
            .unwrap();

        (temp, path)
    }

    fn create_conflict(repo_path: &Path) {
        // Create base file
        std::fs::write(repo_path.join("test.rs"), "fn main() {}\n").unwrap();
        Command::new("git").args(["add", "."]).current_dir(repo_path).output().unwrap();
        Command::new("git").args(["commit", "-m", "base"]).current_dir(repo_path).output().unwrap();

        // Create branch with change
        Command::new("git").args(["checkout", "-b", "feature"]).current_dir(repo_path).output().unwrap();
        std::fs::write(repo_path.join("test.rs"), "fn main() { feature(); }\n").unwrap();
        Command::new("git").args(["commit", "-am", "feature"]).current_dir(repo_path).output().unwrap();

        // Create conflicting change on main
        Command::new("git").args(["checkout", "main"]).current_dir(repo_path).output().unwrap();
        std::fs::write(repo_path.join("test.rs"), "fn main() { main_change(); }\n").unwrap();
        Command::new("git").args(["commit", "-am", "main"]).current_dir(repo_path).output().unwrap();

        // Attempt merge (will conflict)
        let _ = Command::new("git").args(["merge", "feature"]).current_dir(repo_path).output();
    }

    #[tokio::test]
    async fn test_conflict_detection() {
        let (_temp, repo_path) = create_test_repo();
        create_conflict(&repo_path);

        let detector = GitConflictDetector::new(&repo_path).unwrap();
        let conflicts = detector.detect_current_conflicts().await.unwrap();

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].file_path, PathBuf::from("test.rs"));
    }

    #[tokio::test]
    async fn test_turn_tracker_limits() {
        let mut tracker = TurnTracker {
            config: TurnConfig {
                max_turns_simple: 2,
                global_max_turns: 5,
                ..Default::default()
            },
            execution_turns: HashMap::new(),
        };

        let exec_id = ExecutionId::new();
        let conflict_id = ConflictId::new();

        // First two attempts should be allowed
        for _ in 0..2 {
            assert!(matches!(
                tracker.can_attempt(&exec_id, &conflict_id, 2),
                TurnDecision::Allowed
            ));
            tracker.record_attempt(&exec_id, &conflict_id);
        }

        // Third attempt should hit conflict limit
        assert!(matches!(
            tracker.can_attempt(&exec_id, &conflict_id, 2),
            TurnDecision::ConflictLimitReached { .. }
        ));
    }

    #[tokio::test]
    async fn test_checkpoint_and_rollback() {
        let (_temp, repo_path) = create_test_repo();

        // Create initial state
        std::fs::write(repo_path.join("file.txt"), "original").unwrap();
        Command::new("git").args(["add", "."]).current_dir(&repo_path).output().unwrap();
        Command::new("git").args(["commit", "-m", "initial"]).current_dir(&repo_path).output().unwrap();

        let mut rollback_mgr = RollbackManager {
            repo_path: repo_path.clone(),
            checkpoints: HashMap::new(),
        };

        // Create checkpoint
        let cp_id = rollback_mgr
            .create_checkpoint(ExecutionId::new(), "test")
            .await
            .unwrap();

        // Modify file
        std::fs::write(repo_path.join("file.txt"), "modified").unwrap();
        Command::new("git").args(["commit", "-am", "modify"]).current_dir(&repo_path).output().unwrap();

        // Rollback
        let result = rollback_mgr.rollback(&cp_id).await.unwrap();
        assert!(matches!(result, RollbackResult::Success));

        // Verify rollback
        let content = std::fs::read_to_string(repo_path.join("file.txt")).unwrap();
        assert_eq!(content, "original");
    }
}
```

## Dependencies

```toml
[dependencies]
gix = { version = "0.66", features = ["blocking-network-client"] }
tree-sitter = "0.24"
tree-sitter-rust = "0.23"
tokio = { version = "1.43", features = ["process", "fs"] }
chrono = { version = "0.4", features = ["serde"] }
serde = { version = "1.0", features = ["derive"] }
thiserror = "2.0"
tracing = "0.1"
```
