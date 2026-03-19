# Leviathan Canonical Documents

**Status:** Single source of truth for Leviathan architecture.

---

## Purpose

Canonical documents define what is true. They do not explain how to implement.

---

## Document Levels

| Level | Mutability | Documents |
|-------|------------|-----------|
| 1: Immutable | Cannot change without architecture review | CANONICAL_SOURCE_OF_TRUTH, VOCABULARY_FREEZE |
| 2: Restricted | Can change with review | ECR_MASTER_MODEL, FIRST_VERTICAL_SLICE_LOCK |
| 3: Open | Can change with normal PR | All other canonical docs |

---

## Document Index

### Core Architecture

| Document | Purpose | Status |
|----------|---------|--------|
| [CANONICAL_SOURCE_OF_TRUTH](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md) | Single source of truth | Immutable |
| [VOCABULARY_FREEZE](LEVIATHAN_VOCABULARY_FREEZE.md) | Locked vocabulary | Immutable |
| [LAYER_RESPONSIBILITY_MATRIX](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md) | Layer definitions | Complete |
| [STATE_OWNERSHIP_RULES](LEVIATHAN_STATE_OWNERSHIP_RULES.md) | State ownership | Complete |
| [COMMAND_DISPATCH_SPEC](LEVIATHAN_COMMAND_DISPATCH_SPEC.md) | Command dispatch | Complete |
| [ADAPTER_CAPABILITY_MODEL](LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md) | Adapter capabilities | Complete |
| [VARIABLE_MODEL_SPEC](LEVIATHAN_VARIABLE_MODEL_SPEC.md) | Variable model | Complete |
| [REPORT_FORMAT_SPEC](LEVIATHAN_REPORT_FORMAT_SPEC.md) | Report format | Complete |
| [RUNTIME_MODES_SPEC](LEVIATHAN_RUNTIME_MODES_SPEC.md) | Runtime modes | Complete |
| [CANONICAL_CHANGE_CONTROL](LEVIATHAN_CANONICAL_CHANGE_CONTROL.md) | Change control | Complete |

---

### Governance

| Document | Purpose | Status |
|----------|---------|--------|
| [DOC_CHANGE_GATE](LEVIATHAN_DOC_CHANGE_GATE.md) | Document change control | Complete |
| [TOPIC_INDEX](LEVIATHAN_TOPIC_INDEX.md) | Topic source of truth | Complete |
| [DOC_REVIEW_CHECKLIST](LEVIATHAN_DOC_REVIEW_CHECKLIST.md) | Review checklist | Complete |

---

### Integration

| Document | Purpose | Status |
|----------|---------|--------|
| [ECR_INTEGRATION_MODEL](LEVIATHAN_ECR_INTEGRATION_MODEL.md) | Leviathan/ECR/ENGENE boundary | Complete |

---

### First Vertical Slice

| Document | Purpose | Status |
|----------|---------|--------|
| [FIRST_VERTICAL_SLICE_LOCK](FIRST_VERTICAL_SLICE_LOCK.md) | Scope lock | Frozen |
| [SUCCESS_CRITERIA](FIRST_SLICE_SUCCESS_CRITERIA.md) | Success definition | Complete |
| [FAILURE_MODES](FIRST_SLICE_FAILURE_MODES.md) | Failure modes | Complete |
| [METRICS](FIRST_SLICE_METRICS.md) | Metrics definition | Complete |
| [OUT_OF_SCOPE](FIRST_SLICE_OUT_OF_SCOPE.md) | Explicit exclusions | Complete |

---

## Status

| Category | Count | Completion |
|----------|-------|------------|
| Core Architecture | 10 | ~30% |
| Governance | 3 | 100% |
| Integration | 1 | 100% |
| First Slice | 5 | 100% |
| **Total** | **19** | **~45%** |

---

## Usage

1. **Before defining:** Check TOPIC_INDEX
2. **Before changing:** Check DOC_CHANGE_GATE
3. **Before reviewing:** Check DOC_REVIEW_CHECKLIST
4. **Before implementing:** Check FIRST_VERTICAL_SLICE_LOCK

---

## Quick Links

- [ECR Documents](../ecr/README.md)
- [Specs](../specs/README.md)
- [Tests](../tests/README.md)
