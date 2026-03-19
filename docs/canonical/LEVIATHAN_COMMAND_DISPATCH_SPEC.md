# LEVIATHAN_COMMAND_DISPATCH_SPEC

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define the complete command dispatch flow from input to execution. This specification ensures no ambiguity in command routing, no hidden dispatch paths, and predictable execution behavior.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_VOCABULARY_FREEZE.md](LEVIATHAN_VOCABULARY_FREEZE.md)
- [LEVIATHAN_LIFECYCLE_SPEC.md](../specs/LIFECYCLE_SPEC.md)
- [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)

---

## Dispatch Overview

### Dispatch Flow

```
Input → Tokenize → Parse → Resolve → Route → Dispatch → Execute → Report
```

### Dispatch Guarantees

| Guarantee | Description |
|-----------|-------------|
| Unambiguous | Each command resolves to exactly one handler |
| Explicit | Dispatch path is explicit and traceable |
| Isolated | Handler failures do not crash platform |
| Bounded | Dispatch completes within latency budget |
| Observable | Dispatch is logged and measurable |

---

## Phase 1: Input Capture

### Scope

Capture raw input from user.

### Input Sources

| Source | Trigger | Format |
|--------|---------|--------|
| Interactive | REPL | String + newline |
| Command mode | `-c` flag | String |
| Batch mode | `-f` flag | File lines |
| CI mode | `--ci` flag | File lines |

### Input Rules

| Rule | Description |
|------|-------------|
| No execution during capture | Input is captured, not executed |
| No validation during capture | Raw string only |
| Bounded input length | Maximum 10KB per command |
| Interruptible | User can cancel input |

### Input State

| State | Owner | Lifetime |
|-------|-------|----------|
| Input buffer | Shell | Until tokenized |
| Cursor position | Shell | During capture |

### Failure Modes

| Failure | Handling |
|---------|----------|
| Input too long | Truncate, warn, continue |
| Input interrupted | Discard, return to prompt |
| EOF | Exit shell |

---

## Phase 2: Tokenization

### Scope

Convert input string to token stream.

### Token Set (Canonical)

**Source:** [LEVIATHAN_VOCABULARY_FREEZE.md](LEVIATHAN_VOCABULARY_FREEZE.md)

| Token | Pattern |
|-------|---------|
| TRIGGER | `-` |
| IDENTIFIER | `[a-zA-Z_][a-zA-Z0-9_]*` |
| DOT | `.` |
| INTEGER | `[0-9]+` |
| FLOAT | `[0-9]+\.[0-9]+` |
| STRING | `"[^"]*"` or `'[^']*'` |
| BOOLEAN | `true` or `false` |
| PATH | `/[^ \t\n]+` |
| SPACE | ` ` |
| EOF | (end of input) |

### Tokenization Rules

| Rule | Description |
|------|-------------|
| Left-to-right | Tokens extracted left to right |
| Greedy matching | Longest match wins |
| No lookahead | Single pass tokenization |
| No backtracking | Fail on invalid token |

### Tokenization Algorithm

```
Input: "-var.seed.set.42"

Position 0: '-' → TRIGGER
Position 1: 'v' → start identifier → "var" → IDENTIFIER
Position 4: '.' → DOT
Position 5: 's' → start identifier → "seed" → IDENTIFIER
Position 9: '.' → DOT
Position 10: 's' → start identifier → "set" → IDENTIFIER
Position 13: '.' → DOT
Position 14: '4' → start integer → "42" → INTEGER
Position 16: (end) → EOF

Output: [TRIGGER, IDENTIFIER("var"), DOT, IDENTIFIER("seed"), DOT, 
         IDENTIFIER("set"), DOT, INTEGER(42), EOF]
```

### Timing Budget

| Metric | Budget |
|--------|--------|
| Target | < 50μs |
| Maximum | < 100μs |

### Failure Modes

| Failure | Handling |
|---------|----------|
| Invalid character | Return syntax error with position |
| Empty segment | Return syntax error (e.g., `-var..set`) |
| Unterminated string | Return syntax error |

