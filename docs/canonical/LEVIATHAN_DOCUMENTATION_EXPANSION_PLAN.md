# LEVIATHAN_DOCUMENTATION_EXPANSION_PLAN

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Documentation Leads

---

## DOCUMENTATION PACK OVERVIEW

### Current State

**Existing canonical documents (17):**
- LEVIATHAN_00_VISION.md
- LEVIATHAN_01_STEEL_LAWS.md
- LEVIATHAN_02_PLATFORM_MAP.md
- LEVIATHAN_03_PROTOCOL_MODEL.md
- LEVIATHAN_04_ADAPTER_BOUNDARY.md
- LEVIATHAN_05_LANGUAGE_MODEL.md
- LEVIATHAN_06_SHELL_AND_HINTS.md
- LEVIATHAN_07_PERF_BUDGET.md
- LEVIATHAN_08_TEST_STRATEGY.md
- LEVIATHAN_09_RELEASE_LEVELS.md
- LEVIATHAN_10_SECURITY_AND_SAFETY.md
- LEVIATHAN_ARCHITECTURE_DEEP.md
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_DEPENDENCY_MODEL.md
- LEVIATHAN_LANGUAGE_SHELL_INTERNALS.md
- LEVIATHAN_PERFORMANCE_TESTING_SAFETY.md
- LEVIATHAN_CRITICAL_ANALYSIS.md

**Newly created (3):**
- LEVIATHAN_APP_EXECUTION_DESIGN.md
- LEVIATHAN_PLATFORM_STARTUP.md
- LEVIATHAN_CROSS_APP_LAWS.md

**Total: 20 canonical documents**

---

## NEW DOCUMENTS REQUIRED

### Category 1: App Execution Specs

---

#### Document: `docs/apps/specs/INIT_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-init

**Status:** Required Now

**Outline:**
```
1. Execution Context
   - Invocation modes
   - Environment requirements
   - Prerequisite checks

2. Execution Phases
   - Phase 1: Validation
   - Phase 2: Preparation
   - Phase 3: Generation
   - Phase 4: Verification

3. Fast Path Definition
   - Minimum viable execution
   - Latency budget
   - Memory budget

4. Failure Modes
   - Detection points
   - Recovery strategies
   - Rollback procedures

5. Test Requirements
   - Smoke tests
   - Integration tests
   - Edge cases
```

---

#### Document: `docs/apps/specs/CONTRACTS_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-contracts

**Status:** Required Now

**Outline:**
```
1. Contract Registry Model
   - Registration protocol
   - Lookup protocol
   - Versioning protocol

2. Verification Pipeline
   - Input validation
   - Signature comparison
   - Version checking
   - Result aggregation

3. Fast Path Definition
   - Single contract verification
   - Registry lookup
   - Result caching

4. Failure Modes
   - Contract not found
   - Version mismatch
   - Registry corruption

5. Test Requirements
```

---

#### Document: `docs/apps/specs/SCHEDULE_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-schedule

**Status:** Required Now

**Outline:**
```
1. Task Model
   - Task definition
   - Task lifecycle
   - Task states

2. Scheduler Architecture
   - Timer wheel design
   - Priority queue
   - Cancellation handling

3. Execution Pipeline
   - Registration
   - Scheduling
   - Execution
   - Cleanup

4. Fast Path Definition
   - Status query
   - Immediate execution

5. Failure Modes
   - Queue overflow
   - Handler failure
   - Timeout

6. Test Requirements
```

---

#### Document: `docs/apps/specs/STORAGE_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-storage

**Status:** Required Now

**Outline:**
```
1. Storage Model
   - Key-value model
   - Namespace model
   - TTL model

2. Backend Architecture
   - Memory backend
   - File backend
   - Backend selection

3. Cache Design
   - LRU eviction
   - Cache invalidation
   - Cache coherency

4. Fast Path Definition
   - Cache hit path
   - Read path
   - Write path

5. Failure Modes
   - Key not found
   - Quota exceeded
   - Backend failure

6. Test Requirements
```

---

#### Document: `docs/apps/specs/TRACE_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-trace

**Status:** Required Now

