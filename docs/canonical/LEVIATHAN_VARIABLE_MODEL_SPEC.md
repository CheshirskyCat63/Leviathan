# LEVIATHAN_VARIABLE_MODEL_SPEC

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define the variable model for Leviathan: how variables are declared, stored, accessed, and scoped. Variables are a fundamental cross-cutting concern used by all apps.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)
- [LEVIATHAN_COMMAND_DISPATCH_SPEC.md](LEVIATHAN_COMMAND_DISPATCH_SPEC.md)

---

## Scope

### In Scope

- Variable declaration and assignment
- Variable scoping rules
- Variable type system
- Variable storage and retrieval
- Variable interpolation in commands
- Variable persistence

### Out of Scope

- App-specific state (see STATE_OWNERSHIP_RULES)
- Engine state (owned by engine)
- Configuration values (see config layer)

---

## Variable Definitions

### Variable Identity

| Property | Description |
|----------|-------------|
| Name | Identifier following IDENTIFIER token rules |
| Namespace | Optional namespace prefix |
| Type | Inferred or explicit type |
| Value | Current value |
| Scope | Visibility scope |
| Lifetime | Duration of existence |

### Variable Naming Rules

**Canonical Token:** IDENTIFIER = `[a-zA-Z_][a-zA-Z0-9_]*`

| Rule | Description |
|------|-------------|
| Start with letter or underscore | `_seed`, `count` valid |
| Contain letters, digits, underscore | `var_1`, `myVar` valid |
| Case sensitive | `Seed` ≠ `seed` |
| No reserved words | Cannot use `true`, `false`, etc. |
| Maximum length | 64 characters |

### Variable Types

| Type | Syntax | Example |
|------|--------|---------|
| Integer | `42` | `-var.count.set.42` |
| Float | `3.14` | `-var.ratio.set.3.14` |
| String | `"hello"` | `-var.name.set."hello"` |
| Boolean | `true` or `false` | `-var.enabled.set.true` |
| Path | `/path/to/file` | `-var.config.set./etc/config` |

**No custom types.** Variables are limited to primitive types.

---

## Variable Scoping

### Scope Levels

| Level | Name | Lifetime | Visibility |
|-------|------|----------|------------|
| 0 | Global | Process lifetime | All commands |
| 1 | Session | Session lifetime | Commands in session |
| 2 | Script | Script execution | Commands in script |
| 3 | Command | Command execution | Single command |

### Scope Rules

| Rule | Description |
|------|-------------|
| Inner shadows outer | Local variable hides global |
| Explicit scope | Scope determined by declaration context |
| No implicit promotion | Variable does not change scope |
| Scope boundary | Scope ends when execution context ends |

### Scope Hierarchy

```
Global Scope
├── Session Scope (interactive session)
│   ├── Script Scope (batch execution)
│   │   └── Command Scope (single command)
│   └── Command Scope
└── Command Scope
```

### Scope Resolution

When accessing variable `foo`:

1. Check Command scope
2. Check Script scope (if in script)
3. Check Session scope (if in session)
4. Check Global scope
5. Return "undefined" error

---

## Variable Storage

### Storage Architecture

**Owner:** `var` app (see [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md))

```
VariableStore {
    global: HashMap<Name, Variable>,
    session: HashMap<SessionId, HashMap<Name, Variable>>,
    script: HashMap<ScriptId, HashMap<Name, Variable>>,
    command: HashMap<CommandId, HashMap<Name, Variable>>,
}
```

### Storage Rules

| Rule | Description |
|------|-------------|
| Bounded storage | Maximum 10,000 variables per scope |
| Bounded value size | Maximum 1KB per variable value |
| Lazy allocation | Storage allocated on first variable |
| Explicit cleanup | Scope cleanup releases variables |

### Memory Budget

| Scope | Budget |
|-------|--------|
| Global | < 100KB |
| Session | < 50KB per session |
| Script | < 20KB per script |
| Command | < 1KB per command |
| **Total** | **< 200KB** |

