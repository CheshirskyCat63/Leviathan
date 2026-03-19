# LEVIATHAN_PERFORMANCE_TESTING_SAFETY

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Performance Engineers, QA Architects

---

## PERFORMANCE SPECIFICATION

### CPU Budget

#### Idle State

| Component | CPU Usage | Notes |
|-----------|-----------|-------|
| All components | 0% | No background work |
| Config watcher | 0% | Feature-gated, off by default |
| Scheduler | 0% | Only active when tasks scheduled |
| Hint cache | 0% | Lazy initialization |

#### Active State (Interactive)

| Component | CPU Budget | Peak | Notes |
|-----------|------------|------|-------|
| Parser | 0.05% | 0.2% | Per command |
| Resolver | 0.02% | 0.1% | Per command |
| Router | 0.01% | 0.05% | Per command |
| Executor | 0.1% | 0.5% | Depends on command |
| Hint system | 0.3% | 1.0% | When popup active |
| Shell renderer | 0.1% | 0.3% | Terminal updates |
| **Total** | **0.6%** | **2.0%** | **Maximum** |

#### Batch State

| Component | CPU Budget | Notes |
|-----------|------------|-------|
| All components | 100% | Full utilization allowed |
| No hint system | - | Disabled in batch |
| No interactivity | - | No rendering overhead |

---

### Memory Budget

#### Process Memory

| Region | Budget | Notes |
|--------|--------|-------|
| Code | 5 MB | Executable |
| Static data | 1 MB | Constants, statics |
| Heap | 10 MB | Runtime allocations |
| Stack | 1 MB | Default stack size |
| **Total** | **17 MB** | **Maximum** |

#### Heap Breakdown

| Allocator | Budget | Usage |
|-----------|--------|-------|
| Default allocator | 5 MB | General allocations |
| Arena allocator | 2 MB | Parser, AST |
| Pool allocator | 2 MB | Hints, commands |
| Storage allocator | 1 MB | Variables, config |
| **Total** | **10 MB** | |

---

### Allocation Rules

#### RULE-ALLOC-01: No Allocations in Hot Path

**Hot Path:** Command parsing, routing, fast execution

**Allowed:**
- Arena allocations (pre-reserved)
- Pool allocations (pre-allocated)

**Forbidden:**
- Heap allocations via `Box::new`
- `String::new()` in parser
- `Vec::new()` in router
- `HashMap` lookups that trigger allocation

**Implementation:**
```rust
// Pre-allocated arena for parsing
pub struct ParseArena {
    buffer: [u8; PARSE_ARENA_SIZE],
    offset: usize,
}

impl ParseArena {
    pub fn alloc<T>(&mut self, value: T) -> &mut T {
        // Bump allocation from pre-reserved buffer
    }
}
```

---

#### RULE-ALLOC-02: Pool for Fixed-Size Objects

**Objects:**
- `Hint` (fixed size: 256 bytes)
- `Command` (fixed size: 128 bytes)
- `Token` (fixed size: 32 bytes)

**Pool Implementation:**
```rust
pub struct ObjectPool<T: Sized> {
    objects: Box<[UnsafeCell<T>]>,
    free: Vec<usize>,
}

impl<T> ObjectPool<T> {
    pub fn acquire(&mut self) -> PoolRef<T> {
        // Get from free list, no heap allocation
    }
    
    pub fn release(&mut self, index: usize) {
        // Return to free list
    }
}
```

---

#### RULE-ALLOC-03: Arena for Transient Data

**Transient Data:**
- Parsed AST nodes
- Temporary strings
- Resolution intermediate state

**Arena Implementation:**
```rust
pub struct Arena {
    chunks: Vec<ArenaChunk>,
    current: usize,
}

impl Arena {
    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        // Bump allocation, reset after command
    }
    
    pub fn reset(&mut self) {
        // Free all at once, O(1)
    }
}
```

---

### Cache Strategy

#### Hint Cache

**Structure:** LRU cache for prefix → hints

**Size:** 100 entries, ~50KB

**TTL:** 5 minutes

**Hit Rate Target:** > 80%

```rust
pub struct HintCache {
    entries: LruCache<String, CacheEntry>,
    hits: u64,
    misses: u64,
}

pub struct CacheEntry {
    hints: Vec<Hint>,
    created: Instant,
}
```

---

#### Route Cache

**Structure:** Hash map for pattern → route

**Size:** Unlimited (routes are static)