**Outline:**
```
1. Trace Model
   - Event types
   - Event format
   - Event filtering

2. Buffer Design
   - Ring buffer
   - Overflow handling
   - Flush strategy

3. Collection Pipeline
   - Event capture
   - Event serialization
   - Event storage

4. Fast Path Definition
   - Status query
   - Start/stop

5. Failure Modes
   - Buffer overflow
   - Export failure
   - Filter error

6. Test Requirements
```

---

#### Document: `docs/apps/specs/BENCH_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-bench

**Status:** Required Now

**Outline:**
```
1. Benchmark Model
   - Benchmark definition
   - Iteration model
   - Warmup model

2. Measurement Pipeline
   - Timing
   - Statistics
   - Comparison

3. Result Format
   - Metrics
   - Reports
   - Exports

4. Fast Path Definition
   - List benchmarks
   - Status query

5. Failure Modes
   - Benchmark not found
   - Timeout
   - Out of memory

6. Test Requirements
```

---

#### Document: `docs/apps/specs/ALLOC_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-alloc

**Status:** Required Now

**Outline:**
```
1. Allocator Model
   - Strategy types
   - Pool model
   - Arena model

2. Tracking System
   - Allocation tracking
   - Statistics collection
   - Leak detection

3. Configuration
   - Strategy selection
   - Pool sizing
   - Threshold setting

4. Fast Path Definition
   - Strategy query
   - Stats query

5. Failure Modes
   - Pool exhausted
   - Allocation limit
   - Leak detected

6. Test Requirements
```

---

#### Document: `docs/apps/specs/LAWS_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-laws

**Status:** Required Now

**Outline:**
```
1. Law Model
   - Law definitions
   - Law categories
   - Law severity

2. Verification Pipeline
   - Component scan
   - Law check
   - Violation recording

3. Reporting
   - Compliance report
   - Violation details
   - Remediation hints

4. Fast Path Definition
   - Law list
   - Single law check

5. Failure Modes
   - Law not found
   - Component not loaded
   - Violation detected

6. Test Requirements
```

---

#### Document: `docs/apps/specs/DETERMINISM_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-determinism

**Status:** Required Now

**Outline:**
```
1. Determinism Model
   - Seed management
   - Recording model
   - Replay model

2. Verification Pipeline
   - Dual execution
   - State comparison
   - Divergence detection

3. Recording Format
   - Event format
   - Serialization
   - Compression

4. Fast Path Definition
   - Seed query
   - Seed set

5. Failure Modes
   - Non-determinism
   - Recording corruption
   - Replay divergence

6. Test Requirements
```

---

#### Document: `docs/apps/specs/BRIDGE_EXECUTION_SPEC.md`

**Purpose:** Detailed execution specification for leviathan-bridge

**Status:** Required Now

**Outline:**
```
1. Bridge Model
   - Bridge types
   - Connection model
   - Protocol model

2. Connection Management
   - Connection pool
   - Timeout handling
   - Reconnection

3. Data Exchange
   - Serialization
   - Protocol translation
   - Error handling

4. Fast Path Definition
   - Bridge list
   - Status query

5. Failure Modes
   - Connection failed
   - Timeout
   - Protocol error

6. Test Requirements
```

---

### Category 2: Lifecycle Specs

---

#### Document: `docs/specs/LIFECYCLE_SPEC.md`

**Purpose:** Define lifecycle phases for all components

**Status:** Required Now

**Outline:**
```
1. Component Lifecycle
   - Registration
   - Initialization
   - Active
   - Shutdown
   - Cleanup

2. State Transitions
   - Valid transitions
   - Invalid transitions
   - Transition guards

3. Lifecycle Hooks
   - Pre-init
   - Post-init
   - Pre-shutdown
   - Post-shutdown

4. Error Handling
   - Init failure
   - Runtime failure
   - Shutdown failure
```

---

#### Document: `docs/specs/STARTUP_SEQUENCE_SPEC.md`

**Purpose:** Define exact startup sequence for platform

**Status:** Required Now

