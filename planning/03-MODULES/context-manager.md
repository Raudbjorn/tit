# Context Manager Module

## Overview

The Context Manager is responsible for preparing the information package sent to AI agents. It handles token budgeting, semantic pruning, TOON compression, tree-sitter analysis, and secret scanning.

**Goal**: Maximize signal-to-noise ratio within token budget constraints while ensuring no secrets are leaked to LLMs.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          CONTEXT MANAGER                                     │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  Task Input ──────────────────────────────────────────────────────►        │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                      CONTEXT PIPELINE                                │   │
│  │                                                                      │   │
│  │  ┌──────────┐   ┌──────────┐   ┌──────────┐   ┌──────────┐         │   │
│  │  │  Gather  │──►│  Prune   │──►│  Secret  │──►│ Compress │         │   │
│  │  │  Files   │   │ (Rank)   │   │  Scan    │   │  (TOON)  │         │   │
│  │  └──────────┘   └──────────┘   └──────────┘   └──────────┘         │   │
│  │       │              │              │              │                │   │
│  │       │              │              │              │                │   │
│  │       ▼              ▼              ▼              ▼                │   │
│  │  ┌──────────┐   ┌──────────┐   ┌──────────┐   ┌──────────┐         │   │
│  │  │ tree-    │   │ Relevance│   │  Regex   │   │   TOON   │         │   │
│  │  │ sitter   │   │  Scorer  │   │ Patterns │   │  Encoder │         │   │
│  │  │ Parser   │   │          │   │          │   │          │         │   │
│  │  └──────────┘   └──────────┘   └──────────┘   └──────────┘         │   │
│  │                                                                      │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ──────────────────────────────────────────────────────► Context Output    │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Token Budget Management

Different AI models have different context limits:

| Model | Context Limit | Recommended Budget |
|-------|---------------|-------------------|
| Claude 3.5 Sonnet | 200K tokens | 150K tokens |
| Claude 3 Opus | 200K tokens | 150K tokens |
| Gemini 1.5 Pro | 1M tokens | 500K tokens |
| GPT-4 Turbo | 128K tokens | 100K tokens |

```rust
// tit-core/src/context/budget.rs

/// Token budget configuration.
#[derive(Debug, Clone)]
pub struct TokenBudget {
    /// Maximum tokens allowed
    pub max_tokens: u64,

    /// Reserved for system prompt
    pub system_reserve: u64,

    /// Reserved for output
    pub output_reserve: u64,

    /// Available for context
    pub available: u64,
}

impl TokenBudget {
    pub fn for_model(model: &str) -> Self {
        match model {
            "claude-3-opus" | "claude-3.5-sonnet" => Self {
                max_tokens: 200_000,
                system_reserve: 5_000,
                output_reserve: 8_000,
                available: 187_000,
            },
            "gemini-1.5-pro" => Self {
                max_tokens: 1_000_000,
                system_reserve: 5_000,
                output_reserve: 16_000,
                available: 979_000,
            },
            "gpt-4-turbo" => Self {
                max_tokens: 128_000,
                system_reserve: 5_000,
                output_reserve: 8_000,
                available: 115_000,
            },
            _ => Self::default(),
        }
    }

    /// Allocate budget across context sections.
    pub fn allocate(&self) -> BudgetAllocation {
        let available = self.available;

        BudgetAllocation {
            // Primary files (directly mentioned/modified): 40%
            primary_files: (available as f64 * 0.40) as u64,
            // Related files (imports, tests): 25%
            related_files: (available as f64 * 0.25) as u64,
            // Issue/PR context: 15%
            issue_context: (available as f64 * 0.15) as u64,
            // Review threads: 10%
            review_threads: (available as f64 * 0.10) as u64,
            // Historical patterns: 5%
            patterns: (available as f64 * 0.05) as u64,
            // Instructions: 5%
            instructions: (available as f64 * 0.05) as u64,
        }
    }
}

impl Default for TokenBudget {
    fn default() -> Self {
        Self {
            max_tokens: 100_000,
            system_reserve: 5_000,
            output_reserve: 8_000,
            available: 87_000,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BudgetAllocation {
    pub primary_files: u64,
    pub related_files: u64,
    pub issue_context: u64,
    pub review_threads: u64,
    pub patterns: u64,
    pub instructions: u64,
}
```

---

## File Gathering

