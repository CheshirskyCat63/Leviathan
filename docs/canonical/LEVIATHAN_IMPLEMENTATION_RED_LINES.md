# LEVIATHAN_IMPLEMENTATION_RED_LINES

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Implementation Leads

---

## Purpose

Define hard prohibitions for the first implementation. These are not guidelines or recommendations — they are red lines that cannot be crossed without breaking the architecture.

---

## FORBIDDEN RUNTIME BEHAVIORS

### FRB-01: Background Work Without Explicit Request

**What Is Forbidden:**
- Starting threads on module load
- Creating background tasks on registration
- Running periodic operations without explicit start command
- Polling loops that run continuously

**Why Forbidden:**
Violates "Idle overhead near zero" law. Background work consumes resources even when the system is not being used.

**Violation Criteria:**
- Any thread spawned before first command execution
- Any timer registered without explicit schedule command
- Any polling loop that runs without user-triggered work

**Risk Created:**
- CPU usage at idle > 0%
- Memory usage grows over time
- Unpredictable resource consumption
- Battery drain on mobile systems
- Violates core value proposition

---

### FRB-02: Implicit Initialization

**What Is Forbidden:**
- Initializing state on module load
- Allocating memory on first access without explicit trigger
- Loading configuration before it is needed
- Creating data structures "just in case"

**Why Forbidden:**
Violates lazy-by-default principle. Eager initialization wastes resources and creates hidden dependencies.

**Violation Criteria:**
- Any allocation before first relevant command
- Any configuration read before first use
- Any data structure created without explicit trigger

**Risk Created:**
- Unpredictable memory usage
- Hidden initialization order dependencies
- Longer startup time
- Wasted resources for unused features

---

### FRB-03: Hidden Lifecycle Hooks

**What Is Forbidden:**
- Registering callbacks that run implicitly
- Using constructors for registration
- Relying on drop for cleanup without explicit shutdown
- Implicit event handlers

**Why Forbidden:**
Hidden hooks make behavior unpredictable and debugging impossible. All lifecycle must be explicit.

**Violation Criteria:**
- Any code that runs outside explicit call chain
- Any registration that happens in static initialization
- Any cleanup that relies solely on RAII without explicit trigger

**Risk Created:**
- Impossible to trace execution flow
- Race conditions in initialization
- Resource leaks when shutdown is skipped
- Debugging nightmare

---

### FRB-04: Unbounded Execution

**What Is Forbidden:**
- Commands that can run forever
- Loops without timeout or iteration limit
- Recursive operations without depth limit
- Operations that wait indefinitely

**Why Forbidden:**
Unbounded execution makes the system unpredictable and can hang the shell.

**Violation Criteria:**
- Any loop without upper bound
- Any wait without timeout
- Any recursion without depth limit
- Any operation that can exceed 60 seconds

**Risk Created:**
- Shell becomes unresponsive
- User cannot cancel
- System appears frozen
- Resource held indefinitely

---

## FORBIDDEN MEMORY BEHAVIORS

### FMB-01: Unbounded Allocation

**What Is Forbidden:**
- Growing collections without limit
- Caches without eviction policy
- Buffers that can expand indefinitely
- Allocating without checking limits

**Why Forbidden:**
Unbounded memory leads to OOM and violates memory discipline law.

**Violation Criteria:**
- Any collection that can grow without explicit limit
- Any cache without maximum size
- Any buffer without capacity check
- Any allocation without budget enforcement

**Risk Created:**
- Out of memory crash
- Memory exhaustion affects other processes
- System becomes unstable
- Violates memory budget law

---

### FMB-02: Memory Leaks

**What Is Forbidden:**
- Allocating without freeing
- Creating reference cycles
- Forgetting to release resources
- Growing memory usage over time

**Why Forbidden:**
Memory leaks make the system unusable for long-running processes.

**Violation Criteria:**
- Memory usage grows after repeated identical operations
- Resources not released after command completion
- Memory not freed after explicit release command
- Heap usage increases over time at idle

**Risk Created:**
- Eventual OOM
- System degradation over time
- Requires restart to recover
- Violates memory discipline law

---

### FMB-03: Heap Allocation in Fast Path

**What Is Forbidden:**
- Allocating on heap during fast command execution
- Creating new objects on every call
- Using String::new() in hot path
- Using Vec::new() in hot path