**Outline:**
```
1. Bootstrap Sequence
   - Phase 0: Process start
   - Phase 1: Argument parsing
   - Phase 2: Logging init
   - Phase 3: Core init
   - Phase 4: Shell init
   - Phase 5: App registration
   - Phase 6: Ready state

2. Timing Budgets
   - Per-phase budget
   - Total budget
   - Measurement points

3. Failure Handling
   - Per-phase failures
   - Recovery strategies
   - Rollback procedures

4. Verification
   - Health checks
   - Smoke tests
   - Diagnostic commands
```

---

#### Document: `docs/specs/SHUTDOWN_SEQUENCE_SPEC.md`

**Purpose:** Define exact shutdown sequence for platform

**Status:** Next

**Outline:**
```
1. Shutdown Triggers
   - User exit
   - Signal handling
   - Error condition
   - External request

2. Shutdown Sequence
   - Phase 1: Stop input
   - Phase 2: Flush operations
   - Phase 3: Shutdown apps
   - Phase 4: Shutdown core
   - Phase 5: Release resources

3. Timing Budgets
   - Per-phase budget
   - Total budget
   - Timeout handling

4. Failure Handling
   - Shutdown timeout
   - Resource leak
   - Cleanup failure
```

---

### Category 3: Fast-Path Specs

---

#### Document: `docs/specs/FAST_PATH_SPEC.md`

**Purpose:** Define fast-path requirements for all components

**Status:** Required Now

**Outline:**
```
1. Fast Path Definition
   - What qualifies as fast path
   - Latency requirements
   - Memory requirements

2. Fast Path Catalog
   - Per-component fast paths
   - Per-command fast paths
   - Fast path examples

3. Fast Path Implementation
   - Design patterns
   - Common optimizations
   - Pitfalls to avoid

4. Fast Path Testing
   - Latency tests
   - Memory tests
   - Regression tests
```

---

### Category 4: Failure Docs

---

#### Document: `docs/failures/FAILURE_MODES.md`

**Purpose:** Comprehensive catalog of failure modes

**Status:** Required Now

**Outline:**
```
1. Failure Categories
   - Input failures
   - Execution failures
   - Resource failures
   - External failures

2. Failure Catalog
   - Per-component failures
   - Failure symptoms
   - Failure detection
   - Failure recovery

3. Failure Handling
   - Error propagation
   - State recovery
   - User notification

4. Failure Testing
   - Failure injection
   - Recovery testing
   - Resilience testing
```

---

#### Document: `docs/failures/RECOVERY_STRATEGIES.md`

**Purpose:** Define recovery strategies for each failure mode

**Status:** Next

**Outline:**
```
1. Recovery Principles
   - Graceful degradation
   - State preservation
   - User notification

2. Recovery Catalog
   - Per-failure recovery
   - Automatic recovery
   - Manual recovery

3. Recovery Testing
   - Recovery verification
   - State consistency
   - Idempotency
```

---

### Category 5: Smoke Docs

---

#### Document: `docs/tests/SMOKE_TEST_SPEC.md`

**Purpose:** Define smoke test requirements for all components

**Status:** Required Now

**Outline:**
```
1. Smoke Test Definition
   - What qualifies as smoke test
   - Time budget
   - Coverage requirements

2. Smoke Test Catalog
   - Per-component smoke tests
   - Platform smoke tests
   - Integration smoke tests

3. Smoke Test Execution
   - Execution order
   - Pass/fail criteria
   - Reporting format

4. Smoke Test Automation
   - CI integration
   - Result tracking
   - Trend analysis
```

---

### Category 6: Performance Discipline Docs

---

#### Document: `docs/perf/PERFORMANCE_DISCIPLINE.md`

**Purpose:** Define performance discipline for all components

**Status:** Required Now

**Outline:**
```
1. Performance Laws
   - CPU budget
   - Memory budget
   - Latency budget

2. Performance Patterns
   - Fast path patterns
   - Caching patterns
   - Lazy evaluation

3. Performance Anti-Patterns
   - Common mistakes
   - How to detect
   - How to fix

4. Performance Testing
   - Benchmark requirements
   - Regression testing
   - Profiling guidelines
```

---