```rust
// tit-core/src/context/gatherer.rs

use std::collections::HashSet;

/// Gathers files relevant to a task.
pub struct FileGatherer {
    /// Repository root
    repo_root: PathBuf,

    /// Git client for history queries
    git: GitClient,

    /// tree-sitter parsers
    parsers: TreeSitterParsers,
}

impl FileGatherer {
    /// Gather all files relevant to a task.
    pub async fn gather(&self, task: &Task) -> Result<GatheredFiles, ContextError> {
        let mut files = GatheredFiles::new();

        // 1. Files explicitly mentioned in issue/task
        let mentioned = self.extract_mentioned_files(task).await?;
        for path in mentioned {
            files.add(path, InclusionReason::DirectlyModified);
        }

        // 2. Files from co-change history
        let co_changed = self.get_co_change_files(&files.paths()).await?;
        for path in co_changed {
            files.add(path, InclusionReason::CoChangeHistory);
        }

        // 3. Files that import/are imported by primary files
        let imports = self.analyze_imports(&files.paths()).await?;
        for (path, reason) in imports {
            files.add(path, reason);
        }

        // 4. Test files for primary files
        let tests = self.find_test_files(&files.paths()).await?;
        for path in tests {
            files.add(path, InclusionReason::TestFor);
        }

        // 5. Files in same directory (limited)
        let siblings = self.get_sibling_files(&files.paths(), 3).await?;
        for path in siblings {
            files.add(path, InclusionReason::SameDirectory);
        }

        Ok(files)
    }

    /// Extract file paths mentioned in issue body or comments.
    async fn extract_mentioned_files(&self, task: &Task) -> Result<Vec<PathBuf>, ContextError> {
        let mut paths = vec![];

        // Regex patterns for file references
        let patterns = [
            r"`([a-zA-Z0-9_\-./]+\.[a-zA-Z]+)`",  // `path/to/file.rs`
            r"(?:in|at|see|file)\s+([a-zA-Z0-9_\-./]+\.[a-zA-Z]+)",  // in path/to/file.rs
            r"([a-zA-Z0-9_\-./]+\.[a-zA-Z]+):\d+",  // path/to/file.rs:42
        ];

        for pattern in patterns {
            let re = regex::Regex::new(pattern)?;
            for cap in re.captures_iter(&task.description) {
                if let Some(path) = cap.get(1) {
                    let full_path = self.repo_root.join(path.as_str());
                    if full_path.exists() {
                        paths.push(full_path);
                    }
                }
            }
        }

        Ok(paths)
    }

    /// Get files that historically change together with given files.
    async fn get_co_change_files(
        &self,
        primary_files: &[PathBuf],
    ) -> Result<Vec<PathBuf>, ContextError> {
        let mut co_change_counts: HashMap<PathBuf, u32> = HashMap::new();

        for primary in primary_files {
            // Get commits that touched this file
            let commits = self.git.commits_for_file(primary, 50).await?;

            for commit in commits {
                // Get other files in same commit
                let files = self.git.files_in_commit(&commit).await?;
                for file in files {
                    if !primary_files.contains(&file) {
                        *co_change_counts.entry(file).or_default() += 1;
                    }
                }
            }
        }

        // Return files with high co-change frequency
        let mut co_changed: Vec<_> = co_change_counts.into_iter()
            .filter(|(_, count)| *count >= 3)  // At least 3 co-occurrences
            .collect();

        co_changed.sort_by(|a, b| b.1.cmp(&a.1));

        Ok(co_changed.into_iter()
            .take(10)  // Limit to top 10
            .map(|(path, _)| path)
            .collect())
    }

    /// Analyze imports using tree-sitter.
    async fn analyze_imports(
        &self,
        files: &[PathBuf],
    ) -> Result<Vec<(PathBuf, InclusionReason)>, ContextError> {
        let mut result = vec![];

        for file in files {
            let content = tokio::fs::read_to_string(file).await?;
            let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");

            let imports = match ext {
                "rs" => self.parsers.rust.extract_imports(&content)?,
                "ts" | "tsx" => self.parsers.typescript.extract_imports(&content)?,
                "py" => self.parsers.python.extract_imports(&content)?,
                "go" => self.parsers.go.extract_imports(&content)?,
                _ => vec![],
            };

            for import in imports {
                let import_path = self.resolve_import(&import, file)?;
                if let Some(path) = import_path {
                    result.push((path, InclusionReason::ImportedBy));
                }
            }
        }

        Ok(result)
    }

    /// Find test files corresponding to source files.
    async fn find_test_files(&self, source_files: &[PathBuf]) -> Result<Vec<PathBuf>, ContextError> {
        let mut test_files = vec![];

        for source in source_files {
            let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let ext = source.extension().and_then(|e| e.to_str()).unwrap_or("");

            // Common test file patterns
            let patterns = [
                format!("{}_test.{}", stem, ext),
                format!("test_{}.{}", stem, ext),
                format!("{}.test.{}", stem, ext),
                format!("{}.spec.{}", stem, ext),
            ];

            // Check in same directory
            for pattern in &patterns {
                let test_path = source.with_file_name(pattern);
                if test_path.exists() {
                    test_files.push(test_path);
                }
            }

            // Check in tests/ directory
            let tests_dir = self.repo_root.join("tests");
            if tests_dir.exists() {
                for pattern in &patterns {
                    let test_path = tests_dir.join(pattern);
                    if test_path.exists() {
                        test_files.push(test_path);
                    }
                }
            }
        }

        Ok(test_files)
    }
}

/// Collection of gathered files with metadata.
#[derive(Debug)]
pub struct GatheredFiles {
    files: Vec<GatheredFile>,
}

#[derive(Debug)]
pub struct GatheredFile {
    pub path: PathBuf,
    pub reason: InclusionReason,
    pub content: Option<String>,
    pub token_count: Option<u64>,
}

impl GatheredFiles {
    pub fn new() -> Self {
        Self { files: vec![] }
    }

    pub fn add(&mut self, path: PathBuf, reason: InclusionReason) {
        // Don't add duplicates
        if !self.files.iter().any(|f| f.path == path) {
            self.files.push(GatheredFile {
                path,
                reason,
                content: None,
                token_count: None,
            });
        }
    }

    pub fn paths(&self) -> Vec<PathBuf> {
        self.files.iter().map(|f| f.path.clone()).collect()
    }
}
```

