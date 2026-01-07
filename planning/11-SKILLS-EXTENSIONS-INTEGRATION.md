# Skills & Extensions Integration

## Overview

This document specifies how TIT integrates with Claude Code Skills and Gemini CLI Extensions, with a **quality-first** design philosophy.

### Design Priorities (In Order)

| Priority | Concern | Why It Matters |
|----------|---------|----------------|
| **1st** | Output Quality | Context bloat → attention dilution → missed details → hallucinations |
| **2nd** | Latency | More context → longer "thinking" → slower iteration → broken flow |
| **3rd** | Cost | Using CLI tools (subscription), not API (per-token) — less relevant |

### The Core Problem We're Solving

```
┌─────────────────────────────────────────────────────────────────────┐
│                 CONTEXT QUALITY DEGRADATION                         │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Context Size    │ Model Behavior                                   │
│  ────────────────┼─────────────────────────────────────────────     │
│  Focused (<2k)   │ ✅ Follows instructions precisely                │
│  Moderate (2-8k) │ ⚠️  Some drift, still manageable                 │
│  Bloated (8-32k) │ ❌ "Lost in the middle" phenomenon               │
│  Stuffed (32k+)  │ 💀 Instruction amnesia, repetition, hallucination│
│                                                                     │
│  INSIGHT: More context ≠ better results                            │
│           Focused context = better results                          │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## A. Architectural Philosophy

### The Signal-to-Noise Principle

Every byte in context must earn its place. Design all tools and skills to maximize **relevance density**.

```
┌─────────────────────────────────────────────────────────────────────┐
│              SIGNAL-TO-NOISE OPTIMIZATION                           │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  BAD: Noisy Context                                                │
│  ░░░░░░░░░░░░░░░░█░░░░░░░░░░░░░░░░░░░░░█░░░░░░░░░░░░░░░░░░░░░░░░░ │
│                  ▲                     ▲                            │
│             (signal buried in noise — model misses it)              │
│                                                                     │
│  GOOD: Focused Context                                              │
│  ████████████████████████████                                       │
│  ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲                                       │
│  (all signal — model sees everything important)                     │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Push vs Pull: Why MCP Resources Are Dangerous

```
┌─────────────────────────────────────────────────────────────────────┐
│                    PUSH vs PULL MODEL                               │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  PUSH (MCP Resources) — AVOID                                      │
│  ─────────────────────────────                                      │
│  • Server decides what model "might need"                          │
│  • Content injected without model asking                           │
│  • No granularity — get everything or nothing                      │
│  • Result: Context stuffing, quality degradation                   │
│                                                                     │
│  PULL (MCP Tools) — EMBRACE                                        │
│  ──────────────────────────                                        │
│  • Model decides what it needs                                     │
│  • Content fetched on demand                                       │
│  • Granular — fetch exactly what's relevant                        │
│  • Result: Focused context, high quality output                    │
│                                                                     │
│  DECISION: TIT exposes Tools, not Resources                        │
│            (Exception: tiny static config <100 tokens)             │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### The Capability Manifest (Single Source of Truth)

All tools are defined in `capabilities.yaml` and generated into provider-specific formats:

```yaml
# capabilities.yaml — THE source of truth
meta:
  version: "1.0.0"
  philosophy: "pull-not-push"

tools:
  # ══════════════════════════════════════════════════════════════════
  # TIER 1: INDEX (What exists? ~10-20 tokens per item)
  # ══════════════════════════════════════════════════════════════════
  - name: list_issues
    tier: index
    description: "List issues matching filters. Returns IDs and titles only."
    parameters:
      - name: state
        type: enum[open, closed, all]
        default: open
      - name: labels
        type: array[string]
        required: false
      - name: limit
        type: int
        default: 20
    returns: "Array of {id, title, state, label_names}"
    typical_response_size: "~20 tokens per issue"

  - name: list_files
    tier: index
    description: "List files in directory. Returns paths only, not content."
    parameters:
      - name: path
        type: string
        default: "."
      - name: pattern
        type: string
        required: false
      - name: max_depth
        type: int
        default: 2
    returns: "Array of file paths"
    typical_response_size: "~5 tokens per file"

  # ══════════════════════════════════════════════════════════════════
  # TIER 2: PEEK (Quick summary. ~30-50 tokens)
  # ══════════════════════════════════════════════════════════════════
  - name: peek_issue
    tier: peek
    description: "Get issue metadata without body or comments."
    parameters:
      - name: issue_id
        type: int
        required: true
    returns: |
      {
        id, title, state, author, created_at,
        labels: [names only],
        blocked_by: [issue IDs only],
        has_body: bool,
        comment_count: int,
        linked_pr_count: int
      }
    typical_response_size: "~50 tokens"

  - name: outline_file
    tier: peek
    description: "Get file structure without content. Uses tree-sitter."
    parameters:
      - name: path
        type: string
        required: true
    returns: |
      {
        path, language, line_count,
        symbols: [{name, kind, line, signature_preview}]
      }
    typical_response_size: "~10 tokens per symbol"

  # ══════════════════════════════════════════════════════════════════
  # TIER 3: FETCH (Specific content. Variable size, controlled.)
  # ══════════════════════════════════════════════════════════════════
  - name: read_issue_body
    tier: fetch
    description: "Get issue body text only. Call after peek if needed."
    parameters:
      - name: issue_id
        type: int
        required: true
    returns: "Issue body markdown"
    typical_response_size: "100-500 tokens"
    prerequisite: "Call peek_issue first to confirm body is relevant"

  - name: read_symbol
    tier: fetch
    description: "Get a specific symbol's code. Much smaller than full file."
    parameters:
      - name: path
        type: string
        required: true
      - name: symbol
        type: string
        required: true
      - name: include_context_lines
        type: int
        default: 3
    returns: "Symbol definition with minimal surrounding context"
    typical_response_size: "50-200 tokens"
    prerequisite: "Call outline_file first to identify symbol"

  - name: read_issue_comments
    tier: fetch
    description: "Get issue comments. Paginated, newest first."
    parameters:
      - name: issue_id
        type: int
        required: true
      - name: limit
        type: int
        default: 5
      - name: offset
        type: int
        default: 0
    returns: "Array of {author, created_at, body}"
    typical_response_size: "~100 tokens per comment"
    prerequisite: "Call peek_issue first to see comment_count"

  # ══════════════════════════════════════════════════════════════════
  # TIER 4: FULL (Last resort. Large. Requires justification.)
  # ══════════════════════════════════════════════════════════════════
  - name: read_file_full
    tier: full
    description: "Read entire file. ONLY when outline + symbols insufficient."
    parameters:
      - name: path
        type: string
        required: true
      - name: reason
        type: string
        required: true  # Force model to justify
    returns: "Full file content"
    typical_response_size: "200-2000+ tokens"
    warning: "Large response. Prefer outline_file + read_symbol."

  - name: get_issue_full
    tier: full
    description: "Get issue with body and all comments. ONLY for synthesis."
    parameters:
      - name: issue_id
        type: int
        required: true
      - name: reason
        type: string
        required: true  # Force model to justify
    returns: "Complete issue with all content"
    typical_response_size: "500-5000+ tokens"
    warning: "Large response. Prefer peek + selective fetch."

