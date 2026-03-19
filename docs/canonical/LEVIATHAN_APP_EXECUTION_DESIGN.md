# LEVIATHAN_APP_EXECUTION_DESIGN

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Canonical Reference

This document provides per-app design specifications. For canonical rules, see:

- **[LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)** — Canonical source for state ownership by app
- **[LEVIATHAN_CROSS_APP_LAWS.md](LEVIATHAN_CROSS_APP_LAWS.md)** — Canonical source for cross-app laws
- **[LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)** — Canonical source for app layer responsibilities
- **[LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md](LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md)** — Canonical source for adapter capabilities (apps using adapters)

**State Ownership Summary (Canonical):**

| App | State Owner | Bound |
|-----|-------------|-------|
| init | None (transient) | N/A |
| contracts | Contract cache | < 100KB |
| schedule | Task queue | < 200KB |
| storage | Key-value store | < 5MB |
| trace | Trace buffer | < 10MB |
| bench | Benchmark data | < 2MB |
| alloc | Allocation stats | < 100KB |
| laws | Law registry | < 100KB |
| determinism | Determinism state | < 200KB |
| bridge | Bridge buffers | < 500KB |

For detailed state ownership rules, see [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md).

---

## APP 1: leviathan-init

### Purpose

Bootstrap Leviathan projects, configurations, and runtime environments. The only app that creates structure; all others operate within existing structure.

### Primary Responsibility

Transform empty state into valid Leviathan project state through file generation, schema validation, and environment verification.

### Inputs

- Project name (string, required)
- Template identifier (string, optional)
- Target path (path, optional, defaults to current directory)
- Force flag (boolean, optional)
- Configuration overrides (key-value pairs, optional)

### Outputs

- Project directory structure
- Configuration files (TOML)
- Schema files (optional)
- Validation report (stdout)
- Exit code (0 = success, non-zero = failure)

### Creates

**File Artifacts:**
- `.leviathan/config.toml` — Project configuration
- `.leviathan/schemas/` — Schema definitions (if templates used)
- `.leviathan/templates/` — Custom templates (if provided)
- `Cargo.toml` — Workspace manifest (for Rust projects)
- `README.md` — Project documentation stub

**Runtime Objects:**
- None (init is one-shot, no persistent runtime objects)

**Validation Outputs:**
- Project structure validation report
- Configuration validity report
- Environment compatibility report

### Must Not Do

- Create global state outside project directory
- Modify files outside project directory without explicit path
- Overwrite existing files without force flag
- Start background processes
- Register system services
- Modify system environment variables
- Create unbounded artifacts
- Generate files larger than 1MB without user confirmation
- Execute arbitrary code from templates
- Access network resources

### Startup Trigger

Explicit command invocation: `-init.project.<name>` or `-init.config`

No automatic startup. Init is purely reactive.

### Runtime Lifecycle

```
invoke:
  User executes -init.project.<name>
  
resolve:
  Parse project name
  Validate name against identifier rules
  Resolve target path
  Resolve template (if specified)
  
prepare:
  Check target directory exists
  Check write permissions
  Load template definition (if any)
  Prepare file generation plan
  
execute:
  Create directory structure
  Generate configuration files
  Generate documentation stubs
  Write schemas (if applicable)
  
report:
  Print created files list
  Print next steps hints
  Print validation status
  
release:
  Close all file handles
  Release template memory
  Exit
```

### Fast Path

**Minimum execution:** `-init.config`

```
resolve: 0.1ms — parse command
prepare: 0.5ms — check directory
execute: 2ms — write config.toml
report: 0.1ms — print status
total: < 3ms
```

No template loading. No project structure creation. Single file output.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (version types)
leviathan-config (config structures)

External:
  None (filesystem only)
