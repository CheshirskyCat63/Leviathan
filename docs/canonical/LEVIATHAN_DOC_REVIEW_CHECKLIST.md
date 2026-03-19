# LEVIATHAN_DOC_REVIEW_CHECKLIST

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** All Reviewers

---

## Purpose

Standardize document review to prevent drift, contradictions, and scope creep.

---

## Pre-Review Checks

### Document Classification

| Check | Question |
|-------|----------|
| Level | Is document Level 1/2/3/4? |
| Type | Is document canonical/spec/test/governance? |
| Status | Is document required/planning/complete? |

### Document Owner

| Check | Question |
|-------|----------|
| Owner identified | Is document owner clear? |
| Owner available | Can owner review? |

---

## Content Review Checklist

### Purpose Section

| Check | Pass Criteria |
|-------|---------------|
| Purpose stated | Clear one-sentence purpose |
| Non-goal stated | Clear what document does NOT do |
| Scope defined | Clear boundaries |

### Canonical Reference

| Check | Pass Criteria |
|-------|---------------|
| References present | Links to relevant canonical docs |
| Hierarchy respected | Does not contradict higher level |

### Definitions

| Check | Pass Criteria |
|-------|---------------|
| Unique | Definition not duplicated elsewhere |
| Referenced | References source of truth if exists |
| Indexed | Added to TOPIC_INDEX if new |

### Rules and Constraints

| Check | Pass Criteria |
|-------|---------------|
| Explicit | Rules are explicit, not implicit |
| Actionable | Rules can be enforced |
| Bounded | Rules have clear boundaries |

### Forbidden Patterns

| Check | Pass Criteria |
|-------|---------------|
| Listed | Forbidden patterns enumerated |
| Justified | Reason for each forbidden pattern |
| Actionable | Can identify violation |

---

## Anti-Drift Checks

### No Duplicate Definition

| Check | Question |
|-------|----------|
| Topic exists? | Check TOPIC_INDEX |
| Already defined? | If yes, reference, don't redefine |

### No Contradiction

| Check | Question |
|-------|----------|
| Contradicts Level 1? | Check CANONICAL_SOURCE_OF_TRUTH |
| Contradicts Level 2? | Check VOCABULARY_FREEZE, ECR_MASTER_MODEL |
| Contradicts peers? | Check related documents |

### No Scope Creep

| Check | Question |
|-------|----------|
| New subsystem? | Is it in roadmap? |
| New MVP feature? | Is it in FIRST_VERTICAL_SLICE_LOCK? |
| New frozen value? | Is it approved? |

---

## Format Review Checklist

### Structure

| Check | Pass Criteria |
|-------|---------------|
| Sections present | All required sections present |
| Hierarchy clear | Heading levels correct |
| Cross-references | Links work correctly |

### Metadata

| Check | Pass Criteria |
|-------|---------------|
| Document type | Stated in header |
| Version | Version number present |
| Status | Required/Complete status |
| Audience | Target audience stated |

### Change Log

| Check | Pass Criteria |
|-------|---------------|
| Present | Change log section exists |
| Updated | Entry for this change |
| Correct format | Version, date, category, description |

---

## Governance Checks

### Change Category

| Category | Required Review |
|----------|-----------------|
| A: Breaking | Technical Lead + 2 Senior |
| B: Additive | Document owner + 1 reviewer |
| C: Clarification | Any reviewer |

### Frozen Document

| Check | Question |
|-------|----------|
| Is document frozen? | Check DOC_CHANGE_GATE |
| Required approvals? | Get required approvals |
| Impact analysis? | For breaking changes |

---

## Review Decision

### Approve

All checks pass.

### Request Changes

One or more checks fail.

### Block

Violates frozen scope or governance.

---

## Review Template

```markdown
## Document Review

**Document:** [name]
**Reviewer:** [name]
**Date:** [date]

### Checks

- [ ] Purpose clear
- [ ] Non-goal stated
- [ ] Scope defined
- [ ] Canonical references present
- [ ] No duplicate definitions
- [ ] No contradictions
- [ ] No scope creep
- [ ] Format correct
- [ ] Change log updated

### Decision

[ ] Approve
[ ] Request Changes
[ ] Block

### Comments

[Comments]
```

---

## Document Status

| Section | Completion |
|---------|------------|
| Pre-Review | 100% |
| Content Review | 100% |
| Anti-Drift | 100% |
| Format Review | 100% |
| Governance | 100% |
| Decision | 100% |

**Overall: 100%** — Doc Review Checklist canonical
