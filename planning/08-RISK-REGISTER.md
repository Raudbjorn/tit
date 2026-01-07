# Risk Register

## Overview

This document tracks identified risks, their potential impact, likelihood, and mitigation strategies for the TIT project.

## Risk Matrix

```
Impact →
  │ Critical │  R-003    │  R-001    │  R-008    │
  │          │           │  R-007    │           │
  │──────────┼───────────┼───────────┼───────────│
  │ High     │  R-005    │  R-002    │  R-009    │
  │          │  R-012    │  R-006    │           │
  │──────────┼───────────┼───────────┼───────────│
  │ Medium   │  R-010    │  R-004    │  R-011    │
  │          │           │  R-013    │           │
  │──────────┼───────────┼───────────┼───────────│
  │ Low      │           │           │  R-014    │
  │          │           │           │           │
  └──────────┴───────────┴───────────┴───────────┘
             Unlikely     Possible    Likely
                                    Likelihood →
```

## Risk Categories

- **T**: Technical
- **O**: Operational
- **E**: External
- **P**: Process

---

## Active Risks

### R-001: AI CLI Tool Breaking Changes

| Attribute | Value |
|-----------|-------|
| **ID** | R-001 |
| **Category** | External (E) |
| **Status** | Active |
| **Phase** | All |
| **Likelihood** | Possible |
| **Impact** | Critical |
| **Risk Score** | High |

**Description:**
Claude Code, Gemini CLI, or other AI tools may change their CLI interface, output format, or behavior without warning, breaking TIT's integration.

**Potential Impact:**
- Task execution fails completely
- Output parsing breaks, losing results
- Users unable to use the tool until fixed

**Mitigation Strategies:**
1. **Agent trait abstraction** - All AI tools accessed through a common trait
2. **Version pinning** - Document and recommend specific CLI versions
3. **Output parsing resilience** - Handle unknown output gracefully
4. **Fallback chain** - If one agent fails, try alternatives
5. **Health checks** - Detect broken integrations early

**Contingency Plan:**
- Maintain compatibility matrix
- Rapid patch release process for breaking changes
- Community channel for reporting integration issues

**Owner:** Core maintainer

---

### R-002: GitHub API Rate Limit Exhaustion

| Attribute | Value |
|-----------|-------|
| **ID** | R-002 |
| **Category** | External (E) |
| **Status** | Active |
| **Phase** | 3+ |
| **Likelihood** | Possible |
| **Impact** | High |
| **Risk Score** | Medium-High |

**Description:**
Heavy usage could exhaust GitHub API rate limits (5000/hour for authenticated, 60/hour unauthenticated), blocking sync operations.

**Potential Impact:**
- Sync operations fail mid-process
- Users blocked from GitHub integration
- Incomplete data in local cache

**Mitigation Strategies:**
1. **ETag caching** - Conditional requests don't count against limits
2. **Rate limiting** - governor crate for proactive limiting
3. **Batch operations** - GraphQL for complex queries
4. **Offline mode** - Work from local cache when rate limited
5. **Usage tracking** - Show remaining quota to users

**Contingency Plan:**
- Graceful degradation to offline mode
- Queue operations for later execution
- User notification of rate limit status

**Owner:** GitHub integration module owner

---

### R-003: Infinite Resolution Loop

| Attribute | Value |
|-----------|-------|
| **ID** | R-003 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 2+ |
| **Likelihood** | Unlikely |
| **Impact** | Critical |
| **Risk Score** | Medium |

**Description:**
Conflict resolution could enter an infinite loop where each resolution attempt creates new conflicts, consuming tokens and never completing.

**Potential Impact:**
- Excessive token consumption (cost)
- User frustration
- System appears hung
- Repository left in inconsistent state

**Mitigation Strategies:**
1. **Max-turns limit** - Hard cap per conflict (default: 7)
2. **Global turn limit** - Cap across all conflicts per execution (default: 15)
3. **Cooldown period** - Minimum time between attempts
4. **Checkpoint system** - Restore to known-good state
5. **Escalation** - Auto-escalate to human after threshold