**Hit Rate:** 100% (no dynamic routes)

```rust
pub struct RouteCache {
    routes: HashMap<String, Route>,
}
```

---

#### Symbol Cache

**Structure:** Hash map for variable name → info

**Size:** Scales with variable count

**Invalidation:** On variable set/delete

```rust
pub struct SymbolCache {
    variables: HashMap<String, VariableInfo>,
}
```

---

### Indexing Strategy

#### Variable Index

**Structure:** Hash map, O(1) lookup

**Index Key:** Variable name

**Index Size:** Scales with variable count

**Memory:** ~100 bytes per variable

---

#### Task Index

**Structure:** Binary heap for schedule + hash map for lookup

**Index Key:** Task ID

**Schedule Index:** Min-heap by next run time

**Memory:** ~200 bytes per task

---

#### Command Index

**Structure:** Trie for prefix matching

**Index Key:** Command pattern

**Lookup:** O(k) where k = pattern length

**Memory:** ~50 bytes per command

```rust
pub struct CommandTrie {
    root: TrieNode,
}

pub struct TrieNode {
    children: [Option<Box<TrieNode>>; 256],
    route: Option<Route>,
}
```

---

### Worst-Case Scenarios

#### Scenario 1: Hint Explosion

**Trigger:** Partial match returns thousands of hints

**Mitigation:**
- Limit hints to 100 per query
- Prioritize by relevance
- Cache results

**Worst Case:** 50ms hint generation

---

#### Scenario 2: Variable Storm

**Trigger:** 10,000+ variables defined

**Mitigation:**
- Hash map with good hash function
- Limit variable count (configurable)
- Memory budget enforcement

**Worst Case:** 1ms variable lookup

---

#### Scenario 3: Command Flood

**Trigger:** 1000 commands per second in batch mode

**Mitigation:**
- No hint system in batch
- Arena allocation reset per command
- No interactivity overhead

**Worst Case:** Full CPU utilization (expected)

---

#### Scenario 4: Memory Exhaustion

**Trigger:** Unbounded allocations

**Mitigation:**
- Memory budget enforcement
- Allocation limits per arena/pool
- Graceful degradation

**Worst Case:** Error returned to user

---

## TESTING SPECIFICATION

### Test Categories

#### Category 1: Parser Tests

**Purpose:** Verify grammar correctness

**Coverage:**
- All token types
- All AST node types
- Error recovery
- Edge cases

**Example Tests:**
```
test_parse_simple_command:
  input: "-var.seed.set.42"
  expected: Command { app: "var", object: "seed", action: "set", value: Integer(42) }

test_parse_invalid_identifier:
  input: "-var.123.set"
  expected: ParseError::InvalidIdentifier

test_parse_unterminated_string:
  input: "-var.set.\"hello"
  expected: ParseError::UnterminatedString

test_parse_empty_segment:
  input: "-var..set.42"
  expected: ParseError::EmptySegment
```

---

#### Category 2: Resolver Tests

**Purpose:** Verify symbol resolution

**Coverage:**
- Variable resolution
- Command binding
- Type inference
- Error cases

**Example Tests:**
```
test_resolve_variable:
  setup: { variables: { "seed": 42 } }
  input: "$seed"
  expected: Integer(42)

test_resolve_undefined_variable:
  input: "$undefined"
  expected: ResolveError::UndefinedVariable

test_bind_command:
  setup: { routes: [Route { pattern: "var.seed.set", handler: ... }] }
  input: Command { app: "var", object: "seed", action: "set" }
  expected: BoundCommand { handler: ... }
```

---

#### Category 3: Hint Tests

**Purpose:** Verify hint generation

**Coverage:**
- Context analysis
- Provider selection
- Hint ordering
- Performance

**Example Tests:**
```
test_hint_app_name:
  input: "v"
  context: AppName
  expected: [Hint { text: "var", ... }, Hint { text: "values", ... }]

test_hint_object_name:
  input: "var s"
  context: ObjectName { app: "var" }
  expected: [Hint { text: "seed", ... }, Hint { text: "storage", ... }]

test_hint_performance:
  input: "var seed "
  expected_generation_time: < 50ms
```

---

#### Category 4: Navigation Tests

**Purpose:** Verify keyboard navigation

**Coverage:**
- Arrow keys
- Tab completion
- History navigation
- Popup interaction

