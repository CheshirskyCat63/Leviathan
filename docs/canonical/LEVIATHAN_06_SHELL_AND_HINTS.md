# LEVIATHAN_06_SHELL_AND_HINTS

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Canonical Reference

This document provides shell and hint overview. For canonical specifications, see:

- **[LEVIATHAN_COMMAND_DISPATCH_SPEC.md](LEVIATHAN_COMMAND_DISPATCH_SPEC.md)** — Canonical source for command dispatch flow (8 phases)
- **[LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)** — Canonical source for shell/hints layer responsibilities
- **[LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)** — Canonical source for shell/hints state ownership
- **[LEVIATHAN_05_LANGUAGE_MODEL.md](LEVIATHAN_05_LANGUAGE_MODEL.md)** — Canonical source for token model

**Note:** This document is Level 3 (overview). Canonical documents are Level 2 (authoritative).

---

## Purpose

Define the shell engine and hint system: architecture, behavior, performance requirements, and implementation guidelines.

---

## What This Document Must Contain

1. Shell architecture
2. Hint system architecture
3. Hint protocol
4. Popup behavior
5. Performance requirements
6. Arrow navigation
7. App-local hints
8. Overhead budget

---

## Why This Document Exists

Shell and hints are the user's primary interface. They must be fast, responsive, and consistent. Without clear specs, shell becomes bloated, hints become slow, and UX degrades.

---

## Shell Architecture

### Component Overview

**Canonical Dispatch Flow:** [LEVIATHAN_COMMAND_DISPATCH_SPEC.md](LEVIATHAN_COMMAND_DISPATCH_SPEC.md)

```
Input → Tokenize → Parse → Resolve → Route → Dispatch → Execute → Report
```

This document shows high-level architecture. For detailed dispatch specification, see COMMAND_DISPATCH_SPEC.

```
┌─────────────────────────────────────────────────────────┐
│                    SHELL ENGINE                          │
├─────────────────────────────────────────────────────────┤
│                                                          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   PARSER     │→ │   ROUTER     │→ │  EXECUTOR    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
│         │                  │                  │         │
│         ▼                  ▼                  ▼         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  TOKENIZER   │  │  RESOLVER    │  │  HISTORY     │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
│                                                          │
│  ┌─────────────────────────────────────────────────┐   │
│  │                    HINT SYSTEM                    │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐       │   │
│  │  │ CONTEXT  │  │ PROVIDER │  │ RENDERER │       │   │
│  │  └──────────┘  └──────────┘  └──────────┘       │   │
│  └─────────────────────────────────────────────────┘   │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

---

### Parser

**Responsibility:** Convert input string to command tokens

**Input:** Raw string from user

**Output:** Token stream

**Performance:** < 100μs for commands up to 100 characters

**Token Types (Canonical):**

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Token | Symbol | Example |
|-------|--------|---------|
| TRIGGER | `-` | `-var.seed.get` |
| IDENTIFIER | `[a-zA-Z_][a-zA-Z0-9_]*` | `var`, `seed`, `set` |
| DOT | `.` | Segment separator |
| INTEGER | `[0-9]+` | `42`, `123` |
| FLOAT | `[0-9]+\.[0-9]+` | `3.14`, `0.5` |
| STRING | `"[^"]*"` or `'[^']*'` | `"value"`, `'value'` |
| BOOLEAN | `true` or `false` | `true`, `false` |
| PATH | `/[^ \t\n]+` | `/path/to/file` |
| SPACE | ` ` | Context trigger |
| EOF | (end of input) | End marker |

---

### Router

**Responsibility:** Route command to appropriate handler

**Input:** Token stream

**Output:** Handler reference + parameters

**Routing Table:**
```rust
struct RoutingTable {
    routes: HashMap<String, Route>,
}

struct Route {
    pattern: Pattern,
    handler: Handler,
    hints: HintProvider,
}
```

**Pattern Matching:**
```
-var.seed.set.<value>  → var::handle_seed_set
-var.seed.get          → var::handle_seed_get
-task.<name>.run       → task::handle_run
```

---

### Executor

**Responsibility:** Execute routed command

**Input:** Handler + parameters

**Output:** Result

**Execution Model:**
- Synchronous for fast commands (< 1ms)
- Asynchronous for long-running commands
- Cancellable for user-initiated cancellation

---

### History

**Responsibility:** Manage command history

**Features:**
- Last 1000 commands stored
- Searchable with up/down arrows
- Persisted across sessions
- Sensitive values masked

---

## Hint System Architecture

### Context Analyzer

**Responsibility:** Determine current context for hints

**Input:** Partial command + cursor position

**Output:** Context descriptor

**Context Types:**
```rust
enum HintContext {
    AppName,              // Typing app name
    ObjectName(String),   // Typing object within app
    ActionName(String, String), // Typing action within object
    Value(String, String, String), // Typing value
    AfterSpace(String),   // After space trigger
}
```

---

### Hint Provider

**Responsibility:** Generate hints for current context

**Input:** Context descriptor

**Output:** List of hints

**Hint Structure:**
```rust
struct Hint {
    text: String,         // Display text
    completion: String,   // Text to insert
    description: String,  // Short description
    category: HintCategory,
    priority: u8,         // 0-255, higher = more relevant
}
```