**Contingency Plan:**
- Automatic rollback on max-turns exceeded
- User notification with conflict details
- Manual resolution guidance

**Owner:** Conflict resolver module owner

---

### R-004: Token Budget Overrun

| Attribute | Value |
|-----------|-------|
| **ID** | R-004 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 1+ |
| **Likelihood** | Possible |
| **Impact** | Medium |
| **Risk Score** | Medium |

**Description:**
Context assembly might exceed token limits due to inaccurate estimation, causing agent failures or truncated context.

**Potential Impact:**
- Agent receives truncated context
- Missing critical information
- Poor quality outputs
- Wasted tokens on failed attempts

**Mitigation Strategies:**
1. **Conservative estimation** - Use higher estimates (4 chars/token)
2. **Reserved buffer** - Keep 10% of budget reserved
3. **Priority-based trimming** - Low priority sections trimmed first
4. **Token count verification** - Check after assembly
5. **Iterative refinement** - Improve estimator over time

**Contingency Plan:**
- Truncate with warning to user
- Re-attempt with smaller context
- Log for estimation improvement

**Owner:** Context manager module owner

---

### R-005: Data Loss from Crash

| Attribute | Value |
|-----------|-------|
| **ID** | R-005 |
| **Category** | Operational (O) |
| **Status** | Active |
| **Phase** | 1+ |
| **Likelihood** | Unlikely |
| **Impact** | High |
| **Risk Score** | Medium |

**Description:**
System crash during execution could lose in-progress work, execution results, or corrupt the local cache.

**Potential Impact:**
- Lost execution results
- Corrupted database
- Inconsistent state
- User must redo work

**Mitigation Strategies:**
1. **WAL mode SQLite** - Crash-resistant database
2. **Atomic transactions** - All-or-nothing writes
3. **Checkpoint system** - Regular state snapshots
4. **Graceful shutdown** - Handle signals properly
5. **Recovery on startup** - Detect and repair issues

**Contingency Plan:**
- Database integrity check on startup
- Vacuum and repair procedures
- Backup recommendations in docs

**Owner:** Cache module owner

---

### R-006: Secret Leakage to AI

| Attribute | Value |
|-----------|-------|
| **ID** | R-006 |
| **Category** | Security (T) |
| **Status** | Active |
| **Phase** | 1+ |
| **Likelihood** | Possible |
| **Impact** | High |
| **Risk Score** | Medium-High |

**Description:**
Sensitive data (API keys, passwords, tokens) in code files could be sent to AI agents, potentially exposing them.

**Potential Impact:**
- Credential exposure
- Security breach
- Compliance violations
- User trust damage

**Mitigation Strategies:**
1. **Secret scanning** - Regex patterns for common secrets
2. **Redaction** - Replace secrets with placeholders
3. **.gitignore respect** - Skip ignored files
4. **Configurable patterns** - User-defined secret patterns
5. **Warning system** - Alert users when secrets detected

**Contingency Plan:**
- Block execution if secrets detected
- Require explicit override with warning
- Log secret detection events

**Owner:** Context manager module owner

---

### R-007: Dependency Cycle in Task Graph

| Attribute | Value |
|-----------|-------|
| **ID** | R-007 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 2+ |
| **Likelihood** | Possible |
| **Impact** | Critical |
| **Risk Score** | Medium-High |

**Description:**
User or AI-generated task dependencies could form cycles, making the task graph unexecutable.

**Potential Impact:**
- Deadlock in scheduler
- No tasks can execute
- System appears frozen

**Mitigation Strategies:**
1. **Cycle detection** - Check on dependency add
2. **Reject cyclic deps** - Don't allow cycle creation
3. **Visualization** - Show dependency graph to user
4. **Auto-break cycles** - Heuristic cycle breaking
5. **Transitive reduction** - Simplify redundant edges

