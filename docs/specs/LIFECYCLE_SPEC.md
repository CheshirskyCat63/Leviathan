# LEVIATHAN_LIFECYCLE_SPEC

**Document Type:** Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define component lifecycle phases, state transitions, and lifecycle hooks for all Leviathan components.

---

## CANONICAL REFERENCE

This document aligns with [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md).

---

## LIFECYCLE MODELS

Leviathan defines two distinct lifecycle models:

1. **App State Lifecycle** — Lifecycle of an application component
2. **Command Execution Lifecycle** — Lifecycle of a single command

These are separate concerns with different phases.

---

## APP STATE LIFECYCLE

### Overview

```
Registration → Initialization → Active → Shutdown → Cleanup
```

### Phase Definitions

#### Phase 1: Registration

**Trigger:** Platform startup, during Shell Init phase

**Duration:** < 1ms per app

**Actions:**
- App registers its namespace with router
- App registers route patterns
- App registers hint providers
- No state allocation

**State:** Registered

**Constraints:**
- No I/O operations
- No memory allocation
- No engine access
- No state initialization

**Failure Mode:**
- Registration failure → Platform continues without app
- Log warning, mark app as unavailable

---

#### Phase 2: Initialization

**Trigger:** First command to app's namespace

**Duration:** < 10ms per app

**Actions:**
- App initializes internal state
- App loads configuration (if needed)
- App allocates initial resources

**State:** Initialized

**Constraints:**
- Lazy initialization only
- No background threads
- No engine access (unless adapter loaded)
- Bounded memory allocation

**Failure Mode:**
- Init failure → Return error to user
- Mark app as failed, do not retry automatically

---

#### Phase 3: Active

**Trigger:** After successful initialization

**Duration:** Until shutdown

**Actions:**
- App handles commands
- App maintains state
- App responds to queries

**State:** Active

**Constraints:**
- All commands execute within latency budget
- Memory stays within budget
- No background work unless explicitly started
- Errors do not crash platform

**Failure Mode:**
- Command failure → Return error, remain Active
- Resource exhaustion → Transition to Shutdown

---

#### Phase 4: Shutdown

**Trigger:** Platform shutdown or explicit shutdown command

**Duration:** < 50ms per app

**Actions:**
- App stops accepting new commands
- App completes in-progress commands
- App flushes buffers
- App saves state (if configured)

**State:** Shutting Down

**Constraints:**
- No new commands accepted
- In-progress commands must complete or timeout
- Timeout: 5 seconds max

**Failure Mode:**
- Timeout → Force transition to Cleanup
- Log warning, continue shutdown

---

#### Phase 5: Cleanup

**Trigger:** After shutdown complete

**Duration:** < 10ms per app

**Actions:**
- App releases all resources
- App closes connections
- App frees memory

**State:** Cleaned Up

**Constraints:**
- All resources released
- No memory leaks
- No dangling threads

**Failure Mode:**
- Cleanup failure → Log error, continue
- Platform continues shutdown

---

### State Transition Table

| From | To | Trigger | Valid |
|------|-----|---------|-------|
| (none) | Registered | Platform startup | Yes |
| Registered | Initialized | First command | Yes |
| Registered | Active | Skipped init (lazy) | Yes |
| Initialized | Active | Init complete | Yes |
| Active | Shutdown | Platform shutdown | Yes |
| Active | Shutdown | Explicit command | Yes |
| Shutdown | Cleanup | Shutdown complete | Yes |
| Cleanup | (none) | Cleanup complete | Yes |

### Invalid Transitions

| From | To | Reason |
|------|-----|--------|
| Registered | Shutdown | Must be Active first |
| Active | Registered | Cannot go backwards |
| Shutdown | Active | Cannot resume after shutdown |
| Cleanup | Any | Cleanup is terminal |

---

## COMMAND EXECUTION LIFECYCLE

### Overview

```
Invoke → Parse → Resolve → Execute → Report → Release
```

### Phase Definitions

#### Phase 1: Invoke

**Trigger:** User enters command

**Duration:** < 1ms

**Actions:**
- Input captured from user
- Command string created
- Execution context established

**State:** Invoked

**Constraints:**
- No validation yet
- No parsing yet
- Raw string only

**Failure Mode:**
- Input capture failure → Return to prompt

---

#### Phase 2: Parse

**Trigger:** After invoke

**Duration:** < 100μs (target), < 500μs (max)

**Actions:**
- Lexer tokenizes input
- Parser builds AST
- Syntax validation

**State:** Parsed

**Constraints:**
- No semantic validation
- No route resolution
- Syntax only

**Failure Mode:**
- Parse error → Return syntax error to user
- Do not proceed to Resolve

---

#### Phase 3: Resolve

**Trigger:** After successful parse

**Duration:** < 50μs (target), < 200μs (max)

**Actions:**
- Resolve app namespace
- Resolve object within app
- Resolve action within object
- Resolve value types
- Bind to handler

**State:** Resolved

**Constraints:**
- No execution
- No state modification
- Binding only

**Failure Mode:**
- Unknown app → Return "unknown app" error
- Unknown object → Return "unknown object" error
- Unknown action → Return "unknown action" error
- Type mismatch → Return "type mismatch" error

---

#### Phase 4: Execute

**Trigger:** After successful resolve

**Duration:** < 1ms (fast), < 5ms (normal), < 50ms (slow)

**Actions:**
- Handler invoked
- Operation performed
- State modified (if applicable)

**State:** Executed

**Constraints:**
- Must respect memory budget
- Must respect latency budget
- Must handle errors gracefully
- Must not panic