---

## Semantic Pruning

The "Diff Ranker" that prioritizes files by relevance.

```rust
// tit-core/src/context/pruner.rs

/// Semantic pruner that ranks and filters files by relevance.
pub struct SemanticPruner {
    /// Weights for different signals
    weights: PrunerWeights,
}

#[derive(Debug, Clone)]
pub struct PrunerWeights {
    /// Weight for files directly mentioned
    pub direct_mention: f64,
    /// Weight for files with review comments
    pub review_density: f64,
    /// Weight for recently modified files
    pub recency: f64,
    /// Weight for file size (smaller = better)
    pub size_penalty: f64,
    /// Weight for structural importance
    pub structure: f64,
}

impl Default for PrunerWeights {
    fn default() -> Self {
        Self {
            direct_mention: 1.0,
            review_density: 0.8,
            recency: 0.6,
            size_penalty: 0.3,
            structure: 0.7,
        }
    }
}

impl SemanticPruner {
    /// Rank files by relevance and prune to fit budget.
    pub fn prune(
        &self,
        files: &mut GatheredFiles,
        budget: &BudgetAllocation,
        task: &Task,
    ) -> Vec<PrunedFile> {
        // Score each file
        let mut scored: Vec<_> = files.files.iter()
            .map(|f| {
                let score = self.score_file(f, task);
                (f, score)
            })
            .collect();

        // Sort by score (descending)
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Select files within budget
        let mut selected = vec![];
        let mut used_tokens = 0u64;

        for (file, score) in scored {
            let tokens = file.token_count.unwrap_or(0);

            // Determine budget category
            let category_budget = match file.reason {
                InclusionReason::DirectlyModified => budget.primary_files,
                InclusionReason::ImportedBy | InclusionReason::ImportsFrom
                    | InclusionReason::TestFor | InclusionReason::TestedBy => budget.related_files,
                _ => budget.related_files / 2,
            };

            if used_tokens + tokens <= category_budget {
                selected.push(PrunedFile {
                    path: file.path.clone(),
                    reason: file.reason,
                    content: file.content.clone(),
                    score,
                    include_full: true,
                });
                used_tokens += tokens;
            } else if score > 0.5 {
                // High-value file but doesn't fit - include signatures only
                selected.push(PrunedFile {
                    path: file.path.clone(),
                    reason: file.reason,
                    content: None,  // Will be filled with signatures
                    score,
                    include_full: false,
                });
            }
        }

        selected
    }

    /// Score a file's relevance.
    fn score_file(&self, file: &GatheredFile, task: &Task) -> f64 {
        let mut score = 0.0;

        // Direct mention bonus
        if file.reason == InclusionReason::DirectlyModified {
            score += self.weights.direct_mention;
        }

        // Review density (TODO: from database)
        // score += review_count * self.weights.review_density;

        // Recency (TODO: from git)
        // score += recency_factor * self.weights.recency;

        // Size penalty (larger files get lower scores)
        let size_mb = file.content.as_ref().map(|c| c.len()).unwrap_or(0) as f64 / 1_000_000.0;
        score -= size_mb * self.weights.size_penalty;

        // Structural importance (schema files, config, etc.)
        let path_str = file.path.to_string_lossy();
        if path_str.contains("schema") || path_str.contains("config") || path_str.contains("Cargo.toml") {
            score += self.weights.structure;
        }

        score.max(0.0)
    }
}

#[derive(Debug)]
pub struct PrunedFile {
    pub path: PathBuf,
    pub reason: InclusionReason,
    pub content: Option<String>,
    pub score: f64,
    pub include_full: bool,
}
```

