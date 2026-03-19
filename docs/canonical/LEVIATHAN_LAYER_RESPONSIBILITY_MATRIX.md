# LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define exact responsibilities, boundaries, and forbidden behaviors for each architectural layer. This matrix is the authoritative reference for "what belongs where."

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_VOCABULARY_FREEZE.md](LEVIATHAN_VOCABULARY_FREEZE.md)
- [LEVIATHAN_LIFECYCLE_SPEC.md](../specs/LIFECYCLE_SPEC.md)

---

## Layer Definitions

### Layer Index

| Layer | Name | Crates | Scope |
|-------|------|--------|-------|
| 0 | Engine | External | Game engine (ENGENE, etc.) |
| 1 | Adapter | adapters/* | Engine binding implementation |
| 2 | Protocol | leviathan-protocol | Contract definitions |
| 3 | Core | leviathan-core | Platform foundation |
| 4 | Config | leviathan-config | Configuration system |
| 5 | Shell | leviathan-shell | Command parsing |
| 6 | Hints | leviathan-hints | Hint generation |
| 7 | Router | leviathan-router | Command dispatch |
| 8 | Memory | leviathan-memory | Allocation management |
| 9 | Apps | apps/* | Application logic |

---

## Layer 0: Engine Layer

### Scope

External game engine. Not part of Leviathan.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Game simulation | Entity-component system, physics, rendering |
| Engine state | Owns all game state |
| Engine lifecycle | Manages own initialization and shutdown |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | Engine does not call Leviathan |
| DOWN | None (external) |
| SIDE | None |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Import Leviathan types | Engine is external, unaware of Leviathan |
| Depend on Leviathan | Violates separation |
| Call Leviathan APIs | Engine must not know about control layer |

### State Ownership

| State | Owner |
|-------|-------|
| All game state | Engine exclusively |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Engine crash | Leviathan continues (if adapter handles) |
| Engine hang | Adapter timeout, report error |

---

## Layer 1: Adapter Layer

### Scope

Implement EngineBinding trait for specific engines.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Engine binding | Implement EngineBinding trait |
| Type mapping | Map engine types to Leviathan types |
| Lifecycle | Manage engine connection |
| Error translation | Convert engine errors to Leviathan errors |
| Capability query | Report what engine supports |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | Expose EngineBinding trait only |
| DOWN | Call engine APIs |
| SIDE | No adapter-to-adapter communication |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Leak engine types | Violates adapter boundary law |
| Modify core behavior | Adapter is binding, not extension |
| Share state globally | Each adapter owns its state |
| Block indefinitely | Must timeout on engine calls |
| Assume engine state | Must query capabilities |
| Cache engine state | State owned by engine |

### State Ownership

| State | Owner |
|-------|-------|
| Engine connection | Adapter |
| Capability cache | Adapter (bounded, read-only) |
| Error translations | Adapter (static) |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Registration | Register adapter with platform |
| Initialization | Connect to engine, query capabilities |
| Active | Handle binding calls |
| Shutdown | Disconnect from engine |
| Cleanup | Release connection resources |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Adapter crash | Platform continues, mark adapter failed |
| Engine unavailable | Return error, do not block |
| Capability query fail | Report no capabilities |

---

## Layer 2: Protocol Layer

### Scope

Define contracts for all inter-component communication.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Contract definition | Define traits for all protocols |
| Version management | Version all contracts |
| Type definitions | Define shared types |
| Validation rules | Define contract invariants |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | All layers use protocols |
| DOWN | Depends only on core |
| SIDE | No side dependencies |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Implementation logic | Protocol defines contract, not implementation |
| Runtime state | Protocol is compile-time construct |
| Engine types | Protocol is engine-agnostic |
| External dependencies | Protocol is foundation, minimal deps |

### State Ownership

| State | Owner |
|-------|-------|
| None | Protocol is stateless |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Compile time | All protocols defined |
| Registration | None |
| Runtime | None (compile-time only) |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Protocol violation | Compile-time error |
| Version mismatch | Runtime error at boundary |

---

## Layer 3: Core Layer

### Scope

Platform foundation and shared utilities.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Error types | Define platform error types |
| Logging | Platform-wide logging |
| Metadata | Platform version, build info |
| Initialization | Platform startup coordination |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | All layers depend on core |
| DOWN | None (foundation) |
| SIDE | None |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Engine types | Core is engine-agnostic |
| App logic | Core is foundation, not application |
| Global mutable state | Violates state ownership law |
| Background threads | Core does no background work |
| I/O operations | Core is infrastructure, not I/O |

### State Ownership

| State | Owner |
|-------|-------|
| Platform metadata | Core (read-only) |
| Error registry | Core (static) |
| Log configuration | Core |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 2: Core Init | Initialize core structures |
| Active | Provide services to upper layers |
| Shutdown | Flush logs, release resources |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Core init fail | Platform cannot start |
| Log failure | Continue without logging |

---

## Layer 4: Config Layer

### Scope

Configuration loading, validation, and management.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Config loading | Load config from files, env, CLI |
| Config validation | Validate config against schema |
| Config merging | Merge config from multiple sources |
| Config access | Provide config to other layers |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | All layers use config |
| DOWN | Depends on core, protocol |
| SIDE | None |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Modify state based on config | Config is read-only after load |
| Background config reload | No hidden work |
| Unbounded config size | Config must be bounded |
| Execute code from config | Security violation |

### State Ownership

| State | Owner |
|-------|-------|
| Config values | Config layer (read-only) |
| Config cache | Config layer (bounded) |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 1: Argument Decode | Parse CLI config |
| Phase 2: Core Init | Load config files |
| Active | Provide config access |
| Shutdown | None |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Config not found | Use defaults |
| Config invalid | Log warning, use defaults |
| Config too large | Fail explicitly |

---

## Layer 5: Shell Layer

### Scope

Command parsing and execution coordination.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Input capture | Capture user input |
| Lexing | Tokenize input |
| Parsing | Build AST |
| Execution | Coordinate execution |
| Output | Format and display output |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | CLI calls shell |
| DOWN | Calls router, hints |
| SIDE | Calls history |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Execute commands directly | Shell delegates to router |
| Own application state | State owned by apps |
| Block on input indefinitely | Must be interruptible |
| Unbounded history | History must be bounded |
| Background parsing | No hidden work |

### State Ownership

| State | Owner |
|-------|-------|
| Input buffer | Shell (transient) |
| Parser state | Shell (transient) |
| History | Shell (bounded, persisted) |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 3: Shell Init | Initialize parser, load history |
| Active | Process commands |
| Shutdown | Save history, release resources |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Parse error | Return error to user, continue |
| Execute error | Return error to user, continue |
| History corrupt | Reset history, continue |

---

## Layer 6: Hints Layer

### Scope

Hint generation and management.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Context analysis | Analyze partial command |
| Hint generation | Generate hints for context |
| Hint aggregation | Aggregate hints from providers |
| Hint rendering | Format hints for display |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | Shell calls hints |
| DOWN | Calls hint providers (apps) |
| SIDE | None |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Slow hint generation | Violates hint latency budget |
| Unbounded hints | Hints must be bounded |
| Modify state during hints | Hints are read-only |
| Background hint generation | No hidden work |

### State Ownership

| State | Owner |
|-------|-------|
| Hint cache | Hints layer (bounded, LRU) |
| Hint providers | Hints layer (registry) |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 3: Shell Init | Initialize hint system (lazy) |
| Active | Generate hints on demand |
| Shutdown | Release cache |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Hint timeout | Return empty hints |
| Provider fail | Skip provider, continue |

---

## Layer 7: Router Layer

### Scope

Command routing and dispatch.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Route registration | Register command routes |
| Route resolution | Resolve command to handler |
| Middleware | Execute middleware chain |
| Error routing | Route errors to handlers |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | Shell calls router |
| DOWN | Calls handlers (apps) |
| SIDE | None |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Execute business logic | Router dispatches, does not execute |
| Own application state | State owned by apps |
| Ambiguous routes | Each command resolves to one handler |
| Background routing | No hidden work |

### State Ownership

| State | Owner |
|-------|-------|
| Route table | Router (static after registration) |
| Middleware chain | Router (static after registration) |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 3: Shell Init | Register routes from apps |
| Active | Dispatch commands |
| Shutdown | None |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Route not found | Return error to shell |
| Handler fail | Return error to shell |

---

## Layer 8: Memory Layer

### Scope

Memory allocation and management.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Allocation strategies | Provide allocation strategies |
| Memory pools | Manage memory pools |
| Arena allocation | Provide arena allocators |
| Stats tracking | Track allocation statistics |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | Apps use memory layer |
| DOWN | Depends on core |
| SIDE | None |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| Unbounded pools | Pools must have limits |
| Leak memory | All allocations must be freed |
| Background allocation | No hidden work |
| Modify global allocator silently | Must be explicit |

### State Ownership

| State | Owner |
|-------|-------|
| Memory pools | Memory layer |
| Allocation stats | Memory layer |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 2: Core Init | Initialize memory pools |
| Active | Provide allocation services |
| Shutdown | Release pools, report leaks |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| Pool exhausted | Return error to caller |
| Leak detected | Log warning, continue |

---

## Layer 9: App Layer

### Scope

Application-specific logic.

### Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Command handling | Handle routed commands |
| State management | Manage application state |
| Hint providing | Provide hints for app commands |
| Business logic | Implement application logic |

### Boundaries

| Boundary | Rule |
|----------|------|
| UP | Router calls apps |
| DOWN | Apps call protocol, config, memory |
| SIDE | Apps do NOT call other apps |

### Forbidden Behaviors

| Forbidden | Reason |
|-----------|--------|
| App-to-app dependency | Violates dependency law |
| Import engine types | Violates adapter law |
| Unbounded state | State must be bounded |
| Background threads | No hidden work |
| Global mutable state | State owned by app instance |

### State Ownership

| State | Owner |
|-------|-------|
| App state | App exclusively |
| App cache | App (bounded) |
| App resources | App |

### Lifecycle Role

| Phase | Action |
|-------|--------|
| Phase 3: Shell Init | Register routes and hints |
| Initialization | Initialize on first use (lazy) |
| Active | Handle commands |
| Shutdown | Release resources |

### Failure Isolation

| Failure | Isolation |
|---------|-----------|
| App failure | Platform continues, app marked failed |
| State corruption | App isolated, does not affect others |

---

## Cross-Layer Rules

### Data Flow Rules

| From | To | Allowed |
|------|-----|---------|
| Engine | Adapter | Yes (via adapter calls) |
| Adapter | Engine | Yes (binding implementation) |
| Adapter | Core | Yes (through protocol) |
| Core | Adapter | No (core is engine-agnostic) |
| App | App | No (via protocol only) |
| App | Engine | No (via adapter only) |

### Dependency Rules

| Layer | Can Depend On |
|-------|---------------|
| Engine | Nothing (external) |
| Adapter | Engine, Core, Protocol |
| Protocol | Core |
| Core | Nothing |
| Config | Core, Protocol |
| Shell | Core, Protocol, Router, Hints |
| Hints | Core, Protocol |
| Router | Core, Protocol |
| Memory | Core, Protocol |
| Apps | Core, Protocol, Config, Memory |

### State Visibility Rules

| State | Visible To |
|-------|------------|
| Engine state | Adapter only (via query) |
| Adapter state | Adapter only |
| App state | App only |
| Config | All layers (read-only) |
| Platform metadata | All layers (read-only) |

---

## Pass/Fail Interpretation

### Layer Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Dependency check | All dependencies within rules | Any violation |
| State ownership | All state owned by correct layer | Unowned or shared state |
| Boundary check | No cross-boundary violations | Any violation |
| Forbidden behavior | No forbidden behaviors | Any occurrence |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Layer Definitions | 30% | 10 layers defined |
| Layer Specifications | 35% | All layers detailed |
| Cross-Layer Rules | 30% | Data flow, dependencies, state |
| Pass/Fail | 25% | Compliance tests |

**Overall: 30%** — Layer responsibility matrix complete
