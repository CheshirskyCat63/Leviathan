# LEVIATHAN_GOLDEN_PATH_VAR_SET

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Implementation Leads

---

## Purpose of This Golden Path

This document describes the complete vertical flow of a single command from input to completion. The chosen command is:

```
-var.seed.set.42
```

This is the **golden path** — the primary success scenario that every implementation must support correctly, efficiently, and safely.

### Why This Path

1. **Simplest state-modifying command** — Tests full stack
2. **No external dependencies** — Pure internal operation
3. **Deterministic** — Same input, same output
4. **Fast** — Must complete in < 5ms
5. **Observable** — State change is verifiable
6. **Fundamental** — Variable management is core functionality

---

## Entry Variants

### Variant 1: Interactive Mode

```
$ leviathan
leviathan> -var.seed.set.42
OK
leviathan>
```

**Context:** User in REPL, types command, receives response.

---

### Variant 2: Command Mode

```
$ leviathan -c "-var.seed.set.42"
OK
```

**Context:** Single command execution, immediate exit.

---

### Variant 3: Batch Mode

```
$ cat script.lv
-var.seed.set.42
$ leviathan -f script.lv
OK
```

**Context:** Command in script file, batch execution.

---

### Variant 4: Nested in Expression

```
leviathan> -var.seed.set.$other_var
OK
```

**Context:** Variable interpolation in value position.

---

## Layer-by-Layer Flow

### Layer 1: Input Layer

**Responsibility:** Capture user input

**Entry State:**
- Shell waiting for input
- Input buffer empty
- Cursor at position 0

**Process:**
```
1. User types: '-'
   - Buffer: "-"
   - Cursor: 1
   - No hint triggered (trigger character)

2. User types: 'v'
   - Buffer: "-v"
   - Cursor: 2
   - Hint triggered: AppName hints

3. User types: 'a', 'r'
   - Buffer: "-var"
   - Cursor: 4
   - Hints narrow to "var"

4. User types: '.'
   - Buffer: "-var."
   - Cursor: 5
   - Context changes to ObjectName

5. User types: 's', 'e', 'e', 'd'
   - Buffer: "-var.seed"
   - Cursor: 9
   - Hints narrow to "seed"

6. User types: '.'
   - Buffer: "-var.seed."
   - Cursor: 10
   - Context changes to ActionName

7. User types: 's', 'e', 't'
   - Buffer: "-var.seed.set"
   - Cursor: 13
   - Hints narrow to "set"

8. User types: '.'
   - Buffer: "-var.seed.set."
   - Cursor: 14
   - Context changes to Value

9. User types: '4', '2'
   - Buffer: "-var.seed.set.42"
   - Cursor: 16
   - No hints (value position)

10. User types: Enter
    - Buffer submitted
    - Command begins execution
```

**Exit State:**
- Buffer: "-var.seed.set.42"
- Submitted to parser
- Input layer complete

**Latency Budget:** < 1ms per keystroke

---

### Layer 2: Lexer Layer

**Responsibility:** Convert string to token stream

**Entry State:**
- Input string: "-var.seed.set.42"
- Lexer initialized
- Position: 0

**Process:**
```
Position 0: '-'
  → Token: TRIGGER
  → Advance to position 1

Position 1: 'v'
  → Start identifier
  → Scan until '.' or end
  → Found: "var"
  → Token: IDENTIFIER("var")
  → Advance to position 4

Position 4: '.'
  → Token: DOT
  → Advance to position 5

Position 5: 's'
  → Start identifier
  → Scan until '.' or end
  → Found: "seed"
  → Token: IDENTIFIER("seed")
  → Advance to position 9

Position 9: '.'
  → Token: DOT
  → Advance to position 10

Position 10: 's'
  → Start identifier
  → Scan until '.' or end
  → Found: "set"
  → Token: IDENTIFIER("set")
  → Advance to position 13

Position 13: '.'
  → Token: DOT
  → Advance to position 14

Position 14: '4'
  → Start number
  → Scan until non-digit
  → Found: "42"
  → Parse as integer: 42
  → Token: INTEGER(42)
  → Advance to position 16

Position 16: End
  → Token: EOF
```