#### Document: `docs/perf/OVERHEAD_BUDGET.md`

**Purpose:** Define overhead budget allocation

**Status:** Required Now

**Outline:**
```
1. Overhead Budget
   - Total budget: 1%
   - Per-component allocation
   - Measurement methodology

2. Overhead Tracking
   - Continuous monitoring
   - Regression detection
   - Alerting thresholds

3. Overhead Optimization
   - Optimization strategies
   - Trade-off decisions
   - Acceptance criteria
```

---

### Category 7: Memory Discipline Docs

---

#### Document: `docs/memory/MEMORY_DISCIPLINE.md`

**Purpose:** Define memory discipline for all components

**Status:** Required Now

**Outline:**
```
1. Memory Laws
   - Bounded allocations
   - No unbounded growth
   - Explicit limits

2. Memory Patterns
   - Arena allocation
   - Pool allocation
   - Stack allocation

3. Memory Anti-Patterns
   - Common leaks
   - How to detect
   - How to fix

4. Memory Testing
   - Leak detection
   - Budget enforcement
   - Stress testing
```

---

#### Document: `docs/memory/ALLOCATION_STRATEGIES.md`

**Purpose:** Define allocation strategies for different scenarios

**Status:** Next

**Outline:**
```
1. Strategy Selection
   - When to use system allocator
   - When to use arena
   - When to use pool

2. Strategy Implementation
   - Arena design
   - Pool design
   - Hybrid approaches

3. Strategy Testing
   - Performance testing
   - Correctness testing
   - Stress testing
```

---

## DOCUMENT PRIORITY

### Required Now (Phase 1)

These documents are required before implementation begins:

1. `docs/apps/specs/INIT_EXECUTION_SPEC.md`
2. `docs/apps/specs/CONTRACTS_EXECUTION_SPEC.md`
3. `docs/apps/specs/SCHEDULE_EXECUTION_SPEC.md`
4. `docs/apps/specs/STORAGE_EXECUTION_SPEC.md`
5. `docs/specs/LIFECYCLE_SPEC.md`
6. `docs/specs/STARTUP_SEQUENCE_SPEC.md`
7. `docs/specs/FAST_PATH_SPEC.md`
8. `docs/failures/FAILURE_MODES.md`
9. `docs/tests/SMOKE_TEST_SPEC.md`
10. `docs/perf/PERFORMANCE_DISCIPLINE.md`
11. `docs/perf/OVERHEAD_BUDGET.md`
12. `docs/memory/MEMORY_DISCIPLINE.md`

**Total: 12 documents**

---

### Next (Phase 2)

These documents deepen the specification:

1. `docs/apps/specs/TRACE_EXECUTION_SPEC.md`
2. `docs/apps/specs/BENCH_EXECUTION_SPEC.md`
3. `docs/apps/specs/ALLOC_EXECUTION_SPEC.md`
4. `docs/apps/specs/LAWS_EXECUTION_SPEC.md`
5. `docs/apps/specs/DETERMINISM_EXECUTION_SPEC.md`
6. `docs/apps/specs/BRIDGE_EXECUTION_SPEC.md`
7. `docs/specs/SHUTDOWN_SEQUENCE_SPEC.md`
8. `docs/failures/RECOVERY_STRATEGIES.md`
9. `docs/memory/ALLOCATION_STRATEGIES.md`

**Total: 9 documents**

---

### Later (Phase 3)

These documents add depth and examples:

1. `docs/examples/BASIC_USAGE.md`
2. `docs/examples/ADVANCED_USAGE.md`
3. `docs/examples/INTEGRATION_EXAMPLES.md`
4. `docs/guides/MIGRATION_GUIDE.md`
5. `docs/guides/TROUBLESHOOTING.md`
6. `docs/guides/PERFORMANCE_TUNING.md`

**Total: 6 documents**

---

## DOCUMENT STATUS TRACKING

### Canonical Documents