---

## Signature Extraction with Tree-Sitter

```rust
// tit-core/src/context/signatures.rs

use tree_sitter::{Language, Parser, Query, QueryCursor};

/// Extracts function/class signatures for overview context.
pub struct SignatureExtractor {
    rust_parser: Parser,
    rust_query: Query,
    typescript_parser: Parser,
    typescript_query: Query,
}

impl SignatureExtractor {
    pub fn new() -> Result<Self, ContextError> {
        let mut rust_parser = Parser::new();
        rust_parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;

        // Query for Rust function signatures
        let rust_query = Query::new(
            &tree_sitter_rust::LANGUAGE.into(),
            r#"
            (function_item
                (visibility_modifier)? @vis
                name: (identifier) @name
                parameters: (parameters) @params
                return_type: (type_identifier)? @return
            ) @function

            (impl_item
                type: (type_identifier) @impl_type
                body: (declaration_list
                    (function_item
                        name: (identifier) @method_name
                        parameters: (parameters) @method_params
                    ) @method
                )
            )

            (struct_item
                name: (type_identifier) @struct_name
            ) @struct

            (enum_item
                name: (type_identifier) @enum_name
            ) @enum
            "#,
        )?;

        // Similar for TypeScript...
        let mut typescript_parser = Parser::new();
        typescript_parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())?;

        let typescript_query = Query::new(
            &tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            r#"
            (function_declaration
                name: (identifier) @name
                parameters: (formal_parameters) @params
            ) @function

            (class_declaration
                name: (type_identifier) @class_name
            ) @class

            (method_definition
                name: (property_identifier) @method_name
            ) @method

            (interface_declaration
                name: (type_identifier) @interface_name
            ) @interface
            "#,
        )?;

        Ok(Self {
            rust_parser,
            rust_query,
            typescript_parser,
            typescript_query,
        })
    }

    /// Extract signatures from a file.
    pub fn extract(&mut self, path: &Path, content: &str) -> Result<String, ContextError> {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

        match ext {
            "rs" => self.extract_rust(content),
            "ts" | "tsx" => self.extract_typescript(content),
            _ => Ok(format!("// Signatures not available for .{} files", ext)),
        }
    }

    fn extract_rust(&mut self, content: &str) -> Result<String, ContextError> {
        let tree = self.rust_parser.parse(content, None)
            .ok_or_else(|| ContextError::ParseError("Failed to parse Rust".into()))?;

        let mut cursor = QueryCursor::new();
        let matches = cursor.matches(&self.rust_query, tree.root_node(), content.as_bytes());

        let mut signatures = vec![];

        for m in matches {
            for cap in m.captures {
                let node = cap.node;
                let text = node.utf8_text(content.as_bytes()).unwrap_or("");

                match self.rust_query.capture_names()[cap.index as usize] {
                    "function" | "method" => {
                        // Get just the signature line
                        let sig = text.lines().next().unwrap_or("");
                        if !sig.is_empty() {
                            signatures.push(sig.to_string());
                        }
                    }
                    "struct" | "enum" => {
                        // Get struct/enum definition without body
                        let sig = text.lines()
                            .take_while(|l| !l.contains('{') || l.ends_with('{'))
                            .collect::<Vec<_>>()
                            .join("\n");
                        signatures.push(sig);
                    }
                    _ => {}
                }
            }
        }

        Ok(signatures.join("\n\n"))
    }

    fn extract_typescript(&mut self, content: &str) -> Result<String, ContextError> {
        // Similar to Rust extraction...
        let tree = self.typescript_parser.parse(content, None)
            .ok_or_else(|| ContextError::ParseError("Failed to parse TypeScript".into()))?;

        let mut cursor = QueryCursor::new();
        let matches = cursor.matches(&self.typescript_query, tree.root_node(), content.as_bytes());

        let mut signatures = vec![];

        for m in matches {
            for cap in m.captures {
                let node = cap.node;
                let text = node.utf8_text(content.as_bytes()).unwrap_or("");

                // Simplified extraction
                let sig = text.lines().next().unwrap_or("");
                if !sig.is_empty() {
                    signatures.push(sig.to_string());
                }
            }
        }

        Ok(signatures.join("\n\n"))
    }
}
```