# Tool tiers for documentation and skill training
tiers:
  index:
    description: "What exists? Lists and enumerations."
    typical_size: "10-20 tokens per item"
    use_first: true

  peek:
    description: "Quick look. Metadata and structure."
    typical_size: "30-100 tokens"
    use_after: "index"

  fetch:
    description: "Specific content. Surgical extraction."
    typical_size: "50-500 tokens"
    use_after: "peek"

  full:
    description: "Everything. Last resort only."
    typical_size: "500-5000+ tokens"
    use_after: "fetch failed to provide enough"
    requires_justification: true
```

---

## B. The Tool Tiers System

### Tier Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                    PROGRESSIVE DISCLOSURE TIERS                     │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  TIER 1: INDEX          "What exists?"                             │
│  ─────────────────────────────────────                              │
│  list_issues()      → [{id: 123, title: "Auth"}, ...]              │
│  list_files()       → ["src/auth.rs", "src/db.rs", ...]            │
│  list_branches()    → ["main", "feat/auth", ...]                   │
│                                                                     │
│  Size: ~10-20 tokens per item                                      │
│  Always start here.                                                 │
│                                                                     │
│  ─────────────────────────────────────────────────────────────     │
│                              ▼                                      │
│  TIER 2: PEEK           "Quick look"                               │
│  ─────────────────────────────────                                  │
│  peek_issue(123)    → {title, state, blockers: [456], comments: 12}│
│  outline_file(path) → {symbols: [{name, kind, line}], lines: 234}  │
│  peek_pr(42)        → {title, state, files_changed: 5, +120/-30}   │
│                                                                     │
│  Size: ~30-100 tokens                                              │
│  Use to decide if you need more.                                   │
│                                                                     │
│  ─────────────────────────────────────────────────────────────     │
│                              ▼                                      │
│  TIER 3: FETCH          "Get specific content"                     │
│  ─────────────────────────────────────────                          │
│  read_issue_body(123)         → "## Description\n..."              │
│  read_symbol(path, "func")    → "pub fn func() { ... }"            │
│  read_issue_comments(123, 3)  → [latest 3 comments]                │
│  read_pr_diff(42, "auth.rs")  → diff for one file only             │
│                                                                     │
│  Size: ~50-500 tokens                                              │
│  Surgical. Get only what task requires.                            │
│                                                                     │
│  ─────────────────────────────────────────────────────────────     │
│                              ▼                                      │
│  TIER 4: FULL           "Last resort"                              │
│  ────────────────────────────────                                   │
│  read_file_full(path, reason="need full AST")                      │
│  get_issue_full(123, reason="synthesizing all feedback")           │
│  get_pr_full(42, reason="comprehensive review")                    │
│                                                                     │
│  Size: ~500-5000+ tokens                                           │
│  Requires justification. Model must explain why tiers 1-3 failed.  │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Rust Implementation

```rust
// src/tools/mod.rs

use serde::{Deserialize, Serialize};

/// Tool tier determines access pattern and typical response size
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolTier {
    /// Lists and enumerations. ~10-20 tokens per item.
    Index = 1,

    /// Metadata and structure. ~30-100 tokens total.
    Peek = 2,

    /// Specific content extraction. ~50-500 tokens.
    Fetch = 3,

    /// Full content dump. 500-5000+ tokens. Requires justification.
    Full = 4,
}

/// Every tool must declare its tier
pub trait TitTool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn tier(&self) -> ToolTier;

    /// For Tier::Full tools, this returns the justification parameter
    fn requires_justification(&self) -> bool {
        self.tier() == ToolTier::Full
    }

    fn execute(&self, args: serde_json::Value) -> Result<ToolResponse, ToolError>;
}

/// Response includes size metadata for observability
#[derive(Debug, Serialize)]
pub struct ToolResponse {
    pub content: serde_json::Value,

    /// Approximate token count of response
    pub estimated_tokens: u32,

    /// Hint for what to call next (progressive disclosure)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_step_hint: Option<String>,

    /// For paginated results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

// ═══════════════════════════════════════════════════════════════════
// TIER 1: INDEX TOOLS
// ═══════════════════════════════════════════════════════════════════

pub struct ListIssues;

impl TitTool for ListIssues {
    fn name(&self) -> &'static str { "list_issues" }
    fn tier(&self) -> ToolTier { ToolTier::Index }
    fn description(&self) -> &'static str {
        "List issues matching filters. Returns IDs, titles, and state only. \
         ~20 tokens per issue. Always start here before fetching issue details."
    }

    fn execute(&self, args: serde_json::Value) -> Result<ToolResponse, ToolError> {
        let filters: IssueFilters = serde_json::from_value(args)?;
        let issues = self.fetch_issues(&filters)?;

        // Return minimal representation
        let summary: Vec<IssueSummary> = issues.iter().map(|i| IssueSummary {
            id: i.id,
            title: i.title.clone(),
            state: i.state,
            labels: i.labels.iter().map(|l| l.name.clone()).collect(),
        }).collect();

        Ok(ToolResponse {
            content: serde_json::to_value(&summary)?,
            estimated_tokens: (summary.len() * 20) as u32,
            next_step_hint: Some("Use peek_issue(id) to see details of specific issues".into()),
            has_more: Some(issues.len() >= filters.limit),
        })
    }
}