**Exit State:**
- Token stream: [TRIGGER, IDENTIFIER("var"), DOT, IDENTIFIER("seed"), DOT, IDENTIFIER("set"), DOT, INTEGER(42), EOF]
- Lexer complete

**Latency Budget:** < 100μs

---

### Layer 3: Parser Layer

**Responsibility:** Convert token stream to AST

**Entry State:**
- Token stream from lexer
- Parser initialized
- AST empty

**Process:**
```
1. Expect TRIGGER
   - Found: TRIGGER
   - Mark as command start

2. Expect IDENTIFIER (app)
   - Found: IDENTIFIER("var")
   - AST: Command { app: "var", ... }

3. Expect DOT
   - Found: DOT
   - Continue chain

4. Expect IDENTIFIER (object)
   - Found: IDENTIFIER("seed")
   - AST: Command { app: "var", object: "seed", ... }

5. Expect DOT
   - Found: DOT
   - Continue chain

6. Expect IDENTIFIER (action)
   - Found: IDENTIFIER("set")
   - AST: Command { app: "var", object: "seed", action: "set", ... }

7. Expect DOT
   - Found: DOT
   - Continue chain

8. Expect VALUE
   - Found: INTEGER(42)
   - AST: Command { app: "var", object: "seed", action: "set", value: Integer(42) }

9. Expect EOF
   - Found: EOF
   - Parsing complete
```

**Exit State:**
- AST: Command {
    app: "var",
    object: "seed",
    action: "set",
    value: Integer(42)
  }
- Parser complete

**Latency Budget:** < 100μs

---

### Layer 4: Resolver Layer

**Responsibility:** Resolve AST to executable command

**Entry State:**
- AST from parser
- Resolver initialized
- Symbol table: (empty or existing variables)
- Route table: (registered routes)

**Process:**
```
1. Resolve app: "var"
   - Lookup in route table
   - Found: var app registered
   - Route: var.*

2. Resolve object: "seed"
   - Lookup in var app objects
   - Found: seed object exists
   - Route: var.seed.*

3. Resolve action: "set"
   - Lookup in var.seed actions
   - Found: set action exists
   - Route: var.seed.set
   - Handler: var_seed_set_handler

4. Resolve value: 42
   - Type check against action signature
   - Expected: Integer
   - Found: Integer(42)
   - Type matches

5. Build command
   - Route: var.seed.set
   - Handler: var_seed_set_handler
   - Arguments: [Integer(42)]
```

**Exit State:**
- Command: {
    route: "var.seed.set",
    handler: var_seed_set_handler,
    args: [42]
  }
- Resolver complete

**Latency Budget:** < 50μs

---

### Layer 5: Router Layer

**Responsibility:** Dispatch command to handler

**Entry State:**
- Command from resolver
- Router initialized
- Handler registered

**Process:**
```
1. Extract route
   - Route: "var.seed.set"

2. Lookup handler
   - Found: var_seed_set_handler
   - Handler type: Sync

3. Prepare context
   - Current state: { seed: 0 (default) }
   - Arguments: [42]

4. Call handler
   - handler(context, args)
```

**Exit State:**
- Handler invoked
- Router complete

**Latency Budget:** < 10μs

---

### Layer 6: Handler Layer (Var App)

**Responsibility:** Execute command logic

**Entry State:**
- Context: { seed: 0 }
- Arguments: [42]
- Handler: var_seed_set_handler

**Process:**
```
1. Validate arguments
   - Count: 1
   - Type: Integer
   - Range: any valid i64
   - Value: 42
   - Validation: PASS

2. Get current state
   - Current seed: 0
   - Store for potential undo

3. Update state
   - New seed: 42
   - State: { seed: 42 }

4. Record history (optional)
   - Operation: SET
   - Key: seed
   - Old: 0
   - New: 42

5. Build result
   - Status: OK
   - Previous: 0
```

**Exit State:**
- State updated: { seed: 42 }
- Result: OK
- Handler complete

**Latency Budget:** < 1ms

---

### Layer 7: Storage Layer

**Responsibility:** Persist state change

**Entry State:**
- State: { seed: 42 }
- Storage backend: memory (default)

