# LEVIATHAN_REPORT_FORMAT_SPEC

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, QA Engineers

---

## Purpose

Define the report format for Leviathan: how results, errors, and structured data are presented to users and external systems. Consistent formatting enables reliable parsing and predictable UX.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_COMMAND_DISPATCH_SPEC.md](LEVIATHAN_COMMAND_DISPATCH_SPEC.md)
- [LEVIATHAN_CROSS_APP_LAWS.md](LEVIATHAN_CROSS_APP_LAWS.md)

---

## Scope

### In Scope

- Output format for commands
- Error format and structure
- Structured report format
- Exit code definitions
- Logging format
- CI/CD output format

### Out of Scope

- Shell prompt format (see shell layer)
- Hint display format (see hints layer)
- Internal debugging output

---

## Output Modes

### Mode 1: Human-Readable (Default)

**Trigger:** Interactive mode, no `--ci` flag

**Characteristics:**
- Colored output (ANSI)
- Formatted tables
- Progress indicators
- Human-friendly messages

**Example:**
```
> -var.seed.get
42

> -var.list
Name        Value       Type
─────────────────────────────
seed        42          integer
count       100         integer
enabled     true        boolean
```

---

### Mode 2: Machine-Readable (CI)

**Trigger:** `--ci` flag or `--output json`

**Characteristics:**
- JSON format
- No colors
- No progress indicators
- Structured error messages

**Example:**
```json
{
  "status": "success",
  "result": {
    "name": "seed",
    "value": 42,
    "type": "integer"
  }
}
```

---

### Mode 3: Quiet

**Trigger:** `--quiet` or `-q` flag

**Characteristics:**
- Minimal output
- Errors only
- Exit codes meaningful

**Example:**
```
> -var.seed.set.42
(no output)
```

---

## Result Format

### Success Format

| Field | Type | Description |
|-------|------|-------------|
| `status` | string | Always `"success"` |
| `result` | any | Command result |
| `metadata` | object | Optional metadata |

**JSON Example:**
```json
{
  "status": "success",
  "result": 42,
  "metadata": {
    "command": "-var.seed.get",
    "duration_ms": 0.5
  }
}
```

**Human-Readable:**
```
42
```

---

### Error Format

| Field | Type | Description |
|-------|------|-------------|
| `status` | string | Always `"error"` |
| `error` | object | Error details |
| `error.code` | string | Error code |
| `error.message` | string | Human-readable message |
| `error.context` | object | Additional context |
| `error.suggestion` | string | Recovery hint |

**JSON Example:**
```json
{
  "status": "error",
  "error": {
    "code": "NOT_FOUND",
    "message": "Variable 'unknown' not found",
    "context": {
      "variable": "unknown",
      "scope": "global"
    },
    "suggestion": "Use -var.list to see available variables"
  }
}
```

**Human-Readable:**
```
Error: Variable 'unknown' not found
  Variable: unknown
  Scope: global

Suggestion: Use -var.list to see available variables
```

---

## Exit Codes (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Code | Name | Description |
|------|------|-------------|
| 0 | SUCCESS | Command completed successfully |
| 1 | ERROR | General error |
| 2 | INVALID_ARGUMENTS | Invalid command arguments |
| 3 | CONFIG_ERROR | Configuration error |
| 4 | RUNTIME_ERROR | Runtime error |
| 5 | ADAPTER_ERROR | Adapter/engine error |
| 6 | NOT_FOUND | Resource not found |
| 7 | PERMISSION_DENIED | Permission denied |
| 8 | RESOURCE_EXHAUSTED | Resource limit exceeded |
| 9 | TIMEOUT | Operation timed out |
| 10 | CANCELLED | Operation cancelled |

### Exit Code Usage

| Command | Success Exit | Failure Exit |
|---------|--------------|--------------|
| `-var.seed.get` | 0 | 6 (not found) |
| `-var.seed.set.42` | 0 | 8 (resource exhausted) |
| `-contracts.verify` | 0 | 1 (violation found) |
| `-storage.get.key` | 0 | 6 (not found) |

---

## Structured Report Format

### Report Structure

| Field | Type | Description |
|-------|------|-------------|
| `report_id` | string | Unique report identifier |
| `timestamp` | string | ISO 8601 timestamp |
| `command` | string | Original command |
| `status` | string | `"success"` or `"error"` |
| `result` | any | Command result |
| `duration_ms` | number | Execution duration |
| `metadata` | object | Additional metadata |

**Example:**
```json
{
  "report_id": "rpt_abc123",
  "timestamp": "2024-01-15T10:30:00Z",
  "command": "-contracts.verify",
  "status": "success",
  "result": {
    "verified": 15,
    "violations": 0
  },
  "duration_ms": 12.5,
  "metadata": {
    "app": "contracts",
    "version": "0.1.0"
  }
}
```

---

## Table Format

### Table Structure

**Human-Readable:**
```
Name        Value       Type        Description
─────────────────────────────────────────────────
seed        42          integer     Random seed
count       100         integer     Item count
enabled     true        boolean     Feature flag
```