// ═══════════════════════════════════════════════════════════════════
// TIER 2: PEEK TOOLS
// ═══════════════════════════════════════════════════════════════════

pub struct PeekIssue;

impl TitTool for PeekIssue {
    fn name(&self) -> &'static str { "peek_issue" }
    fn tier(&self) -> ToolTier { ToolTier::Peek }
    fn description(&self) -> &'static str {
        "Get issue metadata WITHOUT body or comments. ~50 tokens. \
         Returns: id, title, state, author, labels, blocked_by (IDs), \
         has_body (bool), comment_count, linked_pr_count. \
         Use to decide if you need read_issue_body or read_issue_comments."
    }

    fn execute(&self, args: serde_json::Value) -> Result<ToolResponse, ToolError> {
        let issue_id: u64 = args["issue_id"].as_u64()
            .ok_or(ToolError::InvalidArg("issue_id required"))?;

        let issue = self.fetch_issue(issue_id)?;

        let peek = IssuePeek {
            id: issue.id,
            title: issue.title,
            state: issue.state,
            author: issue.author.login,
            created_at: issue.created_at,
            labels: issue.labels.iter().map(|l| l.name.clone()).collect(),
            blocked_by: extract_blocker_ids(&issue.body),
            has_body: !issue.body.trim().is_empty(),
            body_preview: truncate(&issue.body, 100), // Just first 100 chars
            comment_count: issue.comments,
            linked_pr_count: issue.linked_prs.len(),
        };

        let mut hint = String::new();
        if peek.has_body {
            hint.push_str("Body available via read_issue_body(). ");
        }
        if peek.comment_count > 0 {
            hint.push_str(&format!("{} comments via read_issue_comments(). ", peek.comment_count));
        }

        Ok(ToolResponse {
            content: serde_json::to_value(&peek)?,
            estimated_tokens: 50,
            next_step_hint: if hint.is_empty() { None } else { Some(hint) },
            has_more: None,
        })
    }
}

pub struct OutlineFile;

impl TitTool for OutlineFile {
    fn name(&self) -> &'static str { "outline_file" }
    fn tier(&self) -> ToolTier { ToolTier::Peek }
    fn description(&self) -> &'static str {
        "Get file structure using tree-sitter. Returns symbols (functions, \
         structs, etc.) with names, kinds, and line numbers — NOT code. \
         ~10 tokens per symbol. Use to identify which symbols to read_symbol()."
    }

    fn execute(&self, args: serde_json::Value) -> Result<ToolResponse, ToolError> {
        let path = args["path"].as_str()
            .ok_or(ToolError::InvalidArg("path required"))?;

        let outline = self.parse_with_treesitter(path)?;

        Ok(ToolResponse {
            content: serde_json::to_value(&outline)?,
            estimated_tokens: (outline.symbols.len() * 10 + 20) as u32,
            next_step_hint: Some(
                "Use read_symbol(path, symbol_name) to get specific symbol code".into()
            ),
            has_more: None,
        })
    }
}

// ═══════════════════════════════════════════════════════════════════
// TIER 3: FETCH TOOLS
// ═══════════════════════════════════════════════════════════════════

pub struct ReadSymbol;

impl TitTool for ReadSymbol {
    fn name(&self) -> &'static str { "read_symbol" }
    fn tier(&self) -> ToolTier { ToolTier::Fetch }
    fn description(&self) -> &'static str {
        "Get a specific symbol's code (function, struct, etc.). Much smaller \
         than reading full file. Prerequisite: call outline_file() first to \
         identify the symbol you need. ~50-200 tokens typical."
    }

    fn execute(&self, args: serde_json::Value) -> Result<ToolResponse, ToolError> {
        let path = args["path"].as_str()
            .ok_or(ToolError::InvalidArg("path required"))?;
        let symbol = args["symbol"].as_str()
            .ok_or(ToolError::InvalidArg("symbol required"))?;
        let context_lines = args.get("include_context_lines")
            .and_then(|v| v.as_u64())
            .unwrap_or(3) as usize;

        let symbol_content = self.extract_symbol(path, symbol, context_lines)?;
        let tokens = estimate_tokens(&symbol_content.code);

        Ok(ToolResponse {
            content: serde_json::to_value(&symbol_content)?,
            estimated_tokens: tokens,
            next_step_hint: None,
            has_more: None,
        })
    }
}

// ═══════════════════════════════════════════════════════════════════
// TIER 4: FULL TOOLS (Require Justification)
// ═══════════════════════════════════════════════════════════════════

pub struct ReadFileFull;

impl TitTool for ReadFileFull {
    fn name(&self) -> &'static str { "read_file_full" }
    fn tier(&self) -> ToolTier { ToolTier::Full }
    fn description(&self) -> &'static str {
        "LARGE RESPONSE. Read entire file content. Only use when: \
         (1) outline_file showed no clear symbol structure, or \
         (2) you need to understand full file flow, or \
         (3) file is config/data without parseable symbols. \
         REQUIRES 'reason' parameter explaining why tiers 1-3 are insufficient."
    }

    fn execute(&self, args: serde_json::Value) -> Result<ToolResponse, ToolError> {
        let path = args["path"].as_str()
            .ok_or(ToolError::InvalidArg("path required"))?;

        // Tier 4 tools REQUIRE justification
        let reason = args["reason"].as_str()
            .ok_or(ToolError::InvalidArg(
                "reason required: explain why outline_file + read_symbol are insufficient"
            ))?;

        if reason.len() < 20 {
            return Err(ToolError::InvalidArg(
                "reason must be substantive (20+ chars). Why do you need the full file?"
            ));
        }

        let content = std::fs::read_to_string(path)?;
        let tokens = estimate_tokens(&content);

        // Log the full-read for observability
        tracing::info!(
            path = path,
            reason = reason,
            tokens = tokens,
            "Tier 4 full file read"
        );

        Ok(ToolResponse {
            content: serde_json::json!({
                "path": path,
                "content": content,
                "line_count": content.lines().count(),
            }),
            estimated_tokens: tokens,
            next_step_hint: Some(
                "Consider summarizing what you learned. Raw content doesn't need to persist.".into()
            ),
            has_more: None,
        })
    }
}
```

---

## C. Skills as Focus Protocols

Skills teach the model **how to behave**, not provide data. They are behavioral training for maintaining context hygiene.

### Directory Structure

```
~/.config/tit/skills/
├── focus-protocol.skill.md       # Core context discipline
├── progressive-disclosure.skill.md  # Tier system training
├── summarize-discard.skill.md    # Context hygiene
├── task-isolation.skill.md       # Fresh context per task
└── provider-specific/
    ├── claude/
    │   └── tit-focus/SKILL.md    # Claude Code format
    └── gemini/
        └── tit-focus.md          # Gemini CLI format
