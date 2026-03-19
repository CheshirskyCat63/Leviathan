# LEVIATHAN_CANONICAL_CHANGE_CONTROL

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Technical Leads

---

## Purpose

Define the change control process for Leviathan canonical specifications. Changes to canonical documents have far-reaching implications and must be controlled, documented, and communicated.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_IMPLEMENTATION_RED_LINES.md](LEVIATHAN_IMPLEMENTATION_RED_LINES.md)

---

## Scope

### In Scope

- Change classification
- Change approval process
- Change documentation requirements
- Change review checklist
- Breaking change handling
- Document versioning

### Out of Scope

- Code change process (see contributing guidelines)
- Release process (see release documentation)
- Incident response (see operations documentation)

---

## Document Hierarchy

### Level Definitions

| Level | Documents | Authority |
|-------|-----------|-----------|
| 1 | CANONICAL_SOURCE_OF_TRUTH | Supreme authority |
| 2 | Canonical specs (this folder) | Authoritative for domain |
| 3 | Implementation docs | Informative, follows Level 2 |
| 4 | Specs, tests | Detailed, follows Level 3 |

### Dependency Rule

Documents at Level N cannot contradict documents at Level N-1.

```
Level 1: CANONICAL_SOURCE_OF_TRUTH
         ↓
Level 2: VOCABULARY_FREEZE, LAYER_RESPONSIBILITY_MATRIX, etc.
         ↓
Level 3: ARCHITECTURE_DEEP, APP_EXECUTION_DESIGN, etc.
         ↓
Level 4: docs/specs/*, docs/tests/*
```

---

## Change Classification

### Class A: Breaking Changes

**Definition:** Changes that invalidate existing implementations.

**Examples:**
- Changing canonical startup phases
- Modifying canonical token set
- Changing memory budget limits
- Modifying canonical verbs
- Changing layer responsibilities

**Approval Required:**
- Technical Lead
- Architecture Review Board
- All affected team leads

**Documentation Required:**
- Change rationale
- Impact analysis
- Migration guide
- Deprecation timeline

---

### Class B: Additive Changes

**Definition:** Changes that add new capabilities without breaking existing ones.

**Examples:**
- Adding new canonical verb
- Adding new app
- Adding new capability category
- Adding new exit code

**Approval Required:**
- Technical Lead
- Domain owner (if applicable)

**Documentation Required:**
- Change rationale
- Usage documentation
- Test coverage

---

### Class C: Clarification Changes

**Definition:** Changes that clarify existing specification without changing semantics.

**Examples:**
- Fixing typos
- Adding examples
- Improving documentation clarity
- Adding cross-references

**Approval Required:**
- Document owner
- One reviewer

**Documentation Required:**
- Change description

---

### Class D: Administrative Changes

**Definition:** Changes to metadata, formatting, or organization.

**Examples:**
- Updating version numbers
- Reorganizing sections
- Updating document status

**Approval Required:**
- Document owner

**Documentation Required:**
- Change log entry

---

## Change Process

### Step 1: Change Proposal

**Template:**

```markdown
## Change Proposal

**Document:** [Document name]
**Class:** [A/B/C/D]
**Proposer:** [Name]
**Date:** [Date]

### Summary
[One paragraph summary]

### Rationale
[Why this change is needed]

### Impact Analysis
[What systems/code/documents are affected]

### Migration Plan (Class A only)
[How existing implementations migrate]

### Documentation Changes
[List of documents to update]
```

---

### Step 2: Impact Assessment

**Checklist:**

| Check | Description |
|-------|-------------|
| Level 1 conflict | Does change conflict with CANONICAL_SOURCE_OF_TRUTH? |
| Level 2 conflicts | Does change conflict with other canonical docs? |
| Implementation impact | What code must change? |
| Documentation impact | What docs must update? |
| Test impact | What tests must update? |

---

### Step 3: Review

**Reviewers by Class:**

| Class | Required Reviewers |
|-------|-------------------|
| A | Technical Lead + 2 senior engineers + affected team leads |
| B | Technical Lead + domain owner |
| C | Document owner + 1 reviewer |
| D | Document owner |

**Review Criteria:**

| Criterion | Description |
|-----------|-------------|
| Clarity | Change is clearly described |
| Consistency | Change is consistent with other docs |
| Completeness | All impacts addressed |
| Correctness | Change is technically correct |
| Documentation | Documentation updated |

---

### Step 4: Approval

**Approval Requirements:**

| Class | Approvers | Quorum |
|-------|-----------|--------|
| A | Technical Lead + Architecture Board | All must approve |
| B | Technical Lead + Domain Owner | Both must approve |
| C | Document Owner + Reviewer | Both must approve |
| D | Document Owner | Single approval |

**Approval Record:**