**Contingency Plan:**
- Report cycle details to user
- Suggest which dependency to remove
- Manual override option

**Owner:** Scheduler module owner

---

### R-008: Performance Degradation at Scale

| Attribute | Value |
|-----------|-------|
| **ID** | R-008 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 3+ |
| **Likelihood** | Likely |
| **Impact** | Critical |
| **Risk Score** | High |

**Description:**
Performance may degrade with large repositories (>10k files), many issues (>1000), or long execution history.

**Potential Impact:**
- Slow startup (>5s)
- High memory usage (>500MB)
- Sluggish UI responsiveness
- Database query timeouts

**Mitigation Strategies:**
1. **Lazy loading** - Load data on demand
2. **Pagination** - Limit result set sizes
3. **Indexing** - Database indexes on query columns
4. **Caching** - In-memory caches for hot data
5. **Archival** - Move old data to archive tables
6. **Benchmarks** - Automated performance regression tests

**Contingency Plan:**
- Performance mode settings
- Manual cleanup commands
- Database vacuum/optimize

**Owner:** All module owners

---

### R-009: Agent Output Parsing Failure

| Attribute | Value |
|-----------|-------|
| **ID** | R-009 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 1+ |
| **Likelihood** | Likely |
| **Impact** | High |
| **Risk Score** | Medium-High |

**Description:**
AI agent outputs may not follow expected formats, making it impossible to extract file changes, summaries, or status.

**Potential Impact:**
- Unable to determine execution success
- Missing file modification records
- Incomplete execution logs
- User confusion about what happened

**Mitigation Strategies:**
1. **Multiple parsers** - Try different parsing strategies
2. **Git diff fallback** - Use git to find changes
3. **Exit code reliance** - At minimum use exit code
4. **Structured prompts** - Request specific output format
5. **Fuzzy matching** - Tolerant parsing logic

**Contingency Plan:**
- Mark execution as "unverified success/failure"
- Show raw output to user
- Manual verification option

**Owner:** AI router module owner

---

### R-010: Cross-Platform Compatibility

| Attribute | Value |
|-----------|-------|
| **ID** | R-010 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 4 |
| **Likelihood** | Unlikely |
| **Impact** | Medium |
| **Risk Score** | Low-Medium |

**Description:**
TIT may not work correctly on all target platforms (Linux, macOS, Windows) due to path handling, terminal differences, or dependency issues.

**Potential Impact:**
- Users on certain platforms can't use TIT
- Inconsistent behavior across platforms
- Support burden

**Mitigation Strategies:**
1. **CI matrix** - Test on all platforms
2. **Path handling** - Use std::path everywhere
3. **Platform abstractions** - Abstract OS-specific code
4. **WSL support** - Test Windows Subsystem for Linux
5. **Documentation** - Platform-specific notes

**Contingency Plan:**
- Document known issues per platform
- Platform-specific build variants
- Community testing program

**Owner:** Distribution/release owner

---

### R-011: User Configuration Errors

| Attribute | Value |
|-----------|-------|
| **ID** | R-011 |
| **Category** | Operational (O) |
| **Status** | Active |
| **Phase** | All |
| **Likelihood** | Likely |
| **Impact** | Medium |
| **Risk Score** | Medium |

**Description:**
Users may misconfigure TIT, leading to unexpected behavior, failures, or security issues.

**Potential Impact:**
- Tool doesn't work as expected
- Security misconfigurations
- User frustration
- Support requests

**Mitigation Strategies:**
1. **Validation** - Validate all config on load
2. **Defaults** - Sensible defaults for all options
3. **Documentation** - Clear config reference
4. **Examples** - Example configurations
5. **Doctor command** - `tit doctor` to check config

**Contingency Plan:**
- Helpful error messages
- Config migration tools
- Community support channel

**Owner:** Configuration module owner

---

### R-012: Concurrent Modification Conflicts