```

### Core Skill: Focus Protocol

```markdown
---
name: tit-focus-protocol
version: 1.0.0
priority: 1000
auto_inject: false
triggers:
  - "tit"
  - "issue"
  - "pull request"
  - "code review"
  - "plan"
---

# TIT Focus Protocol

## Why This Matters

Your output quality degrades as context grows. This is not about cost — it's about
your ability to follow instructions, notice important details, and avoid hallucination.

| Context State | Your Behavior |
|---------------|---------------|
| Focused (<2k tokens of signal) | Precise, follows instructions |
| Moderate (2-8k tokens) | Some drift, still acceptable |
| Bloated (8k+ tokens) | Misses details, forgets instructions |
| Stuffed (32k+ tokens) | Hallucination, repetition, amnesia |

**Goal: Maximize signal-to-noise ratio, not token count.**

---

## The Four Rules

### Rule 1: Index → Peek → Fetch → (Full)

NEVER skip tiers. The progressive disclosure system exists to keep you focused.

CORRECT FLOW:
list_issues(state="open")           # What exists?
  → peek_issue(123)                 # Quick look at one
    → read_issue_body(123)          # Get body if needed
      → (rarely) get_issue_full()   # Only with justification

WRONG: Jumping straight to full
get_issue_full(123)                 # 2000 tokens for a simple question

### Rule 2: Outline Before Diving Into Code

NEVER read full files without understanding their structure first.

CORRECT FLOW:
outline_file("src/auth.rs")         # See symbols: validate_token, refresh_token, ...
  → read_symbol("src/auth.rs", "validate_token")  # Get just what you need

WRONG: Reading entire files
read_file_full("src/auth.rs")       # 500 lines when you needed 20

### Rule 3: Summarize Then Release

After fetching detailed content, extract insights and release the raw data.

CORRECT FLOW:
# Fetch
read_symbol("src/auth.rs", "validate_token")
  → [150 lines of code]

# Summarize (keep this)
"validate_token: uses unwrap() on L23 and L67, needs error handling"

# Release (don't keep raw code in context)
# The 150 lines can be re-fetched if needed

WRONG: Hoarding raw data
# Keeping all fetched code in context "just in case"
# This bloats context and degrades your performance

### Rule 4: One Task, Fresh Context

Each task starts with minimal context. Carry forward CONCLUSIONS, not CONTENT.

CORRECT: Task isolation
Task 1 → Conclusion: "auth.rs has error handling issues on L23, L67"
Task 2 starts with: above conclusion (20 tokens)

WRONG: Context accumulation
Task 1 → Fetched: full auth.rs, full db.rs, 15 issue comments
Task 2 starts with: all of the above still in context (5000+ tokens)

---

## Tool Tier Reference

| Tier | Tools | Typical Size | When to Use |
|------|-------|--------------|-------------|
| **INDEX** | `list_issues`, `list_files`, `list_branches` | ~20 tok/item | ALWAYS start here |
| **PEEK** | `peek_issue`, `outline_file`, `peek_pr` | ~50-100 tok | After index, before fetch |
| **FETCH** | `read_symbol`, `read_issue_body`, `read_comments` | ~50-500 tok | When peek shows you need details |
| **FULL** | `read_file_full`, `get_issue_full` | 500-5000+ tok | LAST RESORT. Justify why. |

---

## Quality Checklist

Before proceeding with any significant action, verify:

- [ ] Did I use INDEX tier first?
- [ ] Did I PEEK before fetching?
- [ ] Did I fetch ONLY what the current task requires?
- [ ] Did I SUMMARIZE what I learned (not just keep raw data)?
- [ ] Is my working context focused and relevant?
- [ ] Can I answer "why is each piece of context here?"

---

## Anti-Patterns to Avoid

### The Context Hoarder
"Let me fetch all files in src/ to understand the codebase"
"I'll get all issue comments in case they're relevant"
"Better to have it and not need it than need it and not have it"

Why it's bad: Attention dilution. You'll miss the important stuff.

### The Tier Skipper
get_issue_full(123)  — without calling peek_issue first
read_file_full(path) — without calling outline_file first

Why it's bad: You're guessing you need everything. You usually don't.

### The Raw Data Keeper
Keeping 500 lines of code in context after analyzing it
Retaining full issue bodies after extracting the key requirements

Why it's bad: Stale context. Your summary is more useful than raw data.

### The Context Inheritor
Starting Task 2 with all the raw data from Task 1
Accumulating fetched content across multiple tasks

Why it's bad: Context poisoning. Each task deserves fresh focus.
```

### Skill: Summarize-Discard Pattern

```markdown
---
name: tit-summarize-discard
version: 1.0.0
priority: 900
---

# The Summarize-Discard Pattern

## The Problem

When you fetch detailed content (code, issue bodies, comments), that content
consumes context space. If you keep it all, your context becomes noisy.

## The Solution

After fetching, immediately extract what matters and mentally "release" the rest.

## How It Works

### Step 1: Fetch with Intent

Know WHY you're fetching before you fetch.