| Document | Status | Completion |
|----------|--------|------------|
| LEVIATHAN_00_VISION.md | ✓ Created | 15% |
| LEVIATHAN_01_STEEL_LAWS.md | ✓ Created | 15% |
| LEVIATHAN_02_PLATFORM_MAP.md | ✓ Created | 15% |
| LEVIATHAN_03_PROTOCOL_MODEL.md | ✓ Created | 15% |
| LEVIATHAN_04_ADAPTER_BOUNDARY.md | ✓ Created | 15% |
| LEVIATHAN_05_LANGUAGE_MODEL.md | ✓ Created | 15% |
| LEVIATHAN_06_SHELL_AND_HINTS.md | ✓ Created | 17% |
| LEVIATHAN_07_PERF_BUDGET.md | ✓ Created | 17% |
| LEVIATHAN_08_TEST_STRATEGY.md | ✓ Created | 17% |
| LEVIATHAN_09_RELEASE_LEVELS.md | ✓ Created | 18% |
| LEVIATHAN_10_SECURITY_AND_SAFETY.md | ✓ Created | 17% |
| LEVIATHAN_ARCHITECTURE_DEEP.md | ✓ Created | 20% |
| LEVIATHAN_BINARY_RUNTIME_MODEL.md | ✓ Created | 20% |
| LEVIATHAN_DEPENDENCY_MODEL.md | ✓ Created | 20% |
| LEVIATHAN_LANGUAGE_SHELL_INTERNALS.md | ✓ Created | 22% |
| LEVIATHAN_PERFORMANCE_TESTING_SAFETY.md | ✓ Created | 24% |
| LEVIATHAN_CRITICAL_ANALYSIS.md | ✓ Created | 25% |
| LEVIATHAN_APP_EXECUTION_DESIGN.md | ✓ Created | 25% |
| LEVIATHAN_PLATFORM_STARTUP.md | ✓ Created | 24% |
| LEVIATHAN_CROSS_APP_LAWS.md | ✓ Created | 25% |

---

### Required Now Documents

| Document | Status | Priority |
|----------|--------|----------|
| INIT_EXECUTION_SPEC.md | Pending | P0 |
| CONTRACTS_EXECUTION_SPEC.md | Pending | P0 |
| SCHEDULE_EXECUTION_SPEC.md | Pending | P0 |
| STORAGE_EXECUTION_SPEC.md | Pending | P0 |
| LIFECYCLE_SPEC.md | Pending | P0 |
| STARTUP_SEQUENCE_SPEC.md | Pending | P0 |
| FAST_PATH_SPEC.md | Pending | P0 |
| FAILURE_MODES.md | Pending | P0 |
| SMOKE_TEST_SPEC.md | Pending | P0 |
| PERFORMANCE_DISCIPLINE.md | Pending | P0 |
| OVERHEAD_BUDGET.md | Pending | P0 |
| MEMORY_DISCIPLINE.md | Pending | P0 |

---

## DOCUMENTATION GAPS

### Gaps Remaining After This Pass

1. **Implementation Details**
   - No implementation-level documentation
   - No code-level documentation
   - No API documentation (intentional)

2. **Examples**
   - No usage examples
   - No integration examples
   - No troubleshooting examples

3. **User Guides**
   - No user-facing documentation
   - No tutorials
   - No quick-start guides

4. **Operational Docs**
   - No deployment documentation
   - No monitoring documentation
   - No maintenance documentation

---

## CRITICAL AMBIGUITIES

### Must Resolve Before Implementation

1. **Adapter Instantiation**
   - How are adapters loaded? (Static vs dynamic)
   - When are adapters instantiated? (Startup vs on-demand)
   - How are adapter failures handled?

2. **App State Management**
   - Where is app state stored? (In-process vs external)
   - How is state shared? (If at all)
   - How is state persisted? (If at all)

3. **Error Propagation**
   - Exact error types and hierarchy
   - Error context requirements
   - Error recovery protocol

4. **Command Routing**
   - Exact routing algorithm
   - Route priority resolution
   - Route conflict handling

5. **Hint Generation**
   - Exact hint provider interface
   - Hint caching strategy
   - Hint invalidation protocol

6. **Memory Allocation**
   - Exact allocator interface
   - Pool sizing strategy
   - Arena reset policy

7. **Thread Model**
   - Which components need threads?
   - Thread pool configuration?
   - Thread safety requirements?