```

### Memory Discipline

- **Allocation budget:** 1MB
- **Peak allocation:** During template rendering only
- **No persistent allocations:** All memory released after execution
- **No arena needed:** Single-pass, short-lived
- **No caching:** Each invocation is independent

### Performance Discipline

- **CPU budget:** Unbounded (user-initiated, one-shot)
- **Latency target:** < 100ms for simple init
- **I/O bound:** Disk writes dominate
- **No background work:** Complete and exit

### Idle Behavior

None. Init does not idle. It executes and terminates.

### Scaling Expectation

**Linear with template complexity:**
- Empty template: < 5ms
- Minimal template: < 50ms
- Full template: < 500ms
- Template with large files: User confirmation required

**Explicit failure on:**
- Directory not writable
- Insufficient disk space
- Invalid project name
- Template not found

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Invalid name | resolve phase | Error message, exit 1 |
| Directory exists | prepare phase | Suggest force flag or different path |
| No write permission | prepare phase | Error message, exit 2 |
| Template not found | prepare phase | List available templates, exit 3 |
| Disk full | execute phase | Partial rollback, exit 4 |
| Template error | execute phase | Skip template, warn user |

### Smoke Test

```
Command: -init.project.test_smoke
Expected: Directory "test_smoke" created
Verify: ls test_smoke/.leviathan/config.toml exists
Cleanup: rm -rf test_smoke
Duration: < 100ms
```

### Misdesign Risk

**If init is designed badly:**

- Creates files outside project → filesystem pollution
- Overwrites without warning → data loss
- Starts background services → resource leak
- Accesses network → security vulnerability
- Unbounded file generation → disk exhaustion
- Template code execution → arbitrary code execution
- Global state modification → system instability

---

## APP 2: leviathan-contracts

### Purpose

Verify protocol compliance across all Leviathan components. The enforcement layer for LAW-01: Protocol First.

### Primary Responsibility

Validate that all components honor their declared protocols, detect contract violations, and report version incompatibilities.

### Inputs

- Contract identifier (string, optional)
- Component filter (string, optional)
- Version range (range, optional)
- Strictness level (enum: warn/error/fatal, optional)

### Outputs

- Verification report (stdout)
- Violation list (structured output)
- Compatibility matrix (optional)
- Exit code (0 = all valid, non-zero = violations)

### Creates

**Runtime Objects:**
- Contract registry snapshot (transient)
- Violation log entry (if violations found)

**No persistent artifacts** unless explicitly exported.

### Must Not Do

- Modify any component state
- Register new contracts (read-only)
- Access network resources
- Start background processes
- Modify configuration
- Create files without explicit export
- Perform I/O beyond logging
- Allocate unbounded memory
- Execute component code (static analysis only)

### Startup Trigger

Explicit command: `-contracts.verify` or `-contracts.list`

No automatic startup. Contracts is purely reactive.

### Runtime Lifecycle

```
invoke:
  User executes -contracts.verify
  
resolve:
  Parse contract filter (if any)
  Resolve component registry
  Build contract list to verify
  
prepare:
  Load contract definitions
  Load component implementations
  Build verification plan
  
execute:
  For each contract:
    Load contract schema
    Load component implementation
    Compare signatures
    Check version compatibility
    Record violations
    
report:
  Print verification summary
  Print violation details (if any)
  Print compatibility matrix (if requested)
  
release:
  Release registry snapshot
  Clear verification plan
  Exit
```

### Fast Path

**Minimum execution:** `-contracts.verify.<contract_name>`

```
resolve: 0.1ms — parse contract name
prepare: 1ms — load single contract
execute: 5ms — verify one contract
report: 0.5ms — print result
total: < 10ms
```

No full registry scan. Single contract verification only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (contract definitions, version types)

External:
  None
```

### Memory Discipline

- **Allocation budget:** 5MB
- **Peak allocation:** During full registry scan
- **Transient only:** All allocations released after execution
- **No caching:** Registry reloaded each invocation
- **Bounded by contract count:** Linear with registered contracts

### Performance Discipline

- **CPU budget:** < 50ms for full scan
- **Latency target:** < 10ms for single contract
- **CPU bound:** Signature comparison dominates
- **No I/O after load:** Pure computation

### Idle Behavior

None. Contracts does not idle. It executes and terminates.

### Scaling Expectation

**Linear with contract count:**
- 1 contract: < 10ms
- 10 contracts: < 20ms
- 100 contracts: < 100ms
- 1000 contracts: < 1s

**Explicit failure on:**
- Contract not found
- Component not loaded
- Version incompatibility (at strictness level)

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Contract not found | resolve phase | List available contracts |
| Component not loaded | prepare phase | Skip component, warn |
| Signature mismatch | execute phase | Record violation |
| Version incompatible | execute phase | Record violation |
| Registry corrupted | prepare phase | Error message, exit 1 |

### Smoke Test

```
Command: -contracts.list
Expected: List of registered contracts
Verify: Output contains known contract names
Duration: < 50ms
```

### Misdesign Risk

**If contracts is designed badly:**

- Executes component code → runtime violations
- Modifies component state → side effects
- Unbounded memory during scan → OOM
- Caches stale registry → false positives/negatives
- Accesses network → security risk
- Runs on every command → performance degradation

---

## APP 3: leviathan-schedule

### Purpose

Schedule and manage deferred and recurring task execution. The time-based orchestration layer.

### Primary Responsibility

Manage task lifecycle: registration, scheduling, execution, cancellation, and status tracking.

### Inputs

- Task identifier (string)
- Schedule specification (cron/delay/interval)
- Task handler reference (string)
- Priority (integer, 0-255)
- Configuration overrides (key-value pairs)

### Outputs

- Task status (stdout)
- Execution log (structured output)
- Task list (stdout)
- Exit code (0 = success, non-zero = failure)

### Creates

**Runtime Objects:**
- Task entries (in task registry)
- Timer wheel entries (for scheduled tasks)
- Execution history entries (transient)

**No persistent artifacts** unless explicitly configured.