Intent: "I need to know if validate_token has proper error handling"
Fetch: read_symbol("src/auth.rs", "validate_token")

### Step 2: Extract Key Insights

Don't just read — analyze and extract.

Reading the code...
- Line 23: unwrap() on user input — BUG
- Line 45: proper Result<> return — OK
- Line 67: expect() without message — BUG
- Lines 80-120: happy path handling — OK

### Step 3: Create Summary

Compress insights into a compact form.

Summary: "validate_token has 2 error handling bugs:
  - L23: unwrap() on user input
  - L67: expect() without context message
  Rest of function is fine."

### Step 4: Proceed with Summary

Your summary (50 tokens) replaces the raw code (500 tokens).

What stays in context: Your summary
What can be released: The 150 lines of raw code

If you need the code again, you can re-fetch. You now know exactly
which lines to look at.

## Examples

### Example 1: Issue Analysis

# Fetch
read_issue_body(123)
→ [Long description about authentication refactoring, security concerns,
   backwards compatibility requirements, timeline constraints...]

# Extract
- Core request: Refactor auth to use Result<> instead of panics
- Security: Must not expose tokens in error messages
- Compat: Must maintain existing function signatures
- Timeline: Needed for v2.0 release

# Summary (this replaces the body in your working context)
"Issue 123 requests auth refactoring: panic→Result, hide tokens in errors,
 keep signatures stable, needed for v2.0"

# The full body can be released — you have what you need

### Example 2: Code Review

# Fetch
read_pr_diff(42, file="src/auth.rs")
→ [200-line diff with many changes]

# Extract (as you read)
- Added: new validate_token function (looks good)
- Modified: refresh_token now takes Options (breaking change?)
- Removed: old deprecated auth_legacy function (good cleanup)
- Concern: No tests for the new validate_token

# Summary
"PR 42 auth.rs changes:
 - New validate_token (needs tests)
 - refresh_token signature changed (check callers)
 - Removed auth_legacy"

# The full diff can be released

## Why This Works

1. **Compression**: 500 tokens → 50 tokens with no information loss
2. **Relevance**: Summary contains only what matters for your task
3. **Clarity**: Forces you to actually understand what you read
4. **Reusability**: Summary is useful across multiple steps; raw data often isn't
```

---

## D. Provider Integration

### Claude Code Integration

Claude Code uses filesystem-based Skill discovery. TIT provides Skills in the expected format:

```
~/.config/tit/skills/claude/
└── tit-focus/
    └── SKILL.md       # Contains the focus protocol skill
```

The SKILL.md is the same content as `focus-protocol.skill.md` above, wrapped in Claude's expected format.

**Integration mechanism:**
- TIT generates Claude-compatible Skills from its skill definitions
- User symlinks or copies to their Claude Code skills directory
- Claude Code auto-discovers and applies when relevant

```bash
# Installation
tit skills install --provider claude

# This creates/updates:
# ~/.config/tit/skills/claude/tit-focus/SKILL.md
# And symlinks to Claude Code's skill directory if configured
```

### Gemini CLI Integration

Gemini CLI uses extensions with commands and optional MCP servers:

```yaml
# ~/.config/tit/extensions/gemini/tit-extension.yaml
name: tit
version: 1.0.0
description: "TIT integration for Gemini CLI"

commands:
  - name: tit-plan
    description: "Plan a feature from issues"
    run: "tit plan --issues $ISSUES"

  - name: tit-focus
    description: "Load TIT focus protocol guidance"
    run: "cat ~/.config/tit/skills/focus-protocol.skill.md"

# MCP server for structured tool access
mcp:
  command: "tit serve --mcp"
  # Exposes INDEX/PEEK/FETCH/FULL tools via MCP
  # But NOT resources — tools only!
```

**Key decision: MCP Tools only, no Resources.**

The MCP server exposes tools (model pulls) but NOT resources (server pushes). This is critical for maintaining the quality-first approach.

```rust
// src/mcp_server.rs

impl McpServer for TitMcpServer {
    /// We expose tools — model explicitly requests data
    fn list_tools(&self) -> Vec<ToolDefinition> {
        self.tools.iter().map(|t| t.to_mcp_definition()).collect()
    }

    /// We do NOT expose resources — no auto-injection
    fn list_resources(&self) -> Vec<ResourceDefinition> {
        // Intentionally empty or minimal static config only
        vec![
            ResourceDefinition {
                uri: "tit://config",
                name: "TIT Configuration",
                description: "Project config (tiny, static)",
                // Only ~50 tokens, truly static
            }
        ]
        // NO issue content, NO file content, NO diffs as resources
    }
}
```

---

## E. Task Isolation and Context Lifecycle

### The Task Boundary

Each task gets a fresh context. This prevents context accumulation across the work session.

```rust
// src/orchestrator/task_runner.rs

pub struct TaskExecution {
    /// The task being executed
    task: Task,

    /// Fresh context for this task only
    context: TaskContext,

    /// Conclusions from prior tasks (summaries, not raw data)
    prior_conclusions: Vec<Conclusion>,
}

impl TaskExecution {
    /// Build the initial context for a task — minimal and focused
    pub fn initial_prompt(&self) -> String {
        let mut prompt = String::new();

        // Section 1: The task itself (~100-200 tokens)
        prompt.push_str(&format!(
            "## Current Task\n\n{}\n\n",
            self.task.description
        ));

        // Section 2: Relevant prior conclusions (~20-50 tokens each)
        if !self.prior_conclusions.is_empty() {
            prompt.push_str("## What We Know\n\n");
            for conclusion in &self.prior_conclusions {
                prompt.push_str(&format!("- {}\n", conclusion.summary));
            }
            prompt.push_str("\n");
        }

        // Section 3: Available tools (reference only, ~50 tokens)
        prompt.push_str("## Available Tools\n\n");
        prompt.push_str("Use INDEX → PEEK → FETCH progression. See focus protocol.\n\n");

        // Total: ~200-400 tokens of focused, relevant context
        prompt
    }
}