8. **Configuration Loading**
   - When is config loaded?
   - How is config validated?
   - How is config reloaded?

---

## RECOMMENDED FIRST NEW DOCS

### Immediate Priority (Create Next)

1. **`docs/specs/LIFECYCLE_SPEC.md`**
   - Defines component lifecycle
   - Blocks implementation of any component

2. **`docs/specs/STARTUP_SEQUENCE_SPEC.md`**
   - Defines exact boot sequence
   - Blocks platform integration

3. **`docs/tests/SMOKE_TEST_SPEC.md`**
   - Defines acceptance criteria
   - Blocks any implementation work

---

## RECOMMENDED FIRST DOCS TO DEEPEN

### Deepen Immediately

1. **`docs/canonical/LEVIATHAN_03_PROTOCOL_MODEL.md`**
   - Add exact protocol definitions
   - Add version negotiation details
   - Add migration patterns

2. **`docs/canonical/LEVIATHAN_05_LANGUAGE_MODEL.md`**
   - Add complete grammar specification
   - Add error code definitions
   - Add edge case handling

3. **`docs/canonical/LEVIATHAN_07_PERF_BUDGET.md`**
   - Add exact measurement methodology
   - Add regression thresholds
   - Add performance test specifications

---

## RECOMMENDED FIRST NEW DOCS TO CREATE

### Immediate Priority (Create Next Session)

1. **`docs/specs/LIFECYCLE_SPEC.md`**
   - Why: Defines how every component transitions through states
   - Blocks: All component implementation
   - Time: ~2 hours
   - Completion target: 20%

2. **`docs/specs/STARTUP_SEQUENCE_SPEC.md`**
   - Why: Defines exact boot sequence with millisecond budgets
   - Blocks: Platform integration testing
   - Time: ~2 hours
   - Completion target: 20%

3. **`docs/tests/SMOKE_TEST_SPEC.md`**
   - Why: Defines acceptance criteria for every component
   - Blocks: Any implementation verification
   - Time: ~3 hours
   - Completion target: 25%

---

## RECOMMENDED FIRST DOCS TO DEEPEN IMMEDIATELY

### Deepen in Current Session or Next

1. **`docs/canonical/LEVIATHAN_03_PROTOCOL_MODEL.md`**
   - Current: 15%
   - Target: 30%
   - Add: Exact protocol definitions, version negotiation, migration patterns
   - Why: Protocols are foundation for all inter-component communication

2. **`docs/canonical/LEVIATHAN_05_LANGUAGE_MODEL.md`**
   - Current: 15%
   - Target: 30%
   - Add: Complete grammar specification, error codes, edge cases
   - Why: Language is primary user interface

3. **`docs/canonical/LEVIATHAN_07_PERF_BUDGET.md`**
   - Current: 17%
   - Target: 35%
   - Add: Measurement methodology, regression thresholds, test specs
   - Why: Performance is non-negotiable constraint

---

## DOCUMENTATION GAPS THAT REMAIN AFTER THIS PASS

### Technical Gaps

1. **Implementation-Level Documentation**
   - No code-level documentation (intentional at this stage)
   - No API documentation (intentional)
   - No inline documentation specs

2. **Example Documentation**
   - No usage examples
   - No integration examples
   - No troubleshooting examples

3. **User-Facing Documentation**
   - No user guides
   - No tutorials
   - No quick-start guides

### Process Gaps

1. **Operational Documentation**
   - No deployment documentation
   - No monitoring documentation
   - No maintenance documentation

2. **Contribution Documentation**
   - No contribution guidelines
   - No code review checklist
   - No PR template

3. **Release Documentation**
   - No changelog (will be generated)
   - No release notes template
   - No upgrade guide

### Intentional Gaps

These gaps are intentional for this phase:

1. **No Implementation Details** — Documentation is architecture-level, not code-level
2. **No User Documentation** — Target audience is senior engineers, not end users
3. **No Marketing Content** — Pure technical documentation

---

## CRITICAL AMBIGUITIES THAT MUST BE RESOLVED BEFORE IMPLEMENTATION