### Must Not Do

- Execute tasks without explicit schedule/run command
- Run background threads without explicit start
- Access engine state directly
- Modify global state
- Create unbounded task queues
- Schedule tasks without expiration
- Execute tasks with insufficient resources
- Block on task execution indefinitely
- Ignore cancellation signals

### Startup Trigger

Explicit command: `-schedule.task.<name>.run` or `-schedule.task.<name>.schedule.<when>`

No automatic task execution on startup. Schedule is lazy.

### Runtime Lifecycle

```
invoke:
  User executes -schedule.task.<name>.<action>
  
resolve:
  Parse task name
  Parse action (run/schedule/cancel/status)
  Parse schedule spec (if applicable)
  
prepare:
  Load task registry
  Resolve task handler
  Validate schedule spec
  Check resources
  
execute:
  For run:
    Execute task handler
    Record result
  For schedule:
    Create task entry
    Add to timer wheel
  For cancel:
    Remove from timer wheel
    Update status
  For status:
    Query registry
    
report:
  Print task status
  Print execution result (if applicable)
  
release:
  Release handler reference
  Update registry
  Exit
```

### Fast Path

**Minimum execution:** `-schedule.task.<name>.status`

```
resolve: 0.1ms — parse task name
prepare: 0.5ms — load registry entry
execute: 0.1ms — query status
report: 0.1ms — print status
total: < 1ms
```

No task execution. Registry lookup only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (contract definitions)
leviathan-config (task configuration)

External:
  None
```

### Memory Discipline

- **Allocation budget:** 2MB for registry
- **Per-task overhead:** 200 bytes
- **Bounded queue:** Maximum 10,000 tasks
- **Timer wheel:** Fixed size, pre-allocated
- **No unbounded growth:** Explicit limits enforced

### Performance Discipline

- **CPU budget:** < 1% when idle, < 5% when active
- **Scheduling latency:** < 1ms
- **Execution latency:** Depends on task
- **No busy-waiting:** Event-driven scheduling

### Idle Behavior

**Zero background work when no scheduled tasks.**

Timer wheel is dormant. No threads. No polling.

When tasks scheduled:
- Single timer thread (optional)
- Wake on next scheduled time
- Execute and return to idle

### Scaling Expectation

**Linear with task count:**
- 1 task: < 1ms scheduling
- 100 tasks: < 10ms scheduling
- 10,000 tasks: < 100ms scheduling

**Explicit failure on:**
- Task queue full
- Invalid schedule spec
- Handler not found
- Resource exhaustion

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Queue full | prepare phase | Reject with error |
| Invalid schedule | prepare phase | Error message |
| Handler not found | prepare phase | List available handlers |
| Task timeout | execute phase | Cancel, mark failed |
| Resource exhausted | execute phase | Cancel, mark failed |
| Timer error | execute phase | Retry or fail |

### Smoke Test

```
Command: -schedule.task.test.run
Expected: Task executed, status returned
Verify: Output contains "executed" or "completed"
Duration: < 100ms
```

### Misdesign Risk

**If schedule is designed badly:**

- Runs background threads unconditionally → resource leak
- Unbounded task queue → OOM
- No task expiration → memory leak
- Busy-waiting for timers → CPU waste
- Executes tasks on registration → unexpected behavior
- Blocks on task execution → shell unresponsive
- Ignores cancellation → runaway tasks

---

## APP 4: leviathan-storage

### Purpose

Provide persistent and transient key-value storage for Leviathan runtime state.

### Primary Responsibility

Store, retrieve, and manage key-value data with configurable backends and bounded memory usage.

### Inputs

- Key (string)
- Value (any supported type)
- Backend identifier (string, optional)
- Namespace (string, optional)
- TTL (duration, optional)

### Outputs

- Retrieved value (stdout/return)
- Key list (stdout)
- Storage status (stdout)
- Export data (file, optional)

### Creates

**Runtime Objects:**
- In-memory cache (bounded)
- Storage backend instance
- Index structures

**Persistent Artifacts:**
- Storage files (if file backend)
- Index files (if configured)

### Must Not Do

- Store unbounded data without explicit limits
- Access files outside configured paths
- Execute arbitrary code during serialization
- Block indefinitely on I/O
- Lose data on crash (for persistent backends)
- Corrupt data on concurrent access
- Leak sensitive data in logs
- Create world-readable files for sensitive data

### Startup Trigger

Explicit command: `-storage.set.<key>.<value>` or `-storage.get.<key>`

No automatic data loading on startup. Storage is lazy.

### Runtime Lifecycle

```
invoke:
  User executes -storage.<action>.<key>
  
resolve:
  Parse key
  Parse action (set/get/delete/exists/list)
  Parse value (if set)
  Resolve namespace (if specified)
  
prepare:
  Load storage backend
  Validate key format
  Validate value type (if set)
  Check memory budget
  