---

## Secret Scanner

```rust
// tit-core/src/context/secrets.rs

use regex::Regex;

/// Scans content for secrets before sending to LLMs.
pub struct SecretScanner {
    patterns: Vec<SecretPattern>,
}

#[derive(Debug)]
struct SecretPattern {
    name: &'static str,
    regex: Regex,
    severity: Severity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Critical,  // Block immediately
    High,      // Warn strongly, block by default
    Medium,    // Warn
}

impl SecretScanner {
    pub fn new() -> Self {
        let patterns = vec![
            SecretPattern {
                name: "AWS Access Key",
                regex: Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "AWS Secret Key",
                regex: Regex::new(r"(?i)aws_secret_access_key\s*=\s*['\"]?([A-Za-z0-9+/=]{40})['\"]?").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "GitHub Token",
                regex: Regex::new(r"gh[ps]_[A-Za-z0-9_]{36,}").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "Generic API Key",
                regex: Regex::new(r"(?i)(api[_-]?key|apikey)\s*[=:]\s*['\"]?([A-Za-z0-9_\-]{20,})['\"]?").unwrap(),
                severity: Severity::High,
            },
            SecretPattern {
                name: "Private Key Header",
                regex: Regex::new(r"-----BEGIN (RSA |EC |DSA |OPENSSH )?PRIVATE KEY-----").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "JWT Token",
                regex: Regex::new(r"eyJ[A-Za-z0-9_-]*\.eyJ[A-Za-z0-9_-]*\.[A-Za-z0-9_-]*").unwrap(),
                severity: Severity::High,
            },
            SecretPattern {
                name: "Database URL with Password",
                regex: Regex::new(r"(?i)(postgres|mysql|mongodb)://[^:]+:[^@]+@").unwrap(),
                severity: Severity::Critical,
            },
            SecretPattern {
                name: "Slack Token",
                regex: Regex::new(r"xox[baprs]-[0-9A-Za-z]{10,}").unwrap(),
                severity: Severity::High,
            },
            SecretPattern {
                name: ".env Variable Assignment",
                regex: Regex::new(r"^[A-Z_]+=((?!example|placeholder|xxx|your)[A-Za-z0-9+/=_\-]{16,})$").unwrap(),
                severity: Severity::Medium,
            },
        ];

        Self { patterns }
    }

    /// Scan context for secrets.
    pub fn scan(&self, context: &Context) -> Result<(), SecretScanError> {
        let mut findings = vec![];

        // Scan file contents
        for file in &context.files {
            if let Some(content) = &file.content {
                for pattern in &self.patterns {
                    if pattern.regex.is_match(content) {
                        findings.push(SecretFinding {
                            pattern_name: pattern.name,
                            file_path: file.path.clone(),
                            severity: pattern.severity,
                        });
                    }
                }
            }
        }

        // Check for critical findings
        let critical: Vec<_> = findings.iter()
            .filter(|f| f.severity == Severity::Critical)
            .collect();

        if !critical.is_empty() {
            return Err(SecretScanError::SecretsFound {
                findings: critical.into_iter().cloned().collect(),
            });
        }

        // Warn about non-critical findings
        if !findings.is_empty() {
            tracing::warn!(
                count = findings.len(),
                "Potential secrets detected (non-critical)"
            );
            for finding in &findings {
                tracing::warn!(
                    pattern = finding.pattern_name,
                    file = ?finding.file_path,
                    severity = ?finding.severity,
                    "Secret pattern match"
                );
            }
        }

        Ok(())
    }

    /// Redact secrets from content.
    pub fn redact(&self, content: &str) -> String {
        let mut result = content.to_string();

        for pattern in &self.patterns {
            result = pattern.regex.replace_all(&result, "[REDACTED]").to_string();
        }

        result
    }
}

#[derive(Debug, Clone)]
pub struct SecretFinding {
    pub pattern_name: &'static str,
    pub file_path: String,
    pub severity: Severity,
}

#[derive(Debug, thiserror::Error)]
pub enum SecretScanError {
    #[error("Critical secrets found in context: {findings:?}")]
    SecretsFound { findings: Vec<SecretFinding> },
}
```

