# LEVIATHAN_DOC_CHANGE_GATE

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Technical Leads, Document Owners

---

## Purpose

Prevent document sprawl and architecture drift by controlling what can change and how.

---

## Frozen Documents

### Level 1: Immutable

**Cannot change without architecture review.**

| Document | Reason |
|----------|--------|
| LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md | Single source of truth |
| LEVIATHAN_VOCABULARY_FREEZE.md | Vocabulary locked |
| ECR_00_MASTER_MODEL.md | ECR architecture frozen |
| FIRST_VERTICAL_SLICE_LOCK.md | Scope locked for MVP |

**Change Process:**
- Requires: Technical Lead + 2 Senior Engineers
- Requires: Written justification
- Requires: Impact analysis
- Requires: All affected parties notified

---

### Level 2: Restricted

**Can change with review, not casually.**

| Document | Reviewer |
|----------|----------|
| ECR_01_SYSTEM_CONTRACT_DSL.md | ECR Owner |
| ECR_02_WORLD_ACCESS_VIEWS.md | ECR Owner |
| ECR_04_PARALLEL_SCHEDULE_BUILDER.md | ECR Owner |
| ECR_08_ENGINE_TELEMETRY_SPINE.md | ECR Owner |
| ECR_MVP_BOUNDARY.md | Technical Lead |
| ECR_PHASED_ROADMAP.md | Technical Lead |
| LEVIATHAN_ECR_INTEGRATION_MODEL.md | Integration Owner |

**Change Process:**
- Requires: Document owner approval
- Requires: One additional reviewer
- Requires: Change log entry

---

### Level 3: Open

**Can change with normal PR review.**

| Document | Reviewer |
|----------|----------|
| All other canonical docs | Any engineer |
| All specs | Any engineer |
| All tests | Any engineer |

---

## Change Categories

### Category A: Breaking

**Definition:** Changes that invalidate existing documents or implementations.

**Examples:**
- Adding new canonical token
- Changing memory budget
- Adding new startup phase
- Changing layer count

**Process:**
1. Write proposal
2. Impact analysis
3. Technical Lead approval
4. Update all affected docs
5. Update change log

---

### Category B: Additive

**Definition:** Adds new information without breaking existing.

**Examples:**
- Adding new example
- Adding new forbidden pattern
- Adding new metric

**Process:**
1. Normal PR
2. Document owner review
3. Update change log

---

### Category C: Clarification

**Definition:** Clarifies existing content without changing meaning.

**Examples:**
- Fixing typo
- Improving wording
- Adding cross-reference

**Process:**
1. Normal PR
2. Any reviewer

---

## Anti-Drift Rules

### Rule 1: No Duplicate Definitions

**Statement:** Each concept has exactly one source of truth.

**Violation:** Same concept defined in multiple documents.

**Prevention:** Check TOPIC_INDEX before defining.

---

### Rule 2: No Contradiction

**Statement:** No document contradicts higher-level document.

**Violation:** Level 3 doc contradicts Level 2 doc.

**Prevention:** Check hierarchy before writing.

---

### Rule 3: No Scope Creep

**Statement:** No new subsystems without governance.

**Violation:** Adding new ECR subsystem outside roadmap.

**Prevention:** Check FIRST_SLICE_OUT_OF_SCOPE.

---

### Rule 4: No Feature Addition

**Statement:** No new features in frozen scope.

**Violation:** Adding new MVP feature.

**Prevention:** Check FIRST_VERTICAL_SLICE_LOCK.

---

## Document Hierarchy

```
Level 1: CANONICAL_SOURCE_OF_TRUTH
         ↓ (cannot contradict)
Level 2: VOCABULARY_FREEZE
         ECR_MASTER_MODEL
         FIRST_VERTICAL_SLICE_LOCK
         ↓ (cannot contradict)
Level 3: All other canonical docs
         All ECR subsystem docs
         ↓ (cannot contradict)
Level 4: Specs, tests
```

---

## Change Log Requirement

### Format

Every canonical document must have:

```markdown
## Change Log

| Version | Date | Category | Description |
|---------|------|----------|-------------|
| 1.0.0 | 2024-01-15 | - | Initial version |
```

### Location

- In document (bottom)
- In central CHANGELOG.md

---

## Forbidden Actions

### Forbidden: Silent Changes

```
FORBIDDEN: Change canonical doc without change log
```

---

### Forbidden: Bypass Review

```
FORBIDDEN: Change frozen doc without required approvals
```

---

### Forbidden: Add Duplicate

```
FORBIDDEN: Define concept already defined elsewhere
```

---

### Forbidden: Expand Scope

```
FORBIDDEN: Add new MVP feature without governance
```

---

## Enforcement

### CI Checks

| Check | Enforcement |
|-------|-------------|
| Change log present | CI fail if missing |
| Hierarchy respected | CI fail if contradiction |
| Topic unique | CI fail if duplicate |
| Scope respected | CI fail if out of scope |

### Manual Review

| Review | Frequency |
|--------|-----------|
| Document audit | Monthly |
| Scope audit | Per phase |
| Hierarchy audit | Quarterly |

---

## Document Status

| Section | Completion |
|---------|------------|
| Frozen Documents | 100% |
| Change Categories | 100% |
| Anti-Drift Rules | 100% |
| Document Hierarchy | 100% |
| Enforcement | 100% |

**Overall: 100%** — Doc Change Gate canonical