---

## Variable Commands

### Canonical Verbs

**Source:** [LEVIATHAN_VOCABULARY_FREEZE.md](LEVIATHAN_VOCABULARY_FREEZE.md)

| Command | Verb | Description |
|---------|------|-------------|
| `-var.<name>.get` | get | Retrieve variable value |
| `-var.<name>.set.<value>` | set | Assign variable value |
| `-var.<name>.delete` | delete | Remove variable |
| `-var.list` | list | List all variables |
| `-var.clear` | clear | Remove all variables |

### Command Examples

```
-var.seed.set.42          → Set seed to 42
-var.seed.get             → Returns: 42
-var.seed.delete          → Delete seed
-var.list                 → List all variables
-var.clear                → Clear all variables
```

### Interpolation Syntax

Variables can be interpolated in commands:

| Syntax | Meaning |
|--------|---------|
| `$var` | Interpolate variable `var` |
| `${var}` | Interpolate variable `var` (explicit) |
| `$$` | Literal `$` character |

### Interpolation Rules

| Rule | Description |
|------|-------------|
| Interpolation at parse time | Variables resolved before execution |
| Undefined variable error | If variable not found, command fails |
| No recursive interpolation | Variable value not re-interpolated |
| Type preservation | Variable type preserved during interpolation |

### Interpolation Example

```
-var.path.set."/home/user"
-storage.load.$path         → Resolves to: -storage.load./home/user
```

---

## Variable Lifecycle

### Lifecycle Phases

| Phase | Action |
|-------|--------|
| Declaration | Variable created on first set |
| Assignment | Variable value updated on set |
| Access | Variable value read on get |
| Deletion | Variable removed on delete |
| Scope end | All variables in scope released |

### Lifecycle by Scope

| Scope | Creation | Destruction |
|-------|----------|-------------|
| Global | On first set | Process exit or explicit delete |
| Session | On first set | Session end or explicit delete |
| Script | On first set | Script end or explicit delete |
| Command | On first set | Command end |

---

## Forbidden Patterns

### Pattern 1: Unbounded Variables

**Definition:** Creating variables without limit.

**Example:**
```
for i in 0..1000000 {
    -var.temp_$i.set.value
}
```

**Forbidden Reason:** Memory exhaustion.

**Alternative:** Use bounded collection or explicit cleanup.

---

### Pattern 2: Variable as Cache

**Definition:** Using variables as unbounded cache.

**Example:**
```
-var.cache_$key.set.$large_value
```

**Forbidden Reason:** Variables are not cache layer.

**Alternative:** Use storage app with bounded cache.

---

### Pattern 3: Cross-Scope Modification

**Definition:** Modifying variable outside its scope.

**Example:**
```
// In script scope
-var.global_var.set.new_value  // Modifying global from script
```

**Forbidden Reason:** Scope isolation violation.

**Alternative:** Use explicit scope-aware design.

---

### Pattern 4: Variable in Variable Name

**Definition:** Using variable in variable name.

**Example:**
```
-var.name.set.foo
-var.$name.set.bar  // Forbidden: variable in name
```

**Forbidden Reason:** Dynamic naming creates ambiguity.

**Alternative:** Use namespaced variables.

---

## Pass/Fail Interpretation

### Variable Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Naming | Follows IDENTIFIER rules | Invalid characters |
| Type | Primitive type only | Custom type |
| Scope | Within bounds | Scope violation |
| Size | Value < 1KB | Value too large |
| Count | Variables < 10,000 per scope | Too many variables |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Definitions | 30% | Types, naming, scoping |
| Storage | 30% | Architecture, rules, budget |
| Commands | 30% | Verbs, interpolation |
| Lifecycle | 30% | Phases by scope |
| Forbidden Patterns | 30% | 4 patterns |
| Pass/Fail | 25% | Compliance tests |

**Overall: 29%** — Variable model specification complete