### Architecture Ambiguities

1. **Adapter Instantiation Model**
   - **Ambiguity:** How are adapters loaded and instantiated?
   - **Options:**
     - Static: Compiled into binary
     - Dynamic: Loaded from shared library
     - Hybrid: Static by default, dynamic optional
   - **Impact:** Affects deployment, testing, security
   - **Resolution Required:** Before adapter implementation
   - **Recommendation:** Static for v1.0, dynamic for future

2. **App State Management**
   - **Ambiguity:** Where is app state stored and how is it shared?
   - **Options:**
     - In-process: Each app owns its state
     - Shared: Common state store
     - External: State in storage app
   - **Impact:** Affects memory model, concurrency, testing
   - **Resolution Required:** Before any app implementation
   - **Recommendation:** In-process, explicit sharing via protocols

3. **Error Propagation Model**
   - **Ambiguity:** Exact error types and propagation rules
   - **Options:**
     - Single error type with variants
     - Error trait with multiple types
     - Error codes with messages
   - **Impact:** Affects all components, API design
   - **Resolution Required:** Before core implementation
   - **Recommendation:** Single error enum in core, app-specific errors convert to core

---

### Interface Ambiguities

4. **Command Routing Algorithm**
   - **Ambiguity:** How are commands matched to handlers?
   - **Options:**
     - Exact match only
     - Prefix match with fallback
     - Pattern match with priorities
   - **Impact:** Affects shell performance, user experience
   - **Resolution Required:** Before shell implementation
   - **Recommendation:** Exact match with command groups

5. **Hint Provider Interface**
   - **Ambiguity:** Exact interface for hint providers
   - **Options:**
     - Sync trait with generate() method
     - Async trait for slow providers
     - Event-based with callbacks
   - **Impact:** Affects hint system performance
   - **Resolution Required:** Before hint implementation
   - **Recommendation:** Sync trait, async optional via feature flag

6. **Memory Allocator Interface**
   - **Ambiguity:** How do apps request specific allocators?
   - **Options:**
     - Global allocator only
     - Per-app allocator configuration
     - Per-allocation-type allocator selection
   - **Impact:** Affects memory performance, testing
   - **Resolution Required:** Before memory-heavy apps
   - **Recommendation:** Global allocator with per-app pools

---

### Concurrency Ambiguities

7. **Thread Model**
   - **Ambiguity:** Which components need threads?
   - **Options:**
     - Single-threaded only
     - Thread pool for all
     - Per-component threads
   - **Impact:** Affects performance, complexity, testing
   - **Resolution Required:** Before scheduler implementation
   - **Recommendation:** Single-threaded by default, thread pool optional

8. **Configuration Loading**
   - **Ambiguity:** When and how is config loaded?
   - **Options:**
     - Load all at startup
     - Load on-demand per app
     - Load async in background
   - **Impact:** Affects startup time, memory usage
   - **Resolution Required:** Before config implementation
   - **Recommendation:** Load on-demand, cache after first load

---

### Resolution Priority

| Ambiguity | Priority | Blocks | Resolution Deadline |
|-----------|----------|--------|---------------------|
| Error Propagation Model | P0 | All components | Before core |
| App State Management | P0 | All apps | Before apps |
| Adapter Instantiation Model | P0 | Adapters | Before adapters |
| Command Routing Algorithm | P1 | Shell | Before shell |
| Hint Provider Interface | P1 | Hints | Before hints |
| Thread Model | P1 | Scheduler | Before scheduler |
| Memory Allocator Interface | P2 | Memory-heavy apps | Before alloc app |
| Configuration Loading | P2 | Config | Before config |

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Documentation Pack Overview | 20% | Current state documented |
| New Documents Required | 25% | 27 new docs identified |
| Document Priority | 25% | Phases defined |
| Recommended First New Docs | 25% | 3 docs identified |
| Recommended First to Deepen | 25% | 3 docs identified |
| Documentation Gaps | 25% | Gaps categorized |
| Critical Ambiguities | 30% | 8 ambiguities detailed |

**Overall: 25%** — Expansion plan complete with priorities and ambiguities