**Provider Interface:**
```rust
trait HintProvider {
    fn provide(&self, context: &HintContext) -> Vec<Hint>;
    fn priority(&self) -> u8;
}
```

---

### Hint Renderer

**Responsibility:** Display hints to user

**Input:** List of hints

**Output:** Visual representation

**Display Format:**
```
-var seed 
  set<value>  Set seed value
  get         Get current seed
  reset       Reset to default
```

---

## Hint Protocol

### Protocol Definition

```
HintProtocol v1.0.0

Request:
  partial_command: String
  cursor_position: usize
  app_context: Option<String>

Response:
  hints: Vec<Hint>
  metadata: HintMetadata

Hint:
  text: String
  completion: String
  description: String
  category: HintCategory
  priority: u8

HintCategory:
  Command | Parameter | Value | History | Error
```

### App Registration

Apps register their hint providers:

```rust
// In app initialization
shell.register_hints()
    .app("var")
    .object("seed", SeedHintProvider)
    .object("threshold", ThresholdHintProvider)
    .build();
```

---

## Popup Behavior

### Trigger Conditions

| Condition | Behavior |
|-----------|----------|
| Space pressed | Show contextual hints |
| Tab pressed | Accept current hint |
| Partial match | Show matching hints |
| No match | Show "no hints" message |
| Error | Show error hints |

### Popup Position

- Below current line
- Aligned to current segment start
- Maximum 10 items visible
- Scrollable with arrows

### Popup Timing

| Action | Timing |
|--------|--------|
| Show popup | < 50ms after trigger |
| Update popup | < 10ms after keystroke |
| Dismiss popup | Immediate on Esc |

---

## Arrow Navigation Model

### Command Line Navigation

```
← →     Move cursor within command
Home    Move to start of command
End     Move to end of command
Ctrl+A  Move to start
Ctrl+E  Move to end
```

### History Navigation

```
↑       Previous command
↓       Next command
Ctrl+R  Search history
```

### Hint Navigation

```
↑       Previous hint
↓       Next hint
Tab     Accept selected hint
Shift+Tab  Accept and stay in hint mode
Enter   Accept hint and execute
Esc     Dismiss hints
```

---

## App-Local Hints

### Registration Pattern

Each app provides its own hints:

```rust
// leviathan-init hints
pub struct InitHintProvider;

impl HintProvider for InitHintProvider {
    fn provide(&self, context: &HintContext) -> Vec<Hint> {
        match context {
            HintContext::ObjectName(app) if app == "init" => {
                vec![
                    Hint::new("project", "project", "Initialize new project"),
                    Hint::new("config", "config", "Initialize configuration"),
                ]
            }
            _ => vec![]
        }
    }
}
```

### Hint Categories per App

| App | Hint Categories |
|-----|-----------------|
| init | project, config, template |
| contracts | verify, validate, find |
| schedule | task, interval, trigger |
| storage | path, clear, export |
| trace | run, show, export |
| bench | execute, compare, report |
| alloc | pool, strategy, stats |
| laws | verify, list, explain |
| determinism | verify, seed, record |
| bridge | connect, disconnect, status |

---

## Performance Requirements

### Overhead Budget

| Component | Idle | Active | Peak |
|-----------|------|--------|------|
| Shell engine | 0% | 0.1% | 0.5% |
| Hint system | 0% | 0.5% | 1.0% |
| Popup renderer | 0% | 0.3% | 0.5% |
| **Total** | **0%** | **0.9%** | **2.0%** |

### Latency Requirements (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Operation | Target | Pass Ceiling | Violation |
|-----------|--------|--------------|-----------|
| Parse command | 100μs | 500μs | > 500μs |
| Route command | 50μs | 200μs | > 200μs |
| Execute fast command | 1ms | 5ms | > 5ms |
| Generate hints | 10ms | 20ms | > 20ms |
| Render popup | 5ms | 10ms | > 10ms |
| **Total hint** | **20ms** | **50ms** | **> 90ms** |

### Memory Budget

| Component | Budget |
|-----------|--------|
| Shell engine | 100KB |
| Hint cache | 500KB |
| History (1000 commands) | 100KB |
| **Total** | **700KB** |

---

## Overhead Law: ≤ 1%

### Definition

Active shell/hint overhead must not exceed 1% of total CPU time during normal operation.

### Measurement

```rust
// Benchmark configuration
BenchmarkConfig {
    sample_rate: 100Hz,
    duration: 60s,
    commands_per_second: 10,
    hints_per_command: 5,
}

// Success criteria
assert!(shell_overhead <= 0.01);
```

### Monitoring

- Continuous performance tests in CI
- Performance regression alerts
- Overhead dashboard

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Shell Architecture | 15% | Components defined |
| Hint System | 20% | Protocol defined |
| Hint Protocol | 20% | Structure defined |
| Popup Behavior | 15% | Rules outlined |
| Arrow Navigation | 15% | Keys mapped |
| App-Local Hints | 15% | Categories listed |
| Performance Requirements | 20% | Budgets defined |

**Overall: 17%** — Architecture defined, budgets set

---

## References

- [LEVIATHAN_05_LANGUAGE_MODEL.md](LEVIATHAN_05_LANGUAGE_MODEL.md) — Language syntax
- [LEVIATHAN_07_PERF_BUDGET.md](LEVIATHAN_07_PERF_BUDGET.md) — Performance budget
- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — LAW-12: Lightweight Shell