**Why Forbidden:**
Heap allocation destroys fast path performance and violates latency budget.

**Violation Criteria:**
- Any heap allocation during status/query commands
- Any String creation during fast path
- Any Vec creation during fast path
- Any Box creation during fast path

**Risk Created:**
- Fast path becomes slow path
- Latency budget violated
- Memory fragmentation
- Unpredictable performance

---

### FMB-04: Shared Mutable State

**What Is Forbidden:**
- Global mutable statics
- Shared state without synchronization
- Mutable state accessed from multiple threads
- Interior mutability without clear ownership

**Why Forbidden:**
Shared mutable state creates race conditions and makes reasoning impossible.

**Violation Criteria:**
- Any `static mut` usage
- Any global Mutex/RwLock on mutable data
- Any Cell/RefCell accessed from multiple contexts
- Any state shared without clear ownership

**Risk Created:**
- Data races
- Undefined behavior
- Impossible to test deterministically
- Violates determinism law

---

## FORBIDDEN SHELL BEHAVIORS

### FSB-01: Blocking on Input

**What Is Forbidden:**
- Blocking indefinitely on stdin
- Waiting for input without timeout
- Blocking the main thread on I/O
- Making shell unresponsive

**Why Forbidden:**
Blocking shell makes the system unusable and violates responsiveness requirement.

**Violation Criteria:**
- Any blocking read without timeout
- Any operation that makes shell unresponsive > 100ms
- Any wait that cannot be interrupted
- Any I/O that blocks the REPL loop

**Risk Created:**
- Shell appears frozen
- User cannot cancel
- No feedback during operation
- Poor user experience

---

### FSB-02: Syntax Ambiguity

**What Is Forbidden:**
- Commands that parse multiple ways
- Tokens that have different meanings in different contexts
- Implicit context-dependent behavior
- Overloaded syntax without clear rules

**Why Forbidden:**
Ambiguous syntax creates confusion and makes the language unpredictable.

**Violation Criteria:**
- Any command that could parse as two different operations
- Any token whose meaning depends on hidden state
- Any syntax that requires backtracking to parse
- Any command whose behavior changes based on invisible context

**Risk Created:**
- User confusion
- Unpredictable behavior
- Difficult to document
- Violates language law

---

### FSB-03: Silent Failure

**What Is Forbidden:**
- Returning without reporting errors
- Ignoring error conditions
- Suppressing exceptions
- Failing silently

**Why Forbidden:**
Silent failures hide problems and make debugging impossible.

**Violation Criteria:**
- Any error that is not reported to user
- Any failure that returns success
- Any exception that is caught and ignored
- Any operation that fails without notification

**Risk Created:**
- Hidden bugs
- Data corruption undetected
- User loses trust
- Impossible to debug

---

### FSB-04: Unvalidated Input

**What Is Forbidden:**
- Accepting input without validation
- Trusting user input
- Using input directly in operations
- Bypassing type checking

**Why Forbidden:**
Unvalidated input creates security vulnerabilities and crashes.

**Violation Criteria:**
- Any user input used without validation
- Any string used directly in path operations
- Any number used without range check
- Any type conversion without verification

**Risk Created:**
- Path traversal vulnerabilities
- Injection attacks
- Buffer overflow
- Type confusion

---

## FORBIDDEN HINT BEHAVIORS

### FHB-01: Slow Hint Generation

**What Is Forbidden:**
- Hint generation > 50ms
- Blocking on hint generation
- Computing hints synchronously
- Generating hints for every keystroke

**Why Forbidden:**
Slow hints destroy the user experience and violate performance budget.

**Violation Criteria:**
- Any hint generation that exceeds 50ms
- Any hint generation that blocks input
- Any hint computation on every character
- Any hint provider without time budget

**Risk Created:**
- Laggy input
- Poor user experience
- Violates performance budget
- Users disable hints

---

### FHB-02: Unbounded Hints

**What Is Forbidden:**
- Returning unlimited number of hints
- Generating all possible completions
- Not truncating hint list
- Memory allocation proportional to hint count

**Why Forbidden:**
Unbounded hints consume memory and make the popup unusable.

**Violation Criteria:**
- More than 100 hints returned
- Hints list without maximum size
- Memory allocation for hints without limit
- Popup that cannot display all hints