---

## Phase 3: Parsing

### Scope

Convert token stream to AST.

### AST Structure

```
Command {
    trigger: '-',
    segments: [
        Segment { type: Identifier, value: "var" },
        Segment { type: Identifier, value: "seed" },
        Segment { type: Identifier, value: "set" },
        Segment { type: Integer, value: 42 }
    ]
}
```

### Parse Rules

| Rule | Description |
|------|-------------|
| Trigger required | First token must be TRIGGER |
| Minimum segments | At least 3 segments (app.object.action) |
| Maximum segments | At most 5 segments (app.object.action.value) |
| Segment types | Determined by position |

### Segment Position Rules

| Position | Name | Required Type |
|----------|------|---------------|
| 0 | App | IDENTIFIER |
| 1 | Object | IDENTIFIER |
| 2 | Action | IDENTIFIER |
| 3 | Value | INTEGER/FLOAT/STRING/BOOLEAN/PATH |
| 4 | Extra | (forbidden) |

### Parse Algorithm

```
Input: Token stream

1. Expect TRIGGER
   - If not TRIGGER: error "not a Leviathan command"
   
2. Expect IDENTIFIER (app)
   - If not IDENTIFIER: error "expected app name"
   
3. Expect DOT
   - If not DOT: error "expected '.' after app"
   
4. Expect IDENTIFIER (object)
   - If not IDENTIFIER: error "expected object name"
   
5. Expect DOT
   - If not DOT: error "expected '.' after object"
   
6. Expect IDENTIFIER (action)
   - If not IDENTIFIER: error "expected action name"
   
7. If next is DOT:
   - Expect value token
   - If EOF: error "expected value after '.'"
   
8. Expect EOF
   - If not EOF: error "unexpected tokens"

Output: Command AST
```

### Timing Budget

| Metric | Budget |
|--------|--------|
| Target | < 50μs |
| Maximum | < 100μs |

### Failure Modes

| Failure | Handling |
|---------|----------|
| Missing trigger | Return "not a Leviathan command" |
| Missing app | Return "expected app name" |
| Missing object | Return "expected object name" |
| Missing action | Return "expected action name" |
| Too many segments | Return "command too long" |

---

## Phase 4: Resolution

### Scope

Resolve command to handler.

### Resolution Steps

```
1. Resolve app
   - Lookup app in app registry
   - If not found: error "unknown app"
   
2. Resolve object
   - Lookup object in app's object registry
   - If not found: error "unknown object"
   
3. Resolve action
   - Lookup action in object's action registry
   - If not found: error "unknown action"
   
4. Resolve handler
   - Get handler for action
   - If not found: error "no handler"
   
5. Validate value
   - Check value type against action signature
   - If mismatch: error "type mismatch"
```

### Resolution Table

| Command | App | Object | Action | Handler |
|---------|-----|--------|--------|---------|
| `-var.seed.get` | var | seed | get | var_seed_get |
| `-var.seed.set.42` | var | seed | set | var_seed_set |
| `-contracts.list` | contracts | (default) | list | contracts_list |
| `-trace.run.60` | trace | run | (default) | trace_run |

### Resolution Rules

| Rule | Description |
|------|-------------|
| Exact match | Command must match exactly one route |
| No wildcards | No pattern matching in routes |
| No fallback | If no match, error |
| Case sensitive | Commands are case sensitive |

### Ambiguity Prevention

| Situation | Prevention |
|-----------|------------|
| Multiple apps with same name | Registration fails if duplicate |
| Multiple objects with same name | Registration fails if duplicate |
| Multiple actions with same name | Registration fails if duplicate |
| Overlapping routes | Registration fails if overlap |

### Timing Budget

| Metric | Budget |
|--------|--------|
| Target | < 50μs |
| Maximum | < 200μs |

### Failure Modes

| Failure | Handling |
|---------|----------|
| Unknown app | Return error with available apps |
| Unknown object | Return error with available objects |
| Unknown action | Return error with available actions |
| Type mismatch | Return error with expected type |
| No handler | Return internal error |

---