**Process:**
```
1. Locate storage
   - Backend: memory
   - Namespace: "var"

2. Update key
   - Key: "seed"
   - Value: 42
   - TTL: none

3. Update index
   - Key index updated

4. Update cache
   - Cache entry: seed → 42
```

**Exit State:**
- Storage updated
- Cache updated
- Storage complete

**Latency Budget:** < 100μs

---

### Layer 8: Output Layer

**Responsibility:** Format and display result

**Entry State:**
- Result: OK
- Previous: 0
- Output destination: stdout

**Process:**
```
1. Determine output format
   - Mode: interactive
   - Format: text

2. Format result
   - Template: "{status}"
   - Result: "OK"

3. Write to output
   - Destination: stdout
   - Content: "OK\n"
```

**Exit State:**
- Output displayed
- Output layer complete

**Latency Budget:** < 100μs

---

## Token Resolution Path

### Token Resolution Order

```
1. TRIGGER
   - Meaning: Start of Leviathan command
   - Action: Switch to command mode
   - No lookup needed

2. IDENTIFIER("var")
   - Meaning: Application name
   - Action: Lookup in app registry
   - Resolution: App "var" found

3. IDENTIFIER("seed")
   - Meaning: Object within app
   - Action: Lookup in var objects
   - Resolution: Object "seed" found

4. IDENTIFIER("set")
   - Meaning: Action on object
   - Action: Lookup in seed actions
   - Resolution: Action "set" found

5. INTEGER(42)
   - Meaning: Value for action
   - Action: Type check
   - Resolution: Type matches
```

### Resolution Failures

| Token | Failure | Error |
|-------|---------|-------|
| "var" | App not found | "Unknown app: var" |
| "seed" | Object not found | "Unknown object: seed" |
| "set" | Action not found | "Unknown action: set" |
| 42 | Type mismatch | "Expected Integer, got ..." |

---

## Hint Expansion Points

### Point 1: After "var"

**Context:** AppName

**Trigger:** User types space or pauses

**Hints Generated:**
```
var       Variable management
values    Value operations
```

**Provider:** AppHintProvider

**Latency:** < 10ms

---

### Point 2: After "var."

**Context:** ObjectName { app: "var" }

**Trigger:** Dot or space

**Hints Generated:**
```
seed      Random seed
threshold Threshold value
mode      Operating mode
```

**Provider:** VarHintProvider

**Latency:** < 10ms

---

### Point 3: After "var.seed."

**Context:** ActionName { app: "var", object: "seed" }

**Trigger:** Dot or space

**Hints Generated:**
```
set<value>  Set seed value
get         Get current seed
reset       Reset to default
```

**Provider:** VarHintProvider

**Latency:** < 10ms

---

### Point 4: After "var.seed.set."

**Context:** Value { app: "var", object: "seed", action: "set" }

**Trigger:** Dot or space

**Hints Generated:**
```
<integer>  Any integer value
```

**Provider:** TypeHintProvider

**Latency:** < 5ms

---

## Ownership Transitions

### Transition 1: Input → Lexer

**Ownership:** Input string

**Before:** Shell owns input buffer
**After:** Lexer borrows input string

**Transfer:** Borrow (no copy)

---

### Transition 2: Lexer → Parser

**Ownership:** Token stream

**Before:** Lexer owns tokens
**After:** Parser owns tokens (moved)

**Transfer:** Move

---

### Transition 3: Parser → Resolver

**Ownership:** AST

**Before:** Parser owns AST
**After:** Resolver borrows AST

**Transfer:** Borrow

---

### Transition 4: Resolver → Router

**Ownership:** Command

**Before:** Resolver owns command
**After:** Router owns command (moved)

**Transfer:** Move

---

### Transition 5: Router → Handler

**Ownership:** Execution context

**Before:** Router owns context
**After:** Handler borrows context

**Transfer:** Borrow

---

### Transition 6: Handler → Storage

**Ownership:** State

**Before:** Handler borrows state
**After:** Handler modifies state (borrowed)

**Transfer:** Borrow (mutable)

---

### Transition 7: Storage → Output

**Ownership:** Result

**Before:** Handler owns result
**After:** Output borrows result

**Transfer:** Borrow

---

## Runtime Steps