```markdown
## Approval

**Class:** [A/B/C/D]
**Date:** [Date]

**Approvers:**
- [Name] (Technical Lead): [Approved/Rejected]
- [Name] (Domain Owner): [Approved/Rejected]
- [Name] (Reviewer): [Approved/Rejected]

**Comments:**
[Any comments from approvers]
```

---

### Step 5: Implementation

**Implementation Checklist:**

| Step | Description |
|------|-------------|
| 1 | Update canonical document |
| 2 | Update dependent documents |
| 3 | Update implementation (if applicable) |
| 4 | Update tests (if applicable) |
| 5 | Update change log |
| 6 | Communicate change |

---

### Step 6: Communication

**Communication Channels:**

| Channel | Class A | Class B | Class C | Class D |
|---------|---------|---------|---------|---------|
| Team meeting | Required | Required | Optional | No |
| Email/Slack | Required | Required | Optional | No |
| Change log | Required | Required | Required | Required |
| Documentation | Required | Required | Required | Optional |

---

## Breaking Change Handling

### Deprecation Timeline

**Source:** [LEVIATHAN_VOCABULARY_FREEZE.md](LEVIATHAN_VOCABULARY_FREEZE.md)

| Phase | Duration | Action |
|-------|----------|--------|
| Announcement | Week 0 | Announce deprecation |
| Warning | Week 1-4 | Runtime warnings |
| Error | Week 5-8 | Runtime errors (recoverable) |
| Removal | Week 9+ | Feature removed |

### Migration Support

| Support | Requirement |
|---------|-------------|
| Migration guide | Required for all Class A changes |
| Compatibility shim | Required if feasible |
| Test coverage | Migration path must be tested |
| Documentation | All docs updated before removal |

---

## Document Versioning

### Version Format

**Format:** `MAJOR.MINOR.PATCH`

| Component | Increment When |
|-----------|----------------|
| MAJOR | Class A breaking change |
| MINOR | Class B additive change |
| PATCH | Class C/D changes |

### Version Location

Each canonical document includes:

```markdown
**Version:** 1.2.3

## Change Log

| Version | Date | Class | Description |
|---------|------|-------|-------------|
| 1.2.3 | 2024-01-15 | C | Clarified scope section |
| 1.2.0 | 2024-01-10 | B | Added new capability category |
| 1.0.0 | 2024-01-01 | A | Initial canonical version |
```

---

## Change Log

### Canonical Change Log

All changes to canonical documents are logged in:

- Document-level change log (in each document)
- Central change log: `docs/canonical/CHANGELOG.md`

**Central Change Log Format:**

```markdown
# Leviathan Canonical Change Log

## 2024-01-15

### LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md (v1.0.0)
**Class:** A
**Change:** Initial canonical version
**Impact:** All layers defined, responsibilities assigned
**Approvers:** Technical Lead, Architecture Board

### LEVIATHAN_VARIABLE_MODEL_SPEC.md (v1.0.0)
**Class:** B
**Change:** New canonical document
**Impact:** Variable model defined
**Approvers:** Technical Lead
```

---

## Forbidden Patterns

### Pattern 1: Undocumented Change

**Definition:** Changing canonical document without change log.

**Example:**
```
// Silently changing memory budget from 5MB to 10MB
```

**Forbidden Reason:** No audit trail, no communication.

**Alternative:** Follow change process, update change log.

---

### Pattern 2: Level Violation

**Definition:** Level 3 document contradicts Level 2.

**Example:**
```
// Level 3 doc defines different startup phases than Level 2
```

**Forbidden Reason:** Violates document hierarchy.

**Alternative:** Update Level 3 to reference Level 2 as canonical.

---

### Pattern 3: Breaking Change Without Migration

**Definition:** Class A change without migration guide.

**Example:**
```
// Changing canonical token set without migration guide
```

**Forbidden Reason:** Existing implementations break.

**Alternative:** Provide migration guide and deprecation timeline.

---

### Pattern 4: Bypassing Approval

**Definition:** Implementing change before approval.

**Example:**
```
// Implementing code change before canonical doc approved
```

**Forbidden Reason:** Wasted work if change rejected.

**Alternative:** Wait for approval before implementation.

---

## Pass/Fail Interpretation

### Change Control Compliance

| Test | Pass | Fail |
|------|------|------|
| Classification | Correct class assigned | Wrong class |
| Approval | Required approvers approved | Missing approval |
| Documentation | All docs updated | Missing updates |
| Change log | Entry added | No entry |
| Migration (Class A) | Guide provided | No guide |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Document Hierarchy | 30% | 4 levels defined |
| Change Classification | 35% | 4 classes |
| Change Process | 35% | 6 steps |
| Breaking Changes | 30% | Timeline and support |
| Versioning | 30% | Format and location |
| Change Log | 25% | Format defined |
| Forbidden Patterns | 30% | 4 patterns |
| Pass/Fail | 25% | Compliance tests |

**Overall: 30%** — Change control specification complete