**Example Tests:**
```
test_arrow_up_history:
  setup: { history: ["cmd1", "cmd2"] }
  input: ArrowUp
  expected: { input: "cmd2" }

test_tab_accept_hint:
  setup: { popup_visible: true, selected: 0, hints: ["set", "get"] }
  input: Tab
  expected: { input: "...set", popup_visible: false }

test_esc_dismiss_popup:
  setup: { popup_visible: true }
  input: Esc
  expected: { popup_visible: false }
```

---

#### Category 5: Stress Tests

**Purpose:** Verify behavior under extreme load

**Scenarios:**
- 10,000 variables
- 1,000 tasks
- 10,000 commands in batch
- 100 concurrent hints

**Example Tests:**
```
stress_test_variables:
  operation: Create 10,000 variables
  expected_time: < 1 second
  expected_memory: < 5 MB

stress_test_hints:
  operation: Generate hints for 100 concurrent requests
  expected_time_per_request: < 100ms
  expected_total_time: < 5 seconds
```

---

#### Category 6: Performance Tests

**Purpose:** Verify performance budgets

**Metrics:**
- Parse latency
- Resolve latency
- Execute latency
- Hint generation latency
- Memory usage

**Example Tests:**
```
perf_parse_command:
  operation: Parse 1000 commands
  expected_avg_latency: < 100μs
  expected_p99_latency: < 500μs

perf_generate_hints:
  operation: Generate hints for 100 queries
  expected_avg_latency: < 20ms
  expected_p99_latency: < 50ms

perf_memory_usage:
  operation: Run for 1 hour with 1000 variables
  expected_peak_memory: < 15 MB
  expected_memory_growth: 0
```

---

#### Category 7: Overhead Tests

**Purpose:** Verify ≤ 1% overhead law

**Methodology:**
1. Run workload without Leviathan
2. Run workload with Leviathan idle
3. Run workload with Leviathan active
4. Calculate overhead

**Example Tests:**
```
overhead_idle:
  baseline: Run engine simulation for 60 seconds
  with_leviathan: Run engine simulation + idle Leviathan for 60 seconds
  expected_overhead: < 0.1%

overhead_active:
  baseline: Run engine simulation for 60 seconds
  with_leviathan: Run engine simulation + active Leviathan (5 cmd/sec) for 60 seconds
  expected_overhead: < 1.0%
```

---

#### Category 8: Determinism Tests

**Purpose:** Verify reproducible behavior

**Scenarios:**
- Same seed → same random values
- Same commands → same results
- Same input → same output

**Example Tests:**
```
determinism_seed:
  seed: 42
  operation: Generate 100 random values
  run_1: [v1, v2, ..., v100]
  run_2: [v1, v2, ..., v100]
  expected: run_1 == run_2

determinism_commands:
  commands: ["-var.seed.set.42", "-var.seed.get"]
  run_1: [Ok(()), "42"]
  run_2: [Ok(()), "42"]
  expected: run_1 == run_2
```

---

## SAFETY MODEL

### Destructive Actions

#### Definition

**Destructive actions** are operations that:
- Delete data
- Modify state irreversibly
- Affect multiple entities
- Have significant consequences

#### Classification

| Action | Severity | Confirmation |
|--------|----------|--------------|
| Delete variable | Low | None |
| Delete all variables | Medium | Optional |
| Clear storage | High | Required |
| Reset configuration | High | Required |
| Shutdown engine | Critical | Required |

#### Confirmation Protocol

```rust
pub enum ConfirmationLevel {
    None,           // No confirmation needed
    Optional,       // Confirm if flag set
    Required,       // Always confirm
    Critical,       // Confirm with explicit "yes"
}

pub fn confirm_destructive(action: &str, level: ConfirmationLevel) -> Result<bool> {
    match level {
        ConfirmationLevel::None => Ok(true),
        ConfirmationLevel::Optional => {
            if config.confirm_destructive {
                prompt_confirmation(action)
            } else {
                Ok(true)
            }
        }
        ConfirmationLevel::Required => prompt_confirmation(action),
        ConfirmationLevel::Critical => {
            println!("⚠ CRITICAL: {}", action);
            println!("Type 'yes' to confirm:");
            let input = read_line()?;
            Ok(input == "yes")
        }
    }
}
```

---

### Isolation

#### Process Isolation

- Leviathan runs in its own process
- No shared memory with engine
- Communication via adapter only

#### Memory Isolation

- Each app has its own memory namespace
- No direct pointer sharing
- All data passed by value or through protocols

#### State Isolation