**Risk Created:**
- Memory exhaustion
- Unusable popup
- Violates memory budget
- Poor user experience

---

### FHB-03: Stale Hints

**What Is Forbidden:**
- Caching hints without invalidation
- Returning hints for wrong context
- Hints that don't match current input
- Hints from outdated state

**Why Forbidden:**
Stale hints confuse users and break the hint contract.

**Violation Criteria:**
- Hints that don't match current prefix
- Hints that reference deleted items
- Hints from old configuration
- Hints after state change

**Risk Created:**
- User confusion
- Wrong completions
- Loss of trust
- Debugging difficulty

---

### FHB-04: Hint Side Effects

**What Is Forbidden:**
- Modifying state during hint generation
- Executing code during hint generation
- Performing I/O during hint generation
- Changing anything while generating hints

**Why Forbidden:**
Hints must be read-only. Side effects during hint generation create unpredictable behavior.

**Violation Criteria:**
- Any state modification during hint generation
- Any code execution during hint generation
- Any I/O operation during hint generation
- Any mutation during provide() call

**Risk Created:**
- Unexpected state changes
- Race conditions
- Security vulnerabilities
- Violates read-only contract

---

## FORBIDDEN ADAPTER BEHAVIORS

### FAB-01: Engine Type Leakage

**What Is Forbidden:**
- Returning engine types from adapter methods
- Exposing engine handles to upper layers
- Using engine types in public interfaces
- Importing engine types in core crates

**Why Forbidden:**
Engine type leakage violates adapter boundary and creates coupling.

**Violation Criteria:**
- Any engine type in public API
- Any engine type returned from trait method
- Any engine import in core crate
- Any engine handle exposed to apps

**Risk Created:**
- Coupling to specific engine
- Cannot swap engines
- Violates adapter law
- Architecture violation

---

### FAB-02: Blocking on Engine Operations

**What Is Forbidden:**
- Blocking indefinitely on engine calls
- Waiting for engine without timeout
- Making engine calls synchronous in hot path
- Holding locks during engine operations

**Why Forbidden:**
Engine operations can be slow and must not block the shell.

**Violation Criteria:**
- Any engine call without timeout
- Any engine operation that can exceed 100ms
- Any synchronous engine call in fast path
- Any lock held during engine operation

**Risk Created:**
- Shell unresponsive
- Performance degradation
- Deadlocks
- User frustration

---

### FAB-03: Engine State Assumptions

**What Is Forbidden:**
- Assuming engine is initialized
- Assuming engine state without checking
- Relying on engine-specific behavior
- Bypassing capability checks

**Why Forbidden:**
Engine state is external and cannot be assumed. Adapter must handle all engine states.

**Violation Criteria:**
- Any operation without checking engine availability
- Any assumption about engine state
- Any bypass of capability query
- Any engine-specific code path without fallback

**Risk Created:**
- Crashes when engine unavailable
- Undefined behavior
- Violates safety requirements
- Architecture violation

---

### FAB-04: Adapter Global State

**What Is Forbidden:**
- Global adapter instance
- Singleton adapter pattern
- Static mutable adapter state
- Shared adapter across contexts

**Why Forbidden:**
Global adapter state creates coupling and makes testing impossible.

**Violation Criteria:**
- Any global adapter variable
- Any singleton adapter pattern
- Any static mutable adapter reference
- Any shared adapter state

**Risk Created:**
- Cannot test with multiple adapters
- State pollution between tests
- Race conditions
- Violates isolation law

---

## FORBIDDEN DEPENDENCY PATTERNS

### FDP-01: Circular Dependencies

**What Is Forbidden:**
- App depending on app
- Core depending on apps
- Protocol depending on implementation
- Any circular import chain

**Why Forbidden:**
Circular dependencies create coupling and make compilation impossible.

**Violation Criteria:**
- Any app importing from another app
- Any core crate importing from apps
- Any protocol importing from implementation
- Any cycle in dependency graph

**Risk Created:**
- Compilation failure
- Unclear ownership
- Impossible to test in isolation
- Architecture violation

---

### FDP-02: Heavy Dependencies in Core

**What Is Forbidden:**
- Adding async runtime to core
- Adding serialization to protocol
- Adding networking to core
- Adding UI frameworks anywhere

**Why Forbidden:**
Heavy dependencies in core propagate to all crates and violate minimal dependency principle.