### Step 1: Input Capture

```
Duration: < 1ms
CPU: < 0.1%
Memory: +16 bytes (input buffer)
```

---

### Step 2: Lexing

```
Duration: < 100μs
CPU: < 0.01%
Memory: +256 bytes (token array)
```

---

### Step 3: Parsing

```
Duration: < 100μs
CPU: < 0.01%
Memory: +128 bytes (AST node)
```

---

### Step 4: Resolution

```
Duration: < 50μs
CPU: < 0.01%
Memory: +64 bytes (command struct)
```

---

### Step 5: Routing

```
Duration: < 10μs
CPU: < 0.001%
Memory: 0 bytes (borrow)
```

---

### Step 6: Execution

```
Duration: < 1ms
CPU: < 0.1%
Memory: +32 bytes (state update)
```

---

### Step 7: Storage

```
Duration: < 100μs
CPU: < 0.01%
Memory: +64 bytes (cache entry)
```

---

### Step 8: Output

```
Duration: < 100μs
CPU: < 0.01%
Memory: +3 bytes (output string)
```

---

### Total

```
Duration: < 2ms
CPU: < 0.2%
Memory: +627 bytes
```

---

## Memory Touch Points

### Touch Point 1: Input Buffer

**Location:** Shell layer
**Size:** 16 bytes (input string)
**Lifetime:** Command duration
**Deallocated:** After command complete

---

### Touch Point 2: Token Array

**Location:** Lexer layer
**Size:** 256 bytes (9 tokens)
**Lifetime:** Parse duration
**Deallocated:** After AST created

---

### Touch Point 3: AST Node

**Location:** Parser layer
**Size:** 128 bytes (Command node)
**Lifetime:** Resolution duration
**Deallocated:** After command built

---

### Touch Point 4: Command Struct

**Location:** Resolver layer
**Size:** 64 bytes (route + args)
**Lifetime:** Execution duration
**Deallocated:** After execution

---

### Touch Point 5: State Entry

**Location:** Storage layer
**Size:** 32 bytes (key + value)
**Lifetime:** Until cleared
**Deallocated:** On variable delete

---

### Touch Point 6: Cache Entry

**Location:** Storage layer
**Size:** 64 bytes (key + value + metadata)
**Lifetime:** Until evicted
**Deallocated:** On cache eviction

---

### Total Memory Impact

| Allocation | Size | Lifetime |
|------------|------|----------|
| Input buffer | 16 B | Temporary |
| Token array | 256 B | Temporary |
| AST node | 128 B | Temporary |
| Command struct | 64 B | Temporary |
| State entry | 32 B | Persistent |
| Cache entry | 64 B | Cached |
| **Total** | **560 B** | **Mixed** |

---

## Failure Points

### Failure Point 1: Invalid Syntax

**Location:** Lexer/Parser
**Trigger:** Malformed input
**Example:** `-var..seed.set.42`
**Error:** ParseError::EmptySegment
**Recovery:** Return error, no state change

---

### Failure Point 2: Unknown App

**Location:** Resolver
**Trigger:** App not registered
**Example:** `-unknown.seed.set.42`
**Error:** ResolveError::UnknownApp
**Recovery:** Return error, no state change

---

### Failure Point 3: Unknown Object

**Location:** Resolver
**Trigger:** Object not found in app
**Example:** `-var.unknown.set.42`
**Error:** ResolveError::UnknownObject
**Recovery:** Return error, no state change

---

### Failure Point 4: Unknown Action

**Location:** Resolver
**Trigger:** Action not found on object
**Example:** `-var.seed.unknown.42`
**Error:** ResolveError::UnknownAction
**Recovery:** Return error, no state change

---

### Failure Point 5: Type Mismatch

**Location:** Resolver
**Trigger:** Value type doesn't match signature
**Example:** `-var.seed.set."abc"`
**Error:** ResolveError::TypeMismatch
**Recovery:** Return error, no state change

---

### Failure Point 6: Handler Failure

**Location:** Handler
**Trigger:** Exception in handler
**Example:** Internal error
**Error:** ExecutionError::HandlerFailed
**Recovery:** Return error, state unchanged

---

### Failure Point 7: Storage Failure