**JSON:**
```json
{
  "status": "success",
  "result": {
    "columns": ["Name", "Value", "Type", "Description"],
    "rows": [
      ["seed", 42, "integer", "Random seed"],
      ["count", 100, "integer", "Item count"],
      ["enabled", true, "boolean", "Feature flag"]
    ]
  }
}
```

### Table Rules

| Rule | Description |
|------|-------------|
| Column alignment | Left-aligned for text, right-aligned for numbers |
| Header separator | Dash line between header and data |
| Truncation | Long values truncated with `...` |
| Maximum width | 120 characters per line |
| Maximum rows | 100 rows (pagination for more) |

---

## List Format

### List Structure

**Human-Readable:**
```
• seed (integer): Random seed
• count (integer): Item count
• enabled (boolean): Feature flag
```

**JSON:**
```json
{
  "status": "success",
  "result": [
    {"name": "seed", "type": "integer", "description": "Random seed"},
    {"name": "count", "type": "integer", "description": "Item count"},
    {"name": "enabled", "type": "boolean", "description": "Feature flag"}
  ]
}
```

---

## Progress Format

### Progress Indicators

**Spinner (interactive):**
```
⠋ Processing...
```

**Progress Bar:**
```
[████████░░░░░░░░] 50% (5/10)
```

**Percentage:**
```
Progress: 50%
```

### Progress Rules

| Rule | Description |
|------|-------------|
| Show in interactive only | No progress in CI mode |
| Update frequency | < 10 updates per second |
| Clear on completion | Remove progress line |
| Show final status | Success or failure message |

---

## Logging Format

### Log Levels

| Level | Usage |
|-------|-------|
| TRACE | Detailed execution trace |
| DEBUG | Debug information |
| INFO | General information |
| WARN | Warning conditions |
| ERROR | Error conditions |

### Log Format (Structured)

**JSON:**
```json
{
  "timestamp": "2024-01-15T10:30:00.123Z",
  "level": "INFO",
  "target": "leviathan::shell",
  "message": "Command executed",
  "fields": {
    "command": "-var.seed.get",
    "duration_ms": 0.5
  }
}
```

### Log Format (Human-Readable)

```
2024-01-15T10:30:00.123Z INFO  leviathan::shell  Command executed command=-var.seed.get duration_ms=0.5
```

---

## CI/CD Output

### CI Format Rules

| Rule | Description |
|------|-------------|
| JSON output | All output is JSON |
| No colors | No ANSI codes |
| No progress | No progress indicators |
| Exit codes meaningful | CI relies on exit codes |
| Structured errors | Errors parseable |

### CI Example

**Command:**
```bash
leviathan --ci -c "-contracts.verify"
```

**Output:**
```json
{
  "status": "success",
  "result": {
    "verified": 15,
    "violations": 0
  },
  "metadata": {
    "duration_ms": 12.5
  }
}
```

**Exit Code:** 0

---

## Forbidden Patterns

### Pattern 1: Inconsistent Error Format

**Definition:** Error format differs between apps.

**Example:**
```
// App 1
Error: Variable not found

// App 2
NOT_FOUND: variable does not exist
```

**Forbidden Reason:** Users cannot parse reliably.

**Alternative:** Use canonical error format.

---

### Pattern 2: Missing Exit Code

**Definition:** Command fails but returns 0.

**Example:**
```bash
leviathan -c "-var.unknown.get"
# Output: Error: Variable not found
# Exit: 0  # Wrong!
```

**Forbidden Reason:** CI cannot detect failure.

**Alternative:** Return appropriate exit code (6 for not found).

---

### Pattern 3: Unstructured Output in CI

**Definition:** CI mode outputs human-readable format.

**Example:**
```bash
leviathan --ci -c "-var.list"
# Output:
# Name        Value
# ──────────────────
# seed        42
```

**Forbidden Reason:** Cannot parse in CI.

**Alternative:** Output JSON in CI mode.

---

### Pattern 4: Missing Error Context

**Definition:** Error message lacks context.

**Example:**
```
Error: Not found
```

**Forbidden Reason:** User cannot diagnose issue.

**Alternative:**
```
Error: Variable 'unknown' not found
  Variable: unknown
  Scope: global
Suggestion: Use -var.list to see available variables
```

---

## Pass/Fail Interpretation

### Format Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Success format | Follows canonical format | Non-canonical format |
| Error format | Includes all fields | Missing fields |
| Exit codes | Correct code for error | Wrong code |
| CI mode | JSON output | Non-JSON output |
| Error context | Includes context and suggestion | Missing context |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Output Modes | 30% | 3 modes defined |
| Result Format | 30% | Success and error |
| Exit Codes | 35% | 11 codes defined |
| Structured Report | 30% | Format defined |
| Table/List Format | 30% | Rules defined |
| Progress Format | 25% | Indicators defined |
| Logging Format | 25% | Levels and format |
| CI/CD Output | 30% | Rules defined |
| Forbidden Patterns | 30% | 4 patterns |
| Pass/Fail | 25% | Compliance tests |

**Overall: 29%** — Report format specification complete