**Violation Criteria:**
- Any async runtime in core/protocol
- Any serialization in protocol
- Any network dependency in core
- Any UI framework in any crate

**Risk Created:**
- Binary bloat
- Compile time explosion
- Forced dependencies on users
- Violates dependency law

---

### FDP-03: Unversioned Dependencies

**What Is Forbidden:**
- Using "*" version specifier
- Using unbounded version ranges
- Not pinning transitive dependencies
- Not auditing dependencies

**Why Forbidden:**
Unversioned dependencies create reproducibility issues and security vulnerabilities.

**Violation Criteria:**
- Any "*" in Cargo.toml
- Any unbounded version range
- Any unpinned direct dependency
- Any dependency without version audit

**Risk Created:**
- Build fails unexpectedly
- Security vulnerabilities
- Reproducibility broken
- Supply chain attacks

---

### FDP-04: Hidden Transitive Dependencies

**What Is Forbidden:**
- Relying on transitive dependencies
- Using types from transitive crates
- Not declaring all used dependencies
- Implicit feature flags

**Why Forbidden:**
Hidden dependencies make the dependency graph unclear and break when dependencies change.

**Violation Criteria:**
- Any use of type from undeclared dependency
- Any reliance on transitive feature
- Any implicit dependency behavior
- Any feature flag not explicitly enabled

**Risk Created:**
- Build breaks on dependency update
- Unclear what is used
- Feature flag conflicts
- Dependency hell

---

## FORBIDDEN PERFORMANCE REGRESSIONS

### FPR-01: Boot Time Regression

**What Is Forbidden:**
- Boot time exceeding 200ms
- Adding startup work without justification
- Initializing unnecessary components
- Loading configuration synchronously

**Why Forbidden:**
Boot time regression directly impacts user experience and violates startup budget.

**Violation Criteria:**
- Boot time > 200ms
- Any new initialization on startup
- Any configuration loaded before needed
- Any component initialized without lazy pattern

**Risk Created:**
- Poor first impression
- User frustration
- Violates performance budget
- Shell feels slow

---

### FPR-02: Command Latency Regression

**What Is Forbidden:**
- Fast path exceeding 5ms
- Adding allocations to hot path
- Adding I/O to query commands
- Making simple commands slow

**Why Forbidden:**
Command latency regression violates fast path law and destroys user experience.

**Violation Criteria:**
- Any command that was< 5ms now > 5ms
- Any new allocation in hot path
- Any new I/O in query command
- Any regression without mitigation

**Risk Created:**
- Shell feels laggy
- User frustration
- Violates fast path law
- Performance budget exceeded

---

### FPR-03: Memory Usage Regression

**What Is Forbidden:**
- Idle memory exceeding 10MB
- Memory growth during operation
- Memory not released after command
- Leaking memory over time

**Why Forbidden:**
Memory regression violates memory budget and makes system unusable on constrained devices.

**Violation Criteria:**
- Idle memory > 10MB
- Memory grows during repeated operations
- Memory not released after command completion
- Memory usage increases over time at idle

**Risk Created:**
- OOM on constrained devices
- System becomes slow
- Violates memory budget
- Requires restart

---

### FPR-04: Hint Latency Regression

**What Is Forbidden:**
- Hint generation exceeding 50ms
- Adding computation to hint path
- Making hints slower
- Blocking on hint generation

**Why Forbidden:**
Hint latency regression destroys interactive experience.

**Violation Criteria:**
- Hint generation > 50ms
- Any new computation in hint provider
- Any blocking operation during hints
- Any regression in hint timing

**Risk Created:**
- Laggy input
- Poor UX
- Users disable hints
- Violates hint budget

---

## FORBIDDEN EXPANSION BEFORE CORE STABILITY

### FES-01: Adding Apps Before Core Complete

**What Is Forbidden:**
- Implementing apps before core is stable
- Adding features before architecture validated
- Expanding before testing infrastructure ready
- Growing before memory model proven

**Why Forbidden:**
Expanding before core is stable creates technical debt that compounds.

**Violation Criteria:**
- Any app implementation before core tests pass
- Any feature addition before architecture review
- Any expansion before CI pipeline complete
- Any growth before performance baseline established

**Risk Created:**
- Technical debt
- Architecture violations
- Rewrites required
- Wasted effort

---