| Attribute | Value |
|-----------|-------|
| **ID** | R-012 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 2+ |
| **Likelihood** | Unlikely |
| **Impact** | High |
| **Risk Score** | Medium |

**Description:**
Multiple concurrent agent executions could modify the same files, causing conflicts not detected by git merge.

**Potential Impact:**
- Silent data loss
- Corrupted code
- Test failures
- Hard to diagnose issues

**Mitigation Strategies:**
1. **File locking** - Track files under modification
2. **Execution isolation** - Separate working directories
3. **Sequential for overlaps** - Don't run in parallel if same files
4. **Pre-execution check** - Verify no pending changes
5. **Post-execution validation** - Check for unexpected changes

**Contingency Plan:**
- Rollback to checkpoint
- Report file conflict details
- Force sequential mode

**Owner:** Orchestrator module owner

---

### R-013: TOON Format Incompatibility

| Attribute | Value |
|-----------|-------|
| **ID** | R-013 |
| **Category** | Technical (T) |
| **Status** | Active |
| **Phase** | 2+ |
| **Likelihood** | Possible |
| **Impact** | Medium |
| **Risk Score** | Medium |

**Description:**
TOON format specification may change, or AI models may not understand TOON-encoded context as well as JSON.

**Potential Impact:**
- Context misinterpretation by AI
- Lower quality outputs
- Need to fall back to JSON

**Mitigation Strategies:**
1. **Format toggle** - Allow JSON fallback in config
2. **Version pinning** - Use specific TOON version
3. **Testing** - Compare AI outputs with both formats
4. **Hybrid approach** - TOON for storage, JSON for AI
5. **Monitoring** - Track output quality metrics

**Contingency Plan:**
- Global config to disable TOON
- Per-agent format selection
- A/B testing infrastructure

**Owner:** Context manager module owner

---

### R-014: Community Adoption Failure

| Attribute | Value |
|-----------|-------|
| **ID** | R-014 |
| **Category** | External (E) |
| **Status** | Active |
| **Phase** | Post-release |
| **Likelihood** | Likely |
| **Impact** | Low |
| **Risk Score** | Low |

**Description:**
TIT may not gain community adoption, limiting feedback, contributions, and long-term viability.

**Potential Impact:**
- Limited feedback for improvement
- No community contributions
- Maintainer burnout
- Project abandonment

**Mitigation Strategies:**
1. **Documentation** - Excellent docs and examples
2. **Demo videos** - Show value proposition
3. **Blog posts** - Technical deep dives
4. **Community engagement** - Discord/discussions
5. **Contributor guide** - Easy onboarding

**Contingency Plan:**
- Focus on personal use case
- Reduce scope if needed
- Seek corporate sponsorship

**Owner:** Project maintainer

---

## Risk Tracking

### New Risks Template

```markdown
### R-XXX: [Risk Title]

| Attribute | Value |
|-----------|-------|
| **ID** | R-XXX |
| **Category** | [T/O/E/P] |
| **Status** | [Active/Mitigated/Closed] |
| **Phase** | [Phase number] |
| **Likelihood** | [Unlikely/Possible/Likely] |
| **Impact** | [Low/Medium/High/Critical] |
| **Risk Score** | [Low/Medium/High] |

**Description:**
[Clear description of the risk]

**Potential Impact:**
- [Impact 1]
- [Impact 2]

**Mitigation Strategies:**
1. [Strategy 1]
2. [Strategy 2]

**Contingency Plan:**
- [Fallback action]

**Owner:** [Responsible party]
```

### Review Schedule

| Review Type | Frequency | Participants |
|-------------|-----------|--------------|
| Risk triage | Weekly | Core team |
| Full review | Per phase | All stakeholders |
| Post-incident | After issues | Core team |

### Risk Status Definitions

| Status | Meaning |
|--------|---------|
| Active | Risk is present and being monitored |
| Mitigated | Controls in place, risk reduced |
| Triggered | Risk has occurred, contingency active |
| Closed | Risk no longer applicable |