---

## TOON Encoder

```rust
// tit-core/src/context/toon.rs

/// TOON encoder for context compression.
/// TOON (Token-Oriented Object Notation) provides 40-60% token savings vs JSON.
pub struct ToonEncoder;

impl ToonEncoder {
    /// Encode context to TOON format.
    pub fn encode(context: &Context) -> Result<String, ContextError> {
        let mut output = String::new();

        // Header
        output.push_str("# TIT Context (TOON v3.0)\n\n");

        // Task info
        output.push_str("task:\n");
        output.push_str(&format!("  id: {}\n", context.task_id));
        output.push_str(&format!("  type: {:?}\n", context.task_type));
        output.push_str(&format!("  description: {}\n", context.task_description));
        output.push('\n');

        // Files in tabular format for uniform data
        if !context.files.is_empty() {
            output.push_str(&format!("files[{}]{{path, reason, lines}}:\n", context.files.len()));
            for file in &context.files {
                let lines = file.content.as_ref()
                    .map(|c| c.lines().count())
                    .unwrap_or(0);
                output.push_str(&format!(
                    "  {}, {:?}, {}\n",
                    file.path, file.reason, lines
                ));
            }
            output.push('\n');
        }

        // File contents
        for file in &context.files {
            if let Some(content) = &file.content {
                output.push_str(&format!("# {}\n", file.path));
                output.push_str("```\n");
                output.push_str(content);
                if !content.ends_with('\n') {
                    output.push('\n');
                }
                output.push_str("```\n\n");
            }
        }

        // Issue context
        output.push_str("issue:\n");
        output.push_str(&format!("  title: {}\n", context.issue_context.title));
        if let Some(body) = &context.issue_context.body {
            output.push_str("  body: |\n");
            for line in body.lines() {
                output.push_str(&format!("    {}\n", line));
            }
        }
        output.push('\n');

        // Review threads in tabular format
        if !context.review_threads.is_empty() {
            output.push_str(&format!(
                "threads[{}]{{file, line, author, comment, resolved}}:\n",
                context.review_threads.len()
            ));
            for thread in &context.review_threads {
                let comment = thread.comments.first()
                    .map(|c| c.body.lines().next().unwrap_or(""))
                    .unwrap_or("");
                // Truncate long comments
                let comment = if comment.len() > 80 {
                    format!("{}...", &comment[..77])
                } else {
                    comment.to_string()
                };
                output.push_str(&format!(
                    "  {}, {}, {}, \"{}\", {}\n",
                    thread.path,
                    thread.line.unwrap_or(0),
                    thread.comments.first().map(|c| c.author.as_str()).unwrap_or("?"),
                    comment,
                    thread.is_resolved
                ));
            }
            output.push('\n');
        }

        // Patterns (if any)
        if !context.patterns.is_empty() {
            output.push_str(&format!("patterns[{}]{{type, description, confidence}}:\n", context.patterns.len()));
            for pattern in &context.patterns {
                output.push_str(&format!(
                    "  {:?}, \"{}\", {:.2}\n",
                    pattern.pattern_type,
                    pattern.description.chars().take(60).collect::<String>(),
                    pattern.confidence
                ));
            }
            output.push('\n');
        }

        // Instructions
        if !context.instructions.is_empty() {
            output.push_str("instructions: |\n");
            for line in context.instructions.lines() {
                output.push_str(&format!("  {}\n", line));
            }
        }

        Ok(output)
    }

    /// Estimate token count (rough approximation).
    pub fn estimate_tokens(text: &str) -> u64 {
        // Rough estimate: ~4 characters per token for English text
        // Code tends to be denser, so use ~3.5
        (text.len() as f64 / 3.5) as u64
    }
}
```

---

## Context Builder

The main orchestration for building context.

```rust
// tit-core/src/context/builder.rs