execute:
  For set:
    Serialize value
    Write to backend
    Update cache
  For get:
    Check cache
    If miss, read from backend
    Deserialize value
  For delete:
    Remove from backend
    Invalidate cache
  For exists:
    Check backend
  For list:
    Enumerate keys
    
report:
  Print value (for get)
  Print status (for set/delete)
  Print key list (for list)
  
release:
  Release backend reference
  Update stats
  Exit
```

### Fast Path

**Minimum execution:** `-storage.get.<key>` (cache hit)

```
resolve: 0.1ms — parse key
prepare: 0.1ms — check cache
execute: 0.1ms — cache lookup
report: 0.1ms — print value
total: < 0.5ms
```

No I/O. Pure memory access.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (serialization contracts)
leviathan-config (storage configuration)

External:
  serde (serialization)
  serde_json (JSON format, optional)
```

### Memory Discipline

- **Allocation budget:** 5MB for cache
- **Per-entry overhead:** 100 bytes + value size
- **Bounded cache:** LRU eviction at limit
- **No unbounded growth:** Explicit limits enforced
- **Value size limit:** 1MB per value

### Performance Discipline

- **CPU budget:** < 0.5% per operation
- **Latency target:** < 1ms for cache hit, < 10ms for cache miss
- **I/O bound:** Disk operations dominate
- **No blocking:** Async I/O for large values

### Idle Behavior

**Zero background work.**

No pre-loading. No background sync. No indexing threads.

Cache is populated on-demand. Persistence is write-through.

### Scaling Expectation

**Linear with key count:**
- 100 keys: < 1ms operations
- 10,000 keys: < 5ms operations
- 1,000,000 keys: < 50ms operations (with index)

**Explicit failure on:**
- Key too long
- Value too large
- Storage quota exceeded
- Backend unavailable

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Key not found | execute phase | Return None, no error |
| Value too large | prepare phase | Reject with error |
| Quota exceeded | execute phase | Trigger eviction or reject |
| Backend unavailable | prepare phase | Return error, suggest retry |
| Serialization error | execute phase | Return error, skip entry |
| Corruption detected | execute phase | Return error, suggest repair |

### Smoke Test

```
Command: -storage.set.test_key.test_value
Expected: "OK" or similar status
Follow-up: -storage.get.test_key
Expected: "test_value"
Cleanup: -storage.delete.test_key
Duration: < 10ms
```

### Misdesign Risk

**If storage is designed badly:**

- Unbounded cache → OOM
- No eviction policy → memory leak
- Blocking I/O → shell unresponsive
- No size limits → disk exhaustion
- World-readable files → security vulnerability
- No crash recovery → data loss
- Serialization of arbitrary types → security vulnerability

---

## APP 5: leviathan-trace

### Purpose

Capture, analyze, and export runtime execution traces for performance analysis and debugging.

### Primary Responsibility

Record execution events, aggregate trace data, and provide analysis and export capabilities.

### Inputs

- Duration (integer, seconds)
- Event filter (string, optional)
- Output format (string, optional)
- Buffer size (integer, optional)

### Outputs

- Trace data (binary/file)
- Analysis report (stdout)
- Timeline visualization (optional)
- Export file (various formats)

### Creates

**Runtime Objects:**
- Trace buffer (ring buffer)
- Event collector
- Analysis engine

**Persistent Artifacts:**
- Trace files (.trace)
- Export files (.json, .csv, etc.)

### Must Not Do

- Trace without explicit start command
- Allocate unbounded trace buffers
- Impact execution performance > 1%
- Store traces in memory indefinitely
- Log sensitive data without filtering
- Block execution for trace writes
- Create world-readable trace files

### Startup Trigger

Explicit command: `-trace.run.<seconds>` or `-trace.start`

No automatic tracing on startup. Trace is opt-in.

### Runtime Lifecycle

```
invoke:
  User executes -trace.run.<seconds>
  
resolve:
  Parse duration
  Parse filter (if any)
  Parse output format (if any)
  
prepare:
  Allocate trace buffer
  Register event hooks
  Start collector
  
execute:
  For duration:
    Collect events
    Write to ring buffer
  Stop collector
  Flush buffer
  
report:
  Generate analysis
  Print summary
  Export (if requested)
  
release:
  Free trace buffer
  Unregister hooks
  Exit
```

### Fast Path

**Minimum execution:** `-trace.status`

```
resolve: 0.1ms — parse command
prepare: 0.1ms — check state
execute: 0.1ms — query status
report: 0.1ms — print status
total: < 0.5ms
```

No tracing. Status check only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (event definitions)
leviathan-config (trace configuration)
leviathan-memory (buffer allocation)

External:
  None