**Failure Mode:**
- Execution error → Return error with context
- Timeout → Return timeout error
- Resource exhaustion → Return resource error

---

#### Phase 5: Report

**Trigger:** After execution (success or failure)

**Duration:** < 1ms

**Actions:**
- Result formatted
- Output displayed
- Exit code determined

**State:** Reported

**Constraints:**
- Must always produce output (success or error)
- Must be consistent format
- Must include context on error

**Failure Mode:**
- Output failure → Log error, continue

---

#### Phase 6: Release

**Trigger:** After report

**Duration:** < 100μs

**Actions:**
- Temporary allocations freed
- Execution context released
- Resources returned to pools

**State:** Released

**Constraints:**
- Must free all temporary allocations
- Must not leak memory
- Must return to clean state

**Failure Mode:**
- Release failure → Log warning, continue

---

### State Transition Table

| From | To | Trigger | Valid |
|------|-----|---------|-------|
| (none) | Invoked | User input | Yes |
| Invoked | Parsed | Parse success | Yes |
| Invoked | Reported | Parse failure | Yes |
| Parsed | Resolved | Resolve success | Yes |
| Parsed | Reported | Resolve failure | Yes |
| Resolved | Executed | Execute success | Yes |
| Resolved | Reported | Execute failure | Yes |
| Executed | Reported | Report complete | Yes |
| Reported | Released | Release complete | Yes |
| Released | (none) | Lifecycle complete | Yes |

### Fast Path Optimization

For fast path commands (< 5ms), phases may be optimized:

| Phase | Fast Path | Normal Path |
|-------|-----------|-------------|
| Invoke | Required | Required |
| Parse | Required | Required |
| Resolve | Required | Required |
| Execute | Required | Required |
| Report | Required | Required |
| Release | Optional | Required |

**Fast path may skip Release if no temporary allocations.**

---

## LIFECYCLE HOOKS

### Hook Types

| Hook | When | Purpose |
|------|------|---------|
| `on_register` | During Registration | Custom registration logic |
| `on_init` | During Initialization | Custom init logic |
| `on_activate` | Transition to Active | Prepare for commands |
| `on_command` | Before Execute | Pre-command hook |
| `on_complete` | After Execute | Post-command hook |
| `on_error` | On any error | Error handling |
| `on_shutdown` | During Shutdown | Custom shutdown logic |
| `on_cleanup` | During Cleanup | Custom cleanup logic |

### Hook Registration

Hooks are registered during app registration:

```
App::new()
    .on_register(|ctx| { /* ... */ })
    .on_init(|ctx| { /* ... */ })
    .on_command(|ctx, cmd| { /* ... */ })
    .on_complete(|ctx, result| { /* ... */ })
    .on_error(|ctx, error| { /* ... */ })
    .on_shutdown(|ctx| { /* ... */ })
    .on_cleanup(|ctx| { /* ... */ })
```

### Hook Constraints

1. **No blocking** — Hooks must complete within budget
2. **No panics** — Hooks must handle errors gracefully
3. **No infinite loops** — Hooks must terminate
4. **No side effects** — Hooks must not modify external state (except on_command)

### Hook Execution Order

For a single command:

```
1. on_command (pre-execute)
2. Execute
3. on_complete (post-execute)
4. on_error (if error occurred)
```

---

## LIFECYCLE EVENTS

### Event Types

| Event | Source | Consumers |
|-------|--------|-----------|
| `AppRegistered` | Platform | Logger, Metrics |
| `AppInitialized` | App | Logger, Metrics |
| `AppActivated` | App | Logger |
| `AppShutdown` | Platform | App, Logger |
| `AppCleanedUp` | Platform | Logger |
| `CommandInvoked` | Shell | Logger, Tracer |
| `CommandParsed` | Shell | Tracer |
| `CommandResolved` | Resolver | Tracer |
| `CommandExecuted` | Handler | Logger, Tracer, Metrics |
| `CommandReported` | Shell | Tracer |
| `CommandReleased` | Shell | Tracer |
| `ErrorOccurred` | Any | Logger, Metrics |

### Event Flow

For successful command:

```
CommandInvoked
  → CommandParsed
  → CommandResolved
  → CommandExecuted
  → CommandReported
  → CommandReleased
```

For failed command:

```
CommandInvoked
  → CommandParsed
  → ErrorOccurred (resolve failed)
  → CommandReported
```

---

## LIFECYCLE ERRORS

### Error Categories

| Category | Phase | Recovery |
|----------|-------|----------|
| RegistrationError | Registration | Skip app, continue |
| InitError | Initialization | Return error, mark failed |
| ExecuteError | Execute | Return error, remain Active |
| ShutdownError | Shutdown | Log, force Cleanup |
| CleanupError | Cleanup | Log, continue |

### Error Propagation

```
Error occurs
  → on_error hook called
  → Error wrapped with context
  → Error reported to user
  → Error logged
  → Lifecycle continues
```

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| App State Lifecycle | 30% | 5 phases defined |
| Command Execution Lifecycle | 30% | 6 phases defined |
| Lifecycle Hooks | 25% | 8 hooks defined |
| Lifecycle Events | 25% | 12 events defined |
| Lifecycle Errors | 25% | 5 categories |

**Overall: 27%** — Lifecycle model defined

---

## REFERENCES

- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md) — Canonical budgets
- [LEVIATHAN_CROSS_APP_LAWS.md](../canonical/LEVIATHAN_CROSS_APP_LAWS.md) — Runtime Law, Failure Isolation Law
- [LEVIATHAN_IMPLEMENTATION_RED_LINES.md](../canonical/LEVIATHAN_IMPLEMENTATION_RED_LINES.md) — Forbidden behaviors