/// A conclusion is a compressed insight from a completed task
#[derive(Debug, Clone)]
pub struct Conclusion {
    /// Which task generated this
    pub source_task: TaskId,

    /// Compressed insight (NOT raw data)
    /// e.g., "auth.rs has error handling bugs on L23, L67"
    pub summary: String,

    /// If someone needs to dig deeper, which tools to call
    pub drill_down_hints: Vec<String>,
}
```

### Context Lifecycle

```
┌─────────────────────────────────────────────────────────────────────┐
│                    CONTEXT LIFECYCLE                                │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │ TASK START                                                    │  │
│  │ Context: task description + prior conclusions only            │  │
│  │ Size: ~200-400 tokens                                        │  │
│  └──────────────────┬───────────────────────────────────────────┘  │
│                     │                                               │
│                     ▼                                               │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │ WORKING                                                       │  │
│  │ Model calls tools, context grows with responses               │  │
│  │ Model summarizes and releases as it goes                      │  │
│  │ Size: ~500-2000 tokens (fluctuating)                         │  │
│  └──────────────────┬───────────────────────────────────────────┘  │
│                     │                                               │
│                     ▼                                               │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │ TASK END                                                      │  │
│  │ Model produces conclusion (summary of findings)               │  │
│  │ Raw data discarded                                           │  │
│  │ Conclusion carries forward (~20-50 tokens)                   │  │
│  └──────────────────┬───────────────────────────────────────────┘  │
│                     │                                               │
│                     ▼                                               │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │ NEXT TASK START                                               │  │
│  │ Fresh context + accumulated conclusions                       │  │
│  │ Size: ~200-400 tokens + (n * ~30 tokens per conclusion)      │  │
│  └──────────────────────────────────────────────────────────────┘  │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## F. Observability: The TUI Skill Inspector

The TUI should show what's happening with context to build trust and enable debugging.

```
┌─────────────────────────────────────────────────────────────────────┐
│ CONTEXT HEALTH                                         [F3]        │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Signal-to-Noise: ████████████░░░░ 78%  (Good)                     │
│  Estimated Tokens: 1,247 / 8,000 budget                            │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ CONTEXT COMPOSITION                                         │   │
│  │                                                             │   │
│  │  Task Description  ███████░░░░░░░░░░░░░░░  180 tok (14%)   │   │
│  │  Prior Conclusions ████░░░░░░░░░░░░░░░░░░   95 tok  (8%)   │   │
│  │  Tool Responses    ████████████░░░░░░░░░░  620 tok (50%)   │   │
│  │  Model Reasoning   ███████░░░░░░░░░░░░░░░  352 tok (28%)   │   │
│  │                                                             │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
├─────────────────────────────────────────────────────────────────────┤
│ RECENT TOOL CALLS                                                  │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  [14:23:01] INDEX  list_issues(state="open")                       │
│             └─► 12 issues, 240 tokens                              │
│                                                                     │
│  [14:23:03] PEEK   peek_issue(123)                                 │
│             └─► metadata, 48 tokens                                │
│                                                                     │
│  [14:23:05] FETCH  read_issue_body(123)                            │
│             └─► body, 156 tokens                                   │
│             └─► Hint: Summarize findings before next fetch         │
│                                                                     │
│  [14:23:08] PEEK   outline_file("src/auth.rs")                     │
│             └─► 8 symbols, 87 tokens                               │
│                                                                     │
│  [14:23:10] FETCH  read_symbol("src/auth.rs", "validate_token")    │
│             └─► function, 89 tokens                                │
│                                                                     │
├─────────────────────────────────────────────────────────────────────┤
│ WARNINGS                                                           │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  * No summaries generated in last 3 fetches (consider summarizing) │
│  * Context at 78% signal — still healthy                           │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## G. Implementation Tasks

### Phase 1: Core Tool System

```
[TASK-SKILL-001] Define capabilities.yaml schema with tier annotations
- Description: Create YAML schema for tool definitions with tiers
- Inputs: Tier system design
- Outputs: capabilities.yaml, schema validation
- Acceptance: All tools have tier, description, typical_response_size
- Dependencies: []

[TASK-SKILL-002] Implement ToolTier enum and TitTool trait
- Description: Core trait for all TIT tools
- Inputs: Tier design
- Outputs: src/tools/mod.rs
- Acceptance: Trait is object-safe, supports justification requirement
- Dependencies: [TASK-SKILL-001]

[TASK-SKILL-003] Implement INDEX tier tools
- Description: list_issues, list_files, list_branches
- Inputs: TitTool trait
- Outputs: INDEX tier implementations
- Acceptance: Returns minimal data, includes next_step_hint
- Dependencies: [TASK-SKILL-002]

[TASK-SKILL-004] Implement PEEK tier tools
- Description: peek_issue, outline_file, peek_pr
- Inputs: TitTool trait, tree-sitter integration
- Outputs: PEEK tier implementations
- Acceptance: Returns metadata only, ~50-100 tokens typical
- Dependencies: [TASK-SKILL-002]

[TASK-SKILL-005] Implement FETCH tier tools
- Description: read_symbol, read_issue_body, read_comments
- Inputs: TitTool trait
- Outputs: FETCH tier implementations
- Acceptance: Returns specific content, prerequisite hints
- Dependencies: [TASK-SKILL-002]

[TASK-SKILL-006] Implement FULL tier tools with justification
- Description: read_file_full, get_issue_full
- Inputs: TitTool trait
- Outputs: FULL tier implementations
- Acceptance: Requires reason parameter, validates justification length
- Dependencies: [TASK-SKILL-002]

[TASK-SKILL-007] Add estimated_tokens and next_step_hint to all responses
- Description: Enhance ToolResponse with observability fields
- Inputs: All tool implementations
- Outputs: Enhanced responses
- Acceptance: All tools return token estimates and hints
- Dependencies: [TASK-SKILL-003 through TASK-SKILL-006]
```

### Phase 2: Skills Content

```
[TASK-SKILL-010] Write focus-protocol.skill.md
- Description: Core focus protocol skill content
- Inputs: Tier system design
- Outputs: focus-protocol.skill.md
- Acceptance: Covers all four rules, includes anti-patterns
- Dependencies: []