- Each app owns its state
- No mutable global state
- State accessed via well-defined APIs

---

### Adapter Safety

#### Engine Isolation

- Adapter wraps all engine types
- No engine types leak to upper layers
- All engine errors translated

#### Error Handling

```rust
impl EngineBinding for SafeAdapter {
    fn entity_exists(&self, id: EntityId) -> Result<bool, EngineError> {
        // Catch engine panics
        std::panic::catch_unwind(|| {
            self.engine.entity_exists(id)
        }).map_err(|_| EngineError::Internal {
            message: "Engine panic".to_string(),
        })?
    }
}
```

#### Resource Management

- Adapter owns engine resources
- Resources freed on adapter drop
- No resource leaks

---

### Unsafe Boundaries

#### Allowed Unsafe

| Location | Reason | Safety Requirement |
|----------|--------|-------------------|
| Arena allocator | Performance | Memory isolated, no aliasing |
| Object pool | Performance | Objects not shared |
| FFI to engine | Integration | Engine is trusted |
| UnsafeCell in pool | Interior mutability | Single-threaded access |

#### Safety Documentation

Every `unsafe` block must have:

```rust
// SAFETY: <why this is safe>
// - <invariant 1>
// - <invariant 2>
// - <how invariants are maintained>
unsafe {
    // unsafe code
}
```

#### Unsafe Audit

**Location:** `docs/UNSAFE_AUDIT.md`

**Review Cycle:** Every release

**Audit Checklist:**
- [ ] All unsafe blocks documented
- [ ] Safety invariants verified
- [ ] No undefined behavior
- [ ] Miri passes (if applicable)

---

### Failure Recovery

#### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Parser error | Immediate | Return error, continue |
| Resolver error | Immediate | Return error, continue |
| Execution error | Immediate | Return error, continue |
| Adapter error | Immediate | Log, return error |
| Engine crash | Adapter detects | Restart adapter, log |
| Memory exhaustion | Allocator detects | Return error, cleanup |
| Deadlock | Timeout detects | Abort, log |

#### Recovery Strategy

```rust
pub fn execute_with_recovery<F, T>(f: F) -> Result<T>
where
    F: FnOnce() -> Result<T>,
{
    match f() {
        Ok(result) => Ok(result),
        Err(e) => {
            log::error!("Execution failed: {:?}", e);
            
            // Attempt recovery
            if let Some(recovery) = e.recovery_hint() {
                log::info!("Recovery hint: {}", recovery);
            }
            
            Err(e)
        }
    }
}
```

---

## FAILURE MODES

### Mode 1: Broken Adapter

**Symptoms:**
- Engine calls fail
- Entity operations return errors
- Adapter reports unhealthy

**Detection:**
- Health check fails
- Error rate exceeds threshold

**Response:**
- Log error
- Return error to user
- Suggest adapter restart

**Recovery:**
- User restarts adapter
- Or restart Leviathan process

---

### Mode 2: Corrupted Config

**Symptoms:**
- Config parse fails
- Invalid values
- Missing required fields

**Detection:**
- Config validation on load
- Runtime validation on use

**Response:**
- Log error with details
- Use default config
- Warn user

**Recovery:**
- User fixes config file
- Or resets to default

---

### Mode 3: Inconsistent Contracts

**Symptoms:**
- Contract verification fails
- Type mismatches
- Version conflicts

**Detection:**
- Contract verification on startup
- Runtime type checks

**Response:**
- Log detailed error
- List conflicting contracts
- Suggest migration

**Recovery:**
- User updates components
- Or pins compatible versions

---

### Mode 4: Hint Explosion

**Symptoms:**
- Hint generation slow
- Memory usage spikes
- UI freezes

**Detection:**
- Hint generation timeout
- Memory usage threshold

**Response:**
- Limit hint count
- Return top N hints
- Log warning

**Recovery:**
- User narrows search
- Or disables hints temporarily

---

### Mode 5: Performance Degradation

**Symptoms:**
- Command latency increases
- Memory usage grows
- CPU usage high

**Detection:**
- Performance monitoring
- Latency thresholds

**Response:**
- Log performance data
- Trigger garbage collection
- Clear caches

**Recovery:**
- Usually automatic
- May require restart

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Performance Specification | 25% | Budgets defined |
| Testing Specification | 25% | Categories defined |
| Safety Model | 25% | Rules defined |
| Failure Modes | 20% | Modes documented |

**Overall: 24%** — Specification complete