## Phase 5: Routing

### Scope

Route resolved command to handler.

### Route Table Structure

```
RouteTable {
    routes: {
        "var.seed.get": Route {
            handler: var_seed_get_handler,
            metadata: { app: "var", object: "seed", action: "get" }
        },
        "var.seed.set": Route {
            handler: var_seed_set_handler,
            metadata: { app: "var", object: "seed", action: "set" }
        },
        ...
    }
}
```

### Route Registration

| When | Action |
|------|--------|
| Phase 3: Shell Init | Apps register routes |
| Registration | Route added to table |
| Conflict | Registration fails, error logged |

### Route Lookup

| Step | Action |
|------|--------|
| 1 | Build route key from command |
| 2 | Lookup in route table |
| 3 | Return handler and metadata |

### Routing Rules

| Rule | Description |
|------|-------------|
| O(1) lookup | Route table is hash map |
| No dynamic routing | Routes are static after registration |
| No middleware bypass | Middleware always executed |

### Timing Budget

| Metric | Budget |
|--------|--------|
| Target | < 10μs |
| Maximum | < 50μs |

---

## Phase 6: Dispatch

### Scope

Execute middleware chain and invoke handler.

### Middleware Chain

```
Pre-middleware:
  1. Logging middleware (log command)
  2. Validation middleware (validate command)
  3. Auth middleware (check permissions, if applicable)
  
Handler:
  Execute command handler
  
Post-middleware:
  1. Error middleware (handle errors)
  2. Logging middleware (log result)
```

### Dispatch Algorithm

```
Input: Handler, Command, Context

1. Execute pre-middleware
   For each middleware in chain:
     result = middleware.pre(command, context)
     If result is error:
       Skip to error handling
       
2. Execute handler
   result = handler(command, context)
   
3. Execute post-middleware
   For each middleware in chain (reverse order):
     middleware.post(result, context)
     
4. Return result
```

### Dispatch Rules

| Rule | Description |
|------|-------------|
| Sequential | Middleware executed sequentially |
| Fail-fast | Pre-middleware failure stops dispatch |
| Error isolation | Handler error caught and handled |
| Timeout | Handler has timeout budget |

### Timing Budget

| Metric | Budget |
|--------|--------|
| Middleware overhead | < 100μs |
| Handler timeout | 5ms (fast) / 50ms (normal) / 500ms (slow) |

---

## Phase 7: Execution

### Scope

Execute handler logic.

### Handler Contract

| Responsibility | Description |
|----------------|-------------|
| Execute operation | Perform the command's operation |
| Return result | Return success or error |
| Respect budget | Complete within latency budget |
| No panics | Handle errors gracefully |
| No side effects | Only modify owned state |

### Execution Rules

| Rule | Description |
|------|-------------|
| Single handler | Exactly one handler per command |
| No recursion | Handler cannot call itself |
| No dispatch | Handler cannot dispatch other commands |
| Bounded time | Handler must respect timeout |

### Execution Context

| Context | Description |
|---------|-------------|
| Command | The command being executed |
| State | Handler's state (owned) |
| Services | Access to platform services |
| Logger | Logging interface |

### Failure Modes

| Failure | Handling |
|---------|----------|
| Handler panic | Catch panic, return error |
| Handler timeout | Cancel, return timeout error |
| Handler error | Return error with context |
| Resource exhaustion | Return resource error |

---

## Phase 8: Reporting

### Scope

Format and display result.

### Result Format

| Result | Format |
|--------|--------|
| Success | Value or "OK" |
| Error | Error message with context |

### Output Rules

| Rule | Description |
|------|-------------|
| Always output | Every command produces output |
| Consistent format | Output format is consistent |
| Error context | Errors include context and suggestion |
| Exit code | Exit code reflects result |

### Exit Codes (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 3 | Configuration error |
| 4 | Runtime error |
| 5 | Adapter error |
| 6 | Not found |
| 7 | Permission denied |
| 8 | Resource exhausted |
| 9 | Timeout |
| 10 | Cancelled |

---

## Dispatch Timing Summary