[TASK-SKILL-011] Write progressive-disclosure.skill.md
- Description: Tier progression training
- Inputs: Tier system design
- Outputs: progressive-disclosure.skill.md
- Acceptance: Clear examples of correct tier usage
- Dependencies: []

[TASK-SKILL-012] Write summarize-discard.skill.md
- Description: Context hygiene pattern
- Inputs: Context lifecycle design
- Outputs: summarize-discard.skill.md
- Acceptance: Step-by-step with examples
- Dependencies: []

[TASK-SKILL-013] Write task-isolation.skill.md
- Description: Fresh context per task training
- Inputs: Task isolation design
- Outputs: task-isolation.skill.md
- Acceptance: Clear boundary rules
- Dependencies: []

[TASK-SKILL-014] Generate Claude Code format Skills
- Description: Transform skills to Claude format
- Inputs: All skill files
- Outputs: claude/tit-focus/SKILL.md
- Acceptance: Claude auto-discovers skills
- Dependencies: [TASK-SKILL-010 through TASK-SKILL-013]

[TASK-SKILL-015] Generate Gemini CLI format
- Description: Transform skills to Gemini format
- Inputs: All skill files
- Outputs: gemini/tit-extension.yaml
- Acceptance: Gemini extension works
- Dependencies: [TASK-SKILL-010 through TASK-SKILL-013]
```

### Phase 3: MCP Server (Tools Only)

```
[TASK-SKILL-020] Implement MCP server scaffolding
- Description: Basic MCP server structure
- Inputs: MCP protocol spec
- Outputs: src/mcp_server.rs
- Acceptance: Server starts and responds to discovery
- Dependencies: []

[TASK-SKILL-021] Register all TIT tools as MCP tools
- Description: Expose INDEX/PEEK/FETCH/FULL tools via MCP
- Inputs: All tool implementations
- Outputs: MCP tool registrations
- Acceptance: All tools callable via MCP
- Dependencies: [TASK-SKILL-007, TASK-SKILL-020]

[TASK-SKILL-022] Explicitly NOT implement MCP resources
- Description: Ensure no variable-size resources exposed
- Inputs: MCP server
- Outputs: Empty/minimal resource list
- Acceptance: Only static config resource (<100 tokens)
- Dependencies: [TASK-SKILL-020]

[TASK-SKILL-023] Add tool call logging for observability
- Description: Log all tool calls with tier and token counts
- Inputs: MCP server
- Outputs: Tracing spans for tool calls
- Acceptance: TUI can display tool call history
- Dependencies: [TASK-SKILL-021]
```

### Phase 4: Task Isolation

```
[TASK-SKILL-030] Implement TaskExecution with fresh context model
- Description: Task execution struct with minimal initial context
- Inputs: Task isolation design
- Outputs: src/orchestrator/task_runner.rs
- Acceptance: Initial prompt <500 tokens
- Dependencies: []

[TASK-SKILL-031] Implement Conclusion type for task handoff
- Description: Compressed insight type
- Inputs: Task isolation design
- Outputs: Conclusion struct
- Acceptance: Summaries only, no raw data
- Dependencies: [TASK-SKILL-030]

[TASK-SKILL-032] Build context lifecycle management
- Description: Track context growth during task
- Inputs: TaskExecution
- Outputs: Context tracking
- Acceptance: Can report context size at any point
- Dependencies: [TASK-SKILL-030]

[TASK-SKILL-033] Add context reset between tasks
- Description: Clear raw data, keep conclusions
- Inputs: Context lifecycle
- Outputs: Reset logic
- Acceptance: Next task starts fresh
- Dependencies: [TASK-SKILL-031, TASK-SKILL-032]
```

### Phase 5: TUI Observability

```
[TASK-SKILL-040] Add Context Health panel to TUI
- Description: Signal-to-noise ratio, token breakdown
- Inputs: Context tracking
- Outputs: TUI panel component
- Acceptance: Shows composition breakdown
- Dependencies: [TASK-SKILL-032]

[TASK-SKILL-041] Add Tool Call log with tier indicators
- Description: Recent tool calls with tiers and tokens
- Inputs: Tool call logging
- Outputs: TUI panel component
- Acceptance: Shows INDEX/PEEK/FETCH/FULL indicators
- Dependencies: [TASK-SKILL-023]

[TASK-SKILL-042] Add warnings for context hygiene issues
- Description: Detect and warn about anti-patterns
- Inputs: Context tracking, tool call history
- Outputs: Warning display
- Acceptance: Warns on no summaries, tier skipping
- Dependencies: [TASK-SKILL-040, TASK-SKILL-041]

[TASK-SKILL-043] Implement signal-to-noise estimation
- Description: Estimate useful vs noise content ratio
- Inputs: Context composition
- Outputs: SNR percentage
- Acceptance: Reasonable estimate based on source type
- Dependencies: [TASK-SKILL-040]
```

### Phase 6: CLI Commands

```
[TASK-SKILL-050] tit skills list
- Description: Show available skills
- Inputs: Skills directory
- Outputs: CLI command
- Acceptance: Lists all skills with descriptions
- Dependencies: [TASK-SKILL-010 through TASK-SKILL-013]

[TASK-SKILL-051] tit skills install --provider <claude|gemini>
- Description: Install skills for specific provider
- Inputs: Skills and provider format
- Outputs: CLI command
- Acceptance: Creates/symlinks provider-specific files
- Dependencies: [TASK-SKILL-014, TASK-SKILL-015]

[TASK-SKILL-052] tit tools list
- Description: Show available tools with tiers
- Inputs: Tool registry
- Outputs: CLI command
- Acceptance: Shows all tools grouped by tier
- Dependencies: [TASK-SKILL-007]

[TASK-SKILL-053] tit serve --mcp
- Description: Start MCP server
- Inputs: MCP server implementation
- Outputs: CLI command
- Acceptance: Server starts and accepts connections
- Dependencies: [TASK-SKILL-021]
```

---

## H. Testing Strategy

### Tool Tier Tests

```rust
#[test]
fn test_tier_progression_is_enforced() {
    // Verify that FULL tier tools require justification
    let tool = ReadFileFull;
    let result = tool.execute(json!({"path": "test.rs"}));
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("reason required"));
}