```

### Memory Discipline

- **Allocation budget:** 10MB for trace buffer
- **Ring buffer:** Fixed size, pre-allocated
- **No unbounded growth:** Oldest events discarded
- **Event size limit:** 1KB per event
- **Total event limit:** Configurable

### Performance Discipline

- **CPU budget:** < 1% during tracing
- **Event recording latency:** < 1μs per event
- **No blocking:** Lock-free ring buffer
- **Background flush:** Optional, configurable

### Idle Behavior

**Zero background work when not tracing.**

No pre-allocation. No background threads. No polling.

When tracing:
- Event collection on critical path
- Background flush (optional)
- Stop and release resources

### Scaling Expectation

**Linear with event rate:**
- 1,000 events/sec: < 0.1% overhead
- 100,000 events/sec: < 0.5% overhead
- 1,000,000 events/sec: < 1% overhead

**Explicit failure on:**
- Buffer full (ring buffer wraps)
- Event too large (discard)
- Duration exceeded (stop)

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Buffer full | execute phase | Wrap, discard oldest |
| Event too large | execute phase | Truncate or discard |
| Export failed | report phase | Return error, keep buffer |
| Duration exceeded | execute phase | Stop tracing |
| Filter invalid | prepare phase | Error message, abort |

### Smoke Test

```
Command: -trace.run.1
Expected: Tracing for 1 second
Verify: Output contains "trace completed" or similar
Duration: ~1.1 seconds
```

### Misdesign Risk

**If trace is designed badly:**

- Traces unconditionally → performance impact
- Unbounded buffer → OOM
- Blocking writes → execution stall
- Logs sensitive data → security vulnerability
- No size limits → disk exhaustion
- High overhead → unusable for production
- No filtering → noise in traces

---

## APP 6: leviathan-bench

### Purpose

Execute and manage performance benchmarks for Leviathan components and user-defined operations.

### Primary Responsibility

Run benchmarks, collect metrics, compare against baselines, and detect performance regressions.

### Inputs

- Benchmark identifier (string)
- Iteration count (integer, optional)
- Warmup iterations (integer, optional)
- Baseline identifier (string, optional)
- Output format (string, optional)

### Outputs

- Benchmark results (stdout)
- Comparison report (stdout)
- Regression alerts (stderr)
- Export file (various formats)

### Creates

**Runtime Objects:**
- Benchmark runner
- Statistics collector
- Comparison engine

**Persistent Artifacts:**
- Baseline files (.baseline)
- Report files (.report)

### Must Not Do

- Run benchmarks without explicit command
- Modify system state during benchmarks
- Interfere with other processes
- Allocate unbounded memory during benchmarks
- Run infinite benchmarks
- Suppress error conditions
- Falsify results

### Startup Trigger

Explicit command: `-bench.run.<name>` or `-bench.list`

No automatic benchmarking on startup. Bench is opt-in.

### Runtime Lifecycle

```
invoke:
  User executes -bench.run.<name>
  
resolve:
  Parse benchmark name
  Parse iteration count (if any)
  Parse baseline (if any)
  
prepare:
  Load benchmark definition
  Allocate measurement buffers
  Warmup (if configured)
  
execute:
  For iterations:
    Run benchmark
    Collect metrics
  Compute statistics
  
report:
  Print results
  Compare with baseline (if applicable)
  Alert on regression (if detected)
  
release:
  Free buffers
  Save baseline (if requested)
  Exit
```

### Fast Path

**Minimum execution:** `-bench.list`

```
resolve: 0.1ms — parse command
prepare: 0.5ms — enumerate benchmarks
execute: 0.1ms — build list
report: 0.1ms — print list
total: < 1ms
```

No benchmark execution. Listing only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (metric definitions)
leviathan-config (benchmark configuration)

External:
  None (statistics computed internally)
```

### Memory Discipline

- **Allocation budget:** 5MB per benchmark
- **Per-iteration overhead:** 100 bytes
- **Bounded iterations:** Maximum 10,000,000
- **No unbounded growth:** Explicit limits enforced

### Performance Discipline

- **CPU budget:** Unbounded (benchmarking)
- **Measurement overhead:** < 1% of benchmark time
- **No interference:** Isolated execution
- **Accurate timing:** High-resolution timer

### Idle Behavior

**Zero background work.**

No pre-loading. No background threads. No polling.

Benchmarks run on demand only.

### Scaling Expectation

**Linear with iteration count:**
- 100 iterations: < 100ms (depends on benchmark)
- 10,000 iterations: < 10s (depends on benchmark)
- 1,000,000 iterations: < 1000s (depends on benchmark)

**Explicit failure on:**
- Benchmark not found
- Invalid iteration count
- Timeout exceeded
- Out of memory

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Benchmark not found | resolve phase | List available benchmarks |
| Timeout exceeded | execute phase | Abort, report partial results |
| Out of memory | execute phase | Abort, report error |
| Benchmark crashed | execute phase | Report error, exit 1 |
| Baseline not found | prepare phase | Skip comparison |

### Smoke Test