**Location:** Storage
**Trigger:** Cannot persist state
**Example:** Out of memory
**Error:** StorageError::WriteFailed
**Recovery:** Return error, state unchanged

---

### Failure Point 8: Output Failure

**Location:** Output
**Trigger:** Cannot write to stdout
**Example:** Pipe broken
**Error:** OutputError::WriteFailed
**Recovery:** Log error, continue

---

## Success Criteria

### Functional Criteria

1. **Command executes** — No errors
2. **State changes** — Seed value becomes 42
3. **Result returned** — "OK" displayed
4. **State persists** — Subsequent get returns 42

---

### Performance Criteria

1. **Latency** — < 5ms total
2. **CPU** — < 1% during execution
3. **Memory** — < 1KB allocated
4. **No leaks** — Memory freed after command

---

### Safety Criteria

1. **No panics** — All errors handled
2. **No corruption** — State consistent
3. **No side effects** — Only seed modified
4. **Atomic** — Either succeeds or no change

---

### Observability Criteria

1. **Logged** — Operation logged (if enabled)
2. **Measurable** — Timing recorded
3. **Debuggable** — Error messages clear
4. **Auditable** — State change traceable

---

## Metrics to Measure

### Latency Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Total latency | < 5ms | End-to-end timing |
| Parse latency | < 100μs | Lexer + Parser |
| Resolve latency | < 50μs | Resolver |
| Execute latency | < 1ms | Handler |
| Storage latency | < 100μs | Storage |

---

### Resource Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| CPU usage | < 1% | During execution |
| Memory allocated | < 1KB | Total allocations |
| Memory freed | = allocated | After completion |
| Peak memory | < 1KB | During execution |

---

### Correctness Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Parse success | 100% | Valid input parses |
| Resolve success | 100% | Valid commands resolve |
| Execute success | 100% | Valid commands execute |
| State correct | 100% | State matches expected |

---

### Reliability Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| No panics | 100% | Zero panics |
| No leaks | 100% | Memory stable |
| No corruption | 100% | State consistent |
| Error handling | 100% | All errors caught |

---

## Why This Path Is Chosen First

### Rationale

1. **Minimal Complexity**
   - No external dependencies
   - No network I/O
   - No async operations
   - Simple state model

2. **Maximum Coverage**
   - Tests all layers
   - Tests state modification
   - Tests parsing
   - Tests execution

3. **Easy to Verify**
   - Deterministic output
   - Observable state
   - Simple assertions
   - Fast feedback

4. **Foundation for Others**
   - Variable system needed by other features
   - Pattern reusable for other commands
   - Infrastructure tested

5. **Performance Baseline**
   - Sets performance expectations
   - Establishes measurement methodology
   - Defines success criteria

---

## Implementation Order

### Phase 1: Core Infrastructure

1. Lexer
2. Parser
3. Resolver
4. Router

**Test:** Parse and resolve `-var.seed.set.42`

---

### Phase 2: Variable App

1. Var app registration
2. Seed object
3. Set action
4. Get action

**Test:** Execute `-var.seed.set.42` and verify

---

### Phase 3: Storage

1. Memory storage backend
2. Variable persistence
3. Cache layer

**Test:** State persists after command

---

### Phase 4: Shell Integration

1. REPL loop
2. Input handling
3. Output formatting

**Test:** Interactive execution works

---

### Phase 5: Performance

1. Optimize fast path
2. Reduce allocations
3. Measure and verify

**Test:** Latency < 5ms

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Purpose | 25% | Defined |
| Entry Variants | 25% | 4 variants |
| Layer-by-Layer Flow | 35% | 8 layers detailed |
| Token Resolution Path | 25% | Resolution defined |
| Hint Expansion Points | 25% | 4 points |
| Ownership Transitions | 25% | 7 transitions |
| Runtime Steps | 30% | 8 steps |
| Memory Touch Points | 30% | 6 points |
| Failure Points | 30% | 8 points |
| Success Criteria | 25% | 4 categories |
| Metrics to Measure | 30% | 4 categories |
| Why This Path | 25% | 5 reasons |
| Implementation Order | 25% | 5 phases |

**Overall: 28%** — Golden path fully defined