/// Builds complete context for a task.
pub struct ContextBuilder {
    gatherer: FileGatherer,
    pruner: SemanticPruner,
    secret_scanner: SecretScanner,
    signature_extractor: SignatureExtractor,
}

impl ContextBuilder {
    /// Build context for a task.
    pub async fn build(
        &mut self,
        task: &Task,
        budget: &TokenBudget,
    ) -> Result<Context, ContextError> {
        let allocation = budget.allocate();

        // 1. Gather files
        tracing::info!(task_id = %task.id, "Gathering context files");
        let mut files = self.gatherer.gather(task).await?;

        // 2. Load file contents and count tokens
        for file in &mut files.files {
            let content = tokio::fs::read_to_string(&file.path).await?;
            file.token_count = Some(ToonEncoder::estimate_tokens(&content));
            file.content = Some(content);
        }

        // 3. Prune to fit budget
        tracing::info!(
            task_id = %task.id,
            file_count = files.files.len(),
            "Pruning context to fit budget"
        );
        let pruned = self.pruner.prune(&mut files, &allocation, task);

        // 4. Extract signatures for files not included in full
        let mut context_files = vec![];
        for pf in pruned {
            if pf.include_full {
                context_files.push(ContextFile {
                    path: pf.path.to_string_lossy().to_string(),
                    content: pf.content.unwrap_or_default(),
                    is_excerpt: false,
                    line_range: None,
                    relevance: pf.score,
                    reason: pf.reason,
                });
            } else {
                // Extract signatures only
                let content = tokio::fs::read_to_string(&pf.path).await?;
                let signatures = self.signature_extractor.extract(&pf.path, &content)?;
                context_files.push(ContextFile {
                    path: pf.path.to_string_lossy().to_string(),
                    content: format!("// Signatures only:\n{}", signatures),
                    is_excerpt: true,
                    line_range: None,
                    relevance: pf.score,
                    reason: pf.reason,
                });
            }
        }

        // 5. Build context object
        let context = Context {
            hash: Self::compute_hash(&context_files),
            task_id: task.id,
            token_budget: budget.available,
            token_count: context_files.iter()
                .map(|f| ToonEncoder::estimate_tokens(&f.content))
                .sum(),
            files: context_files,
            issue_context: self.build_issue_context(task).await?,
            review_threads: self.load_review_threads(task).await?,
            patterns: self.load_relevant_patterns(task).await?,
            instructions: self.build_instructions(task),
            format: ContextFormat::Toon,
        };

        // 6. Secret scan
        tracing::info!(task_id = %task.id, "Scanning for secrets");
        self.secret_scanner.scan(&context)?;

        tracing::info!(
            task_id = %task.id,
            token_count = context.token_count,
            file_count = context.files.len(),
            "Context built successfully"
        );

        Ok(context)
    }

    fn compute_hash(files: &[ContextFile]) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        for file in files {
            hasher.update(file.path.as_bytes());
            hasher.update(file.content.as_bytes());
        }
        format!("{:x}", hasher.finalize())
    }

    fn build_instructions(&self, task: &Task) -> String {
        format!(
            r#"## Instructions

1. Analyze the provided context carefully
2. Implement the requested changes for: {}
3. Follow existing code style and patterns
4. Ensure your changes are minimal and focused
5. Do not modify files outside the scope of this task

## Quality Requirements
- No security vulnerabilities
- Follow SOLID principles
- Add tests if adding new functionality
- Update documentation if needed
"#,
            task.description
        )
    }
}
```

---

## Configuration

```toml
# ~/.tit/config.toml

[context]
# Default token budget
default_budget = 100000

# Maximum files to include
max_files = 50

# Include test files by default
include_tests = false

# Secret scanning strictness
secret_scan_mode = "strict"  # "strict", "warn", "disabled"

# File types to always exclude
excluded_patterns = [
    "*.min.js",
    "*.min.css",
    "*.lock",
    "*.log",
    "node_modules/**",
    ".git/**",
    "target/**",
]

# Files to always include (if they exist)
always_include = [
    "Cargo.toml",
    "package.json",
    "README.md",
]

[context.pruner]
direct_mention_weight = 1.0
review_density_weight = 0.8
recency_weight = 0.6
size_penalty_weight = 0.3
structure_weight = 0.7
```