### FES-02: Adding Features Before Tests

**What Is Forbidden:**
- Implementing features without tests
- Adding code without test coverage
- Skipping test infrastructure
- Deferring tests to "later"

**Why Forbidden:**
Features without tests create untested code that cannot be refactored safely.

**Violation Criteria:**
- Any feature without corresponding test
- Any code without coverage
- Any skip of test requirement
- Any "we'll test later" attitude

**Risk Created:**
- Untestable code
- Fear of refactoring
- Bugs in production
- Technical debt

---

### FES-03: Optimizing Before Measuring

**What Is Forbidden:**
- Optimizing without benchmark
- Adding complexity for "performance"
- Premature optimization
- Assumption-based optimization

**Why Forbidden:**
Optimizing without measurement optimizes the wrong things and adds complexity.

**Violation Criteria:**
- Any optimization without benchmark
- Any complexity added for performance without measurement
- Any "this will be faster" without proof
- Any optimization before baseline

**Risk Created:**
- Wasted effort
- Added complexity
- No actual improvement
- Violates "measure first" principle

---

### FES-04: Documenting After Implementation

**What Is Forbidden:**
- Writing docs after code
- Documenting by reverse engineering
- Letting docs fall behind
- Skipping documentation

**Why Forbidden:**
Documentation after implementation is always incomplete and inaccurate.

**Violation Criteria:**
- Any feature merged without doc update
- Any doc that describes code instead of design
- Any doc that trails implementation
- Any missing documentation

**Risk Created:**
- Outdated documentation
- Knowledge silos
- Onboarding difficulty
- Architecture drift

---

## RED LINE SUMMARY

| ID | Category | Prohibition |
|----|----------|-------------|
| FRB-01 | Runtime | Background work without request |
| FRB-02 | Runtime | Implicit initialization |
| FRB-03 | Runtime | Hidden lifecycle hooks |
| FRB-04 | Runtime | Unbounded execution |
| FMB-01 | Memory | Unbounded allocation |
| FMB-02 | Memory | Memory leaks |
| FMB-03 | Memory | Heap allocation in fast path |
| FMB-04 | Memory | Shared mutable state |
| FSB-01 | Shell | Blocking on input |
| FSB-02 | Shell | Syntax ambiguity |
| FSB-03 | Shell | Silent failure |
| FSB-04 | Shell | Unvalidated input |
| FHB-01 | Hints | Slow hint generation |
| FHB-02 | Hints | Unbounded hints |
| FHB-03 | Hints | Stale hints |
| FHB-04 | Hints | Hint side effects |
| FAB-01 | Adapter | Engine type leakage |
| FAB-02 | Adapter | Blocking on engine |
| FAB-03 | Adapter | Engine state assumptions |
| FAB-04 | Adapter | Adapter global state |
| FDP-01 | Dependency | Circular dependencies |
| FDP-02 | Dependency | Heavy dependencies in core |
| FDP-03 | Dependency | Unversioned dependencies |
| FDP-04 | Dependency | Hidden transitive dependencies |
| FPR-01 | Performance | Boot time regression |
| FPR-02 | Performance | Command latency regression |
| FPR-03 | Performance | Memory usage regression |
| FPR-04 | Performance | Hint latency regression |
| FES-01 | Expansion | Adding apps before core |
| FES-02 | Expansion | Adding features before tests |
| FES-03 | Expansion | Optimizing before measuring |
| FES-04 | Expansion | Documenting after implementation |

---

## ENFORCEMENT

These red lines are enforced through:

1. **Code Review** — Every PR checked against red lines
2. **CI Pipeline** — Automated checks where possible
3. **Architecture Review** — Weekly review of compliance
4. **Documentation Review** — Docs must precede implementation

**Violation Consequence:** PR rejected. No exceptions.

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Forbidden Runtime Behaviors | 25% | 4 items |
| Forbidden Memory Behaviors | 25% | 4 items |
| Forbidden Shell Behaviors | 25% | 4 items |
| Forbidden Hint Behaviors | 25% | 4 items |
| Forbidden Adapter Behaviors | 25% | 4 items |
| Forbidden Dependency Patterns | 25% | 4 items |
| Forbidden Performance Regressions | 25% | 4 items |
| Forbidden Expansion | 25% | 4 items |

**Overall: 25%** — All red lines defined