#[test]
fn test_tool_responses_include_token_estimates() {
    let tool = PeekIssue;
    let result = tool.execute(json!({"issue_id": 123})).unwrap();
    assert!(result.estimated_tokens > 0);
    assert!(result.estimated_tokens < 200); // PEEK tier should be small
}

#[test]
fn test_next_step_hints_guide_progressive_disclosure() {
    let tool = ListIssues;
    let result = tool.execute(json!({"state": "open"})).unwrap();
    assert!(result.next_step_hint.unwrap().contains("peek_issue"));
}

#[test]
fn test_full_tier_validates_reason_length() {
    let tool = ReadFileFull;

    // Too short reason should fail
    let result = tool.execute(json!({
        "path": "test.rs",
        "reason": "just need it"  // < 20 chars
    }));
    assert!(result.is_err());

    // Substantive reason should work
    let result = tool.execute(json!({
        "path": "test.rs",
        "reason": "Need to understand full control flow for refactoring"
    }));
    assert!(result.is_ok());
}
```

### Skill Content Tests

```rust
#[test]
fn test_skill_files_are_valid_markdown() {
    for skill_path in glob("skills/*.skill.md").unwrap() {
        let content = fs::read_to_string(skill_path).unwrap();
        // Verify frontmatter
        assert!(content.starts_with("---"));
        // Verify required sections
        assert!(content.contains("## ") || content.contains("# "));
    }
}

#[test]
fn test_skill_frontmatter_is_valid() {
    for skill_path in glob("skills/*.skill.md").unwrap() {
        let content = fs::read_to_string(skill_path).unwrap();
        let frontmatter = extract_frontmatter(&content).unwrap();

        // Required fields
        assert!(frontmatter.contains_key("name"));
        assert!(frontmatter.contains_key("version"));
    }
}

#[test]
fn test_generated_claude_skills_match_source() {
    let source = load_skill("focus-protocol.skill.md");
    let generated = generate_claude_skill(&source);
    insta::assert_snapshot!(generated);
}
```

### Context Lifecycle Tests

```rust
#[test]
fn test_task_starts_with_minimal_context() {
    let task = Task::new("Check issue 123");
    let execution = TaskExecution::new(task, vec![]);
    let prompt = execution.initial_prompt();

    let tokens = estimate_tokens(&prompt);
    assert!(tokens < 500, "Initial context should be minimal");
}

#[test]
fn test_conclusions_carry_forward_not_raw_data() {
    let conclusion = Conclusion {
        source_task: TaskId::new(),
        summary: "auth.rs has bugs on L23, L67".into(),
        drill_down_hints: vec!["read_symbol(auth.rs, validate_token)".into()],
    };

    let tokens = estimate_tokens(&conclusion.summary);
    assert!(tokens < 50, "Conclusions should be compressed");
}

#[test]
fn test_context_reset_between_tasks() {
    let mut lifecycle = ContextLifecycle::new();

    // Simulate task 1 accumulating context
    lifecycle.add_tool_response("list_issues", 500);
    lifecycle.add_tool_response("read_file_full", 2000);
    assert!(lifecycle.current_tokens() > 2000);

    // Add conclusion and reset
    lifecycle.add_conclusion(Conclusion {
        source_task: TaskId::new(),
        summary: "Found 3 issues".into(),
        drill_down_hints: vec![],
    });
    lifecycle.reset_for_next_task();

    // Should only have conclusion
    assert!(lifecycle.current_tokens() < 100);
}
```

### MCP Server Tests

```rust
#[tokio::test]
async fn test_mcp_exposes_tools_not_resources() {
    let server = TitMcpServer::new();

    let tools = server.list_tools();
    assert!(!tools.is_empty());

    let resources = server.list_resources();
    // Should be empty or only contain tiny static config
    assert!(resources.len() <= 1);
    if !resources.is_empty() {
        assert!(resources[0].uri == "tit://config");
    }
}

#[tokio::test]
async fn test_mcp_tool_calls_are_logged() {
    let server = TitMcpServer::new();
    let log_rx = server.subscribe_to_logs();

    server.call_tool("list_issues", json!({"state": "open"})).await.unwrap();

    let log_entry = log_rx.recv().await.unwrap();
    assert_eq!(log_entry.tool_name, "list_issues");
    assert_eq!(log_entry.tier, ToolTier::Index);
    assert!(log_entry.estimated_tokens > 0);
}
```

---

## I. Summary

### The Quality-First Principles

1. **Tools over Resources**: Model pulls data; server never pushes
2. **Tier Progression**: INDEX → PEEK → FETCH → FULL (with justification)
3. **Summarize-Discard**: Extract insights, release raw data
4. **Task Isolation**: Fresh context per task, conclusions carry forward
5. **Skills as Training**: Teach behavior, don't inject data

### What We Explicitly Avoid

- MCP Resources for variable-size content
- Auto-injection of context
- Full-content tools without justification
- Context accumulation across tasks
- Keeping raw data when summaries suffice

### Expected Outcomes

| Metric | Without This Design | With This Design |
|--------|---------------------|------------------|
| Typical working context | 10,000+ tokens | 1,000-2,000 tokens |
| Signal-to-noise ratio | ~20% | ~80% |
| Instruction following | Degrades over session | Stable |
| Output quality | Variable, declining | Consistent, high |
| Latency per interaction | Slower (more input) | Faster (less input) |

### New Crate: tit-skills

This module introduces a new crate to the workspace:

```toml
# Add to workspace members
[workspace]
members = [
    # ... existing crates ...
    "crates/tit-skills",
]

# New crate dependencies
[workspace.dependencies]
# For MCP server
jsonrpc-core = "18.0"
tower = "0.4"
```

The `tit-skills` crate contains:
- Tool tier system and TitTool trait
- All tiered tool implementations
- Skill file parsing and generation
- MCP server implementation
- Context lifecycle management