```
Command: -bench.run.shell_parse (or any available benchmark)
Expected: Benchmark results with latency metrics
Verify: Output contains "avg" or "mean" latency
Duration: < 5 seconds
```

### Misdesign Risk

**If bench is designed badly:**

- Runs unconditionally → resource waste
- Modifies system state → unreliable results
- High measurement overhead → inaccurate results
- Unbounded iterations → never completes
- No timeout → hangs on slow benchmarks
- Suppresses errors → false confidence

---

## APP 7: leviathan-alloc

### Purpose

Configure and monitor memory allocation strategies for Leviathan runtime.

### Primary Responsibility

Manage allocation strategies, track memory usage, detect leaks, and enforce memory budgets.

### Inputs

- Strategy identifier (string)
- Pool configuration (key-value pairs)
- Threshold value (integer)
- Check type (enum: stats/leaks/threshold)

### Outputs

- Allocation statistics (stdout)
- Leak report (stdout)
- Pool status (stdout)
- Configuration status (stdout)

### Creates

**Runtime Objects:**
- Allocator instances (pools, arenas)
- Statistics tracker
- Leak detector

**No persistent artifacts.**

### Must Not Do

- Allocate memory without explicit request
- Modify global allocator without explicit command
- Create unbounded pools
- Leak memory itself
- Access memory outside pools
- Block on allocation
- Hide allocation errors

### Startup Trigger

Explicit command: `-alloc.strategy.get` or `-alloc.stats.show`

No automatic allocation on startup. Alloc is lazy.

### Runtime Lifecycle

```
invoke:
  User executes -alloc.<action>
  
resolve:
  Parse action (strategy/pool/stats/leak/threshold)
  Parse parameters (if any)
  
prepare:
  Load current allocator state
  Validate parameters
  
execute:
  For strategy:
    Query or set strategy
  For pool:
    Create, delete, or list pools
  For stats:
    Collect and aggregate statistics
  For leak:
    Run leak detection
  For threshold:
    Set or check threshold
    
report:
  Print result
  Print warnings (if any)
  
release:
  Update state
  Exit
```

### Fast Path

**Minimum execution:** `-alloc.strategy.get`

```
resolve: 0.1ms — parse command
prepare: 0.1ms — query state
execute: 0.1ms — get strategy
report: 0.1ms — print strategy
total: < 0.5ms
```

No allocation. Query only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (allocation contracts)
leviathan-memory (allocator implementations)

External:
  None
```

### Memory Discipline

- **Self-imposed budget:** 1MB for tracking structures
- **No recursive allocation:** Trackers use pre-allocated memory
- **Bounded tracking:** Maximum 10,000 allocation sites
- **No allocation during reporting:** Pre-compute reports

### Performance Discipline

- **CPU budget:** < 0.1% per operation
- **Allocation overhead:** < 5% with tracking enabled
- **No blocking:** Lock-free tracking
- **Deferred reporting:** Statistics computed on demand

### Idle Behavior

**Zero background work.**

No tracking threads. No background collection. No polling.

Statistics are collected on allocation events only.

### Scaling Expectation

**Linear with allocation count:**
- 1,000 allocations: < 1ms tracking overhead
- 100,000 allocations: < 10ms tracking overhead
- 10,000,000 allocations: < 100ms tracking overhead

**Explicit failure on:**
- Pool exhausted
- Allocation limit exceeded
- Leak threshold exceeded

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Pool exhausted | execute phase | Fallback to system allocator or fail |
| Allocation limit exceeded | execute phase | Reject allocation |
| Leak detected | execute phase | Report, no automatic recovery |
| Invalid strategy | prepare phase | Error message, keep current |
| Pool not found | prepare phase | List available pools |

### Smoke Test

```
Command: -alloc.strategy.get
Expected: Current strategy name (e.g., "system", "arena")
Verify: Output contains strategy name
Duration: < 1ms
```

### Misdesign Risk

**If alloc is designed badly:**

- Allocates memory itself → recursive allocation
- Unbounded tracking → OOM
- High overhead → unusable
- Blocks on allocation → deadlock
- Hides allocation errors → silent corruption
- Modifies global state unconditionally → side effects

---

## APP 8: leviathan-laws

### Purpose

Verify architectural law compliance across all Leviathan components.

### Primary Responsibility

Enforce steel laws, detect violations, and report compliance status.

### Inputs

- Law identifier (string, optional)
- Component filter (string, optional)
- Strictness level (enum: warn/error/fatal, optional)

### Outputs

- Compliance report (stdout)
- Violation list (structured output)
- Law documentation (stdout)
- Exit code (0 = compliant, non-zero = violations)

### Creates

**Runtime Objects:**
- Law registry snapshot (transient)
- Violation log entry (if violations found)

**No persistent artifacts.**

### Must Not Do

- Modify component state
- Register new laws (read-only)
- Execute component code
- Access network resources
- Start background processes
- Create files without explicit export
- Allocate unbounded memory

### Startup Trigger

Explicit command: `-laws.verify` or `-laws.list`

No automatic verification on startup. Laws is opt-in.

### Runtime Lifecycle

```
invoke:
  User executes -laws.verify
  