### End-to-End Budget

| Phase | Target | Maximum |
|-------|--------|---------|
| Input capture | 1ms | 5ms |
| Tokenization | 50μs | 100μs |
| Parsing | 50μs | 100μs |
| Resolution | 50μs | 200μs |
| Routing | 10μs | 50μs |
| Dispatch | 100μs | 500μs |
| Execution | 1ms | 5ms (fast) |
| Reporting | 100μs | 1ms |
| **Total (fast path)** | **< 3ms** | **< 5ms** |

---

## Dispatch Guarantees

### Guarantee 1: Unambiguous Routing

**Statement:** Each command resolves to exactly one handler.

**Mechanism:**
- Route registration fails on duplicate
- Route lookup returns exactly one handler
- No wildcard routing

**Violation:** Multiple handlers for same command.

**Consequence:** PR rejected, architecture violation.

---

### Guarantee 2: Explicit Dispatch Path

**Statement:** Dispatch path is explicit and traceable.

**Mechanism:**
- All routes registered at startup
- Dispatch logged (if enabled)
- No dynamic routing

**Violation:** Hidden dispatch paths.

**Consequence:** Debugging impossible, architecture violation.

---

### Guarantee 3: Isolated Failure

**Statement:** Handler failures do not crash platform.

**Mechanism:**
- Panics caught and converted to errors
- Errors returned to user
- Platform continues after error

**Violation:** Handler panic crashes platform.

**Consequence:** Critical bug, must fix.

---

### Guarantee 4: Bounded Execution

**Statement:** Dispatch completes within latency budget.

**Mechanism:**
- Timeout on handler execution
- Timeout on middleware
- Measurement and alerting

**Violation:** Dispatch exceeds budget.

**Consequence:** Performance regression, must fix.

---

### Guarantee 5: Observable Dispatch

**Statement:** Dispatch is logged and measurable.

**Mechanism:**
- Command logged before execution
- Result logged after execution
- Timing measured

**Violation:** Dispatch not logged.

**Consequence:** Cannot debug, cannot measure.

---

## Forbidden Dispatch Patterns

### Pattern 1: Dynamic Routing

**Definition:** Routes determined at runtime based on state.

**Example:**
```
if state.mode == "advanced" {
    route to advanced_handler
} else {
    route to basic_handler
}
```

**Forbidden Reason:** Ambiguous, unpredictable.

**Alternative:** Explicit routes for each mode.

---

### Pattern 2: Recursive Dispatch

**Definition:** Handler dispatches another command.

**Example:**
```
fn handler(cmd) {
    dispatch("-other.command")  // Forbidden
}
```

**Forbidden Reason:** Unbounded execution, stack overflow.

**Alternative:** Call handler function directly.

---

### Pattern 3: Dispatch in Middleware

**Definition:** Middleware dispatches commands.

**Example:**
```
fn middleware(cmd) {
    dispatch("-log.command")  // Forbidden
}
```

**Forbidden Reason:** Hidden dispatch, unpredictable.

**Alternative:** Middleware logs directly.

---

### Pattern 4: Unbounded Dispatch

**Definition:** Dispatch without timeout.

**Example:**
```
fn dispatch(cmd) {
    handler(cmd)  // No timeout
}
```

**Forbidden Reason:** Can hang forever.

**Alternative:** Dispatch with timeout.

---

## Pass/Fail Interpretation

### Dispatch Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Route uniqueness | No duplicate routes | Duplicate routes |
| Dispatch timing | Within budget | Exceeds budget |
| Error isolation | Errors caught | Errors crash platform |
| Observability | Dispatch logged | Dispatch not logged |
| Ambiguity check | No ambiguous routes | Ambiguous routes |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Dispatch Overview | 30% | Flow and guarantees |
| Phase 1-8 | 35% | All phases detailed |
| Timing Summary | 30% | Budgets defined |
| Guarantees | 35% | 5 guarantees |
| Forbidden Patterns | 30% | 4 patterns |
| Pass/Fail | 25% | Compliance tests |

**Overall: 31%** — Command dispatch specification complete