resolve:
  Parse law filter (if any)
  Parse component filter (if any)
  
prepare:
  Load law definitions
  Load component registry
  Build verification plan
  
execute:
  For each law:
    For each component:
      Check compliance
      Record violations
      
report:
  Print compliance summary
  Print violations (if any)
  
release:
  Release registry snapshot
  Exit
```

### Fast Path

**Minimum execution:** `-laws.list`

```
resolve: 0.1ms — parse command
prepare: 0.5ms — load law list
execute: 0.1ms — enumerate laws
report: 0.1ms — print list
total: < 1ms
```

No verification. Listing only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (law definitions)

External:
  None
```

### Memory Discipline

- **Allocation budget:** 2MB
- **Per-law overhead:** 100 bytes
- **Per-violation overhead:** 200 bytes
- **Bounded violations:** Maximum 10,000 reported

### Performance Discipline

- **CPU budget:** < 100ms for full verification
- **Per-law check:** < 10ms
- **No I/O after load:** Pure computation

### Idle Behavior

**Zero background work.**

No verification threads. No background checks. No polling.

Verification runs on demand only.

### Scaling Expectation

**Linear with component count:**
- 10 components: < 50ms
- 100 components: < 500ms
- 1000 components: < 5s

**Explicit failure on:**
- Law not found
- Component not loaded
- Violation at strictness level

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Law not found | resolve phase | List available laws |
| Component not loaded | prepare phase | Skip component, warn |
| Violation detected | execute phase | Record, continue |
| Registry corrupted | prepare phase | Error, exit 1 |

### Smoke Test

```
Command: -laws.list
Expected: List of 12 steel laws
Verify: Output contains "LAW-01" or similar
Duration: < 10ms
```

### Misdesign Risk

**If laws is designed badly:**

- Executes component code → runtime violations
- Modifies component state → side effects
- Unbounded memory → OOM
- Runs on every command → performance impact
- False positives → developer frustration
- False negatives → architecture drift

---

## APP 9: leviathan-determinism

### Purpose

Verify and ensure deterministic behavior across Leviathan runs.

### Primary Responsibility

Control random seeds, record execution, replay recordings, and verify determinism.

### Inputs

- Seed value (integer)
- Recording path (path)
- Mode (enum: seed/record/replay/verify)
- Comparison paths (path pair)

### Outputs

- Seed value (stdout)
- Verification result (stdout)
- Recording file (binary)
- Comparison report (stdout)

### Creates

**Runtime Objects:**
- Seed manager
- Recording buffer
- Replay engine

**Persistent Artifacts:**
- Recording files (.rec)

### Must Not Do

- Modify execution behavior
- Introduce non-determinism
- Create unbounded recordings
- Access external entropy sources
- Hide non-deterministic sources
- Block execution for recording

### Startup Trigger

Explicit command: `-determinism.seed.set.<value>` or `-determinism.verify`

No automatic seeding on startup. Determinism is opt-in.

### Runtime Lifecycle

```
invoke:
  User executes -determinism.<action>
  
resolve:
  Parse action (seed/record/replay/verify/compare)
  Parse parameters
  
prepare:
  Load seed state (for verify)
  Allocate recording buffer (for record)
  Load recording (for replay/compare)
  
execute:
  For seed:
    Set seed value
  For record:
    Record execution events
  For replay:
    Replay recorded events
  For verify:
    Run twice with same seed
    Compare results
  For compare:
    Load two recordings
    Compare
    
report:
  Print result
  Print discrepancies (if any)
  
release:
  Free buffers
  Save recording (if requested)
  Exit
```

### Fast Path

**Minimum execution:** `-determinism.seed.get`

```
resolve: 0.1ms — parse command
prepare: 0.1ms — query state
execute: 0.1ms — get seed
report: 0.1ms — print seed
total: < 0.5ms
```

No verification. Query only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (event definitions)
leviathan-config (determinism configuration)

External:
  None
```

### Memory Discipline

- **Allocation budget:** 5MB for recording buffer
- **Per-event overhead:** 50 bytes
- **Bounded recording:** Ring buffer with configurable size
- **No unbounded growth:** Oldest events discarded

### Performance Discipline

- **CPU budget:** < 0.5% for recording
- **Recording overhead:** < 1μs per event
- **No blocking:** Lock-free recording
- **Verification overhead:** 2x execution time

### Idle Behavior

**Zero background work.**

No background recording. No polling. No threads.

Recording runs on demand only.

### Scaling Expectation

**Linear with event count:**
- 1,000 events: < 1ms recording overhead
- 100,000 events: < 10ms recording overhead
- 10,000,000 events: < 100ms recording overhead

**Explicit failure on:**
- Recording buffer full
- Replay divergence
- Non-determinism detected

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Buffer full | execute phase | Wrap, discard oldest |
| Replay divergence | execute phase | Report discrepancy |
| Non-determinism | execute phase | Report source |
| Recording corrupted | prepare phase | Error, abort |
| Seed not set | prepare phase | Use default or error |

### Smoke Test

```
Command: -determinism.seed.set.42
Expected: Seed set to 42
Follow-up: -determinism.seed.get
Expected: 42
Duration: < 1ms
```

### Misdesign Risk

**If determinism is designed badly:**

- Introduces non-determinism → verification useless
- Unbounded recording → OOM
- High overhead → unusable
- Blocks execution → deadlock
- Hides non-determinism → false confidence
- Modifies execution → incorrect behavior

---

## APP 10: leviathan-bridge

### Purpose

Interface with external systems and protocols.

### Primary Responsibility

Manage connections to external systems, translate protocols, and handle data exchange.

### Inputs

- Bridge identifier (string)
- Endpoint (URL/path)
- Configuration (key-value pairs)
- Data payload (varies)

### Outputs

- Connection status (stdout)
- Received data (varies)
- Bridge list (stdout)
- Error messages (stderr)

### Creates

**Runtime Objects:**
- Bridge instances (transient)
- Connection pools
- Protocol translators

**No persistent artifacts** unless explicitly configured.

### Must Not Do

- Connect without explicit command
- Execute remote code
- Leak credentials
- Create unbounded connections
- Block indefinitely on network I/O
- Hide connection errors
- Access unauthorized endpoints

### Startup Trigger

Explicit command: `-bridge.connect.<name>` or `-bridge.list`

No automatic connections on startup. Bridge is opt-in.

### Runtime Lifecycle

```
invoke:
  User executes -bridge.<action>.<name>
  
resolve:
  Parse bridge name
  Parse action (connect/disconnect/status/list/send/receive)
  Parse parameters
  
prepare:
  Load bridge configuration
  Validate endpoint
  Check credentials
  
execute:
  For connect:
    Establish connection
  For disconnect:
    Close connection
  For status:
    Query connection state
  For list:
    Enumerate bridges
  For send:
    Serialize data
    Send to endpoint
  For receive:
    Receive from endpoint
    Deserialize data
    
report:
  Print result
  Print errors (if any)
  
release:
  Release resources
  Update state
  Exit
```

### Fast Path

**Minimum execution:** `-bridge.list`

```
resolve: 0.1ms — parse command
prepare: 0.5ms — enumerate bridges
execute: 0.1ms — build list
report: 0.1ms — print list
total: < 1ms
```

No network I/O. Listing only.

### Minimal Dependencies

```
leviathan-core (error types, logging)
leviathan-protocol (bridge contracts)
leviathan-config (bridge configuration)

External:
  (depends on bridge type)
```

### Memory Discipline

- **Allocation budget:** 5MB per bridge
- **Buffer size:** Configurable, default 1MB
- **Connection pool:** Bounded, default 10 connections
- **No unbounded buffers:** Explicit limits enforced

### Performance Discipline

- **CPU budget:** < 1% per operation
- **Network latency:** Depends on bridge type
- **Timeout enforcement:** Configurable, default 30s
- **No blocking:** Async I/O

### Idle Behavior

**Zero background work.**

No background connections. No polling. No threads.

Connections are established on demand only.

### Scaling Expectation

**Linear with connection count:**
- 1 connection: < 100ms establish
- 10 connections: < 1s establish
- 100 connections: < 10s establish

**Explicit failure on:**
- Connection timeout
- Authentication failed
- Endpoint unreachable
- Protocol error

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Connection timeout | execute phase | Error, suggest retry |
| Auth failed | execute phase | Error, check credentials |
| Endpoint unreachable | execute phase | Error, check network |
| Protocol error | execute phase | Error, check data format |
| Buffer overflow | execute phase | Error, increase buffer size |

### Smoke Test

```
Command: -bridge.list
Expected: List of available bridges
Verify: Output contains bridge names
Duration: < 10ms
```

### Misdesign Risk

**If bridge is designed badly:**

- Connects unconditionally → resource leak
- Leaks credentials → security vulnerability
- Unbounded connections → OOM
- Blocks indefinitely → shell unresponsive
- Executes remote code → security vulnerability
- Hides errors → silent failures
- Accesses unauthorized endpoints → security violation

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| App 1: init | 25% | Full card |
| App 2: contracts | 25% | Full card |
| App 3: schedule | 25% | Full card |
| App 4: storage | 25% | Full card |
| App 5: trace | 25% | Full card |
| App 6: bench | 25% | Full card |
| App 7: alloc | 25% | Full card |
| App 8: laws | 25% | Full card |
| App 9: determinism | 25% | Full card |
| App 10: bridge | 25% | Full card |

**Overall: 25%** — All apps documented with full cards
