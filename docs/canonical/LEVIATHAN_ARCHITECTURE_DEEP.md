# LEVIATHAN_ARCHITECTURE_DEEP

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects, Engine Developers

---

## Canonical Reference

This document provides architectural overview. For canonical layer definitions, see:

- **[LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)** — Canonical source for layer responsibilities, boundaries, and forbidden behaviors
- **[LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)** — Canonical source for state ownership
- **[LEVIATHAN_COMMAND_DISPATCH_SPEC.md](LEVIATHAN_COMMAND_DISPATCH_SPEC.md)** — Canonical source for command dispatch flow

**Note:** This document is Level 3 (overview). Canonical documents are Level 2 (authoritative).

---

## SYSTEM ARCHITECTURE

### Layer Stack

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           USER INTERACTION                                   │
│  Keyboard → Shell Input → Parser → Resolver → Executor                      │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          LANGUAGE LAYER                                      │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  Grammar Engine                                                       │   │
│  │  - Token model (app.object.action.value)                            │   │
│  │  - Dot-chain resolution                                              │   │
│  │  - Space-triggered expansion                                         │   │
│  │  - Variable interpolation                                            │   │
│  │  - Task model binding                                                │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │    PARSER            │  │    RESOLVER          │                       │
│  │  - Lexer             │  │  - Symbol table      │                       │
│  │  - Tokenizer         │  │  - Scope resolution  │                       │
│  │  - AST builder       │  │  - Type inference    │                       │
│  │  - Error recovery    │  │  - Hint binding      │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                           SHELL LAYER                                        │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │  INPUT HANDLER       │  │  HINT SYSTEM         │                       │
│  │  - Key capture       │  │  - Context analysis  │                       │
│  │  - Buffer management │  │  - Provider registry │                       │
│  │  - History stack     │  │  - Popup renderer    │                       │
│  │  - Navigation model  │  │  - Priority queue    │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
│                                                                              │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │  OUTPUT FORMATTER    │  │  POPUP ENGINE        │                       │
│  │  - ANSI formatting   │  │  - Position calc     │                       │
│  │  - Error display     │  │  - Scroll model      │                       │
│  │  - Result rendering  │  │  - Selection state   │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          RUNTIME LAYER                                       │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  ORCHESTRATION ENGINE                                                 │   │
│  │  - Command dispatch                                                   │   │
│  │  - Task scheduling                                                    │   │
│  │  - State management                                                   │  
│  │  - Event propagation                                                  │   │
│  │  - Lifecycle hooks                                                    │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │  MEMORY MANAGER      │  │  ROUTER              │                       │
│  │  - Pool allocation   │  │  - Route table       │                       │
│  │  - Arena management  │  │  - Middleware chain  │                       │
│  │  - Stats tracking    │  │  - Error routing     │                       │
│  │  - Leak detection    │  │  - Load balancing    │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
│                                                                              │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │  SCHEDULER           │  │  STORAGE ENGINE      │                       │
│  │  - Task queue        │  │  - KV store          │                       │
│  │  - Priority heap     │  │  - Document store    │                       │
│  │  - Timer wheel       │  │  - Blob store        │                       │
│  │  - Cancellation      │  │  - Index manager     │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                            APP LAYER                                         │
│  ┌────────────────┐ ┌────────────────┐ ┌────────────────┐                 │
│  │ init           │ │ contracts      │ │ schedule       │                 │
│  └────────────────┘ └────────────────┘ └────────────────┘                 │
│  ┌────────────────┐ ┌────────────────┐ ┌────────────────┐                 │
│  │ storage        │ │ trace          │ │ bench          │                 │
│  └────────────────┘ └────────────────┘ └────────────────┘                 │
│  ┌────────────────┐ ┌────────────────┐ ┌────────────────┐                 │
│  │ alloc          │ │ laws           │ │ determinism    │                 │
│  └────────────────┘ └────────────────┘ └────────────────┘                 │
│  ┌────────────────┐                                                        │
│  │ bridge         │                                                        │
│  └────────────────┘                                                        │
│                                                                              │
│  Each app:                                                                  │
│  - Owns its state namespace                                                 │
│  - Implements AppContract trait                                             │
│  - Provides HintProvider implementation                                     │
│  - Registers routes with Router                                             │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                         PROTOCOL LAYER                                       │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  CONTRACT SYSTEM                                                      │   │
│  │  - Protocol definitions (traits)                                      │   │
│  │  - Version descriptors                                                │   │
│  │  - Input/Output contracts                                             │   │
│  │  - Error contracts                                                    │   │
│  │  - Invariant specifications                                           │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │  TYPE REGISTRY       │  │  VALIDATOR           │                       │
│  │  - Type descriptors  │  │  - Contract checks   │                       │
│  │  - Version mapping   │  │  - Runtime asserts   │                       │
│  │  - Deprecation       │  │  - Migration         │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          ADAPTER LAYER                                       │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  ENGINE BINDING TRAIT                                                 │   │
│  │  - Entity operations                                                  │   │
│  │  - Component operations                                               │   │
│  │  - System lifecycle                                                   │   │
│  │  - Capability queries                                                 │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ┌──────────────────────┐  ┌──────────────────────┐                       │
│  │  ENGENE ADAPTER      │  │  FUTURE ADAPTERS     │                       │
│  │  - Entity mapping    │  │  - Unity adapter     │                       │
│  │  - Component mapping │  │  - Unreal adapter    │                       │
│  │  - Type conversion   │  │  - Custom adapters   │                       │
│  │  - Lifecycle hooks   │  │                      │                       │
│  └──────────────────────┘  └──────────────────────┘                       │
│                                                                              │
│  ADAPTER BOUNDARY RULES:                                                    │
│  - Core never imports engine types                                          │
│  - All engine types wrapped in adapter                                      │
│  - Adapter owns engine lifecycle                                            │
│  - Adapter handles engine errors                                            │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                           ENGINE LAYER                                       │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  EXTERNAL ENGINE (ENGENE / OTHER)                                     │   │
│  │  - Entity Component System                                            │   │
│  │  - Rendering pipeline                                                 │   │
│  │  - Physics simulation                                                 │   │
│  │  - Audio system                                                       │   │
│  │  - Input handling                                                     │   │
│  │  - Scripting runtime                                                  │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                              │
│  ENGINE OWNERSHIP:                                                          │
│  - Engine owns game state                                                   │
│  - Engine owns render loop                                                  │
│  - Engine owns physics world                                                │
│  - Leviathan only controls via adapter                                      │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## LAYER SPECIFICATIONS

**Canonical Source:** [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)

The canonical layer model defines 10 layers. This section provides overview only.

### Layer Index (Canonical)

| Layer | Name | Scope |
|-------|------|-------|
| 0 | Engine | External game engine |
| 1 | Adapter | Engine binding implementation |
| 2 | Protocol | Contract definitions |
| 3 | Core | Platform foundation |
| 4 | Config | Configuration system |
| 5 | Shell | Command parsing |
| 6 | Hints | Hint generation |
| 7 | Router | Command dispatch |
| 8 | Memory | Allocation management |
| 9 | Apps | Application logic |

For detailed responsibilities, boundaries, forbidden behaviors, and failure isolation for each layer, see [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md).

---

### LAYER 1: LANGUAGE LAYER

**Responsibility:**
- Define and enforce Leviathan Language grammar
- Parse user input into structured commands
- Resolve symbols, variables, and references
- Bind language constructs to runtime operations

**Boundaries:**
- **UP**: Receives raw string input from Shell Layer
- **DOWN**: Emits parsed Command objects to Runtime Layer
- **SIDE**: Queries Hint System for expansion

**Data Flow:**
```
Input String → Lexer → Token Stream → Parser → AST → Resolver → Command
```

**Dependencies:**
- No dependencies on engine types
- No dependencies on app-specific logic
- Depends only on: leviathan-core, leviathan-protocol

**What It Must NOT Do:**
- Execute commands (delegates to Runtime)
- Access engine state
- Modify global state
- Perform I/O operations
- Allocate unbounded memory

---

### LAYER 2: SHELL LAYER

**Responsibility:**
- Capture and buffer user input
- Manage command history
- Generate and display hints
- Handle navigation (arrows, tab, etc.)
- Format and display output

**Boundaries:**
- **UP**: Interfaces with terminal / CLI
- **DOWN**: Sends input to Language Layer
- **SIDE**: Queries Hint System, manages Popup state

**Data Flow:**
```
Keystroke → Input Handler → Buffer → Parser
                    ↓
               Hint Request → Hint System → Popup
```

**Dependencies:**
- leviathan-core, leviathan-protocol, leviathan-shell
- Optional: crossterm or similar for terminal control

**What It Must NOT Do:**
- Parse command semantics
- Execute commands
- Access engine state
- Block on I/O during hint generation

---

### LAYER 3: RESOLVER LAYER

**Responsibility:**
- Resolve symbol names to references
- Perform type inference and checking
- Bind variables to storage locations
- Expand macros and aliases
- Validate command structure

**Boundaries:**
- **UP**: Receives AST from Parser
- **DOWN**: Emits resolved Command to Executor
- **SIDE**: Queries Symbol Table, Type Registry

**Data Flow:**
```
AST → Symbol Resolution → Type Inference → Validation → Command
```

**Dependencies:**
- leviathan-core, leviathan-protocol
- Symbol Table (in-memory)
- Type Registry (compile-time + runtime)

**What It Must NOT Do:**
- Execute commands
- Modify engine state
- Perform I/O
- Allocate during hot path

---

### LAYER 4: RUNTIME LAYER

**Responsibility:**
- Execute resolved commands
- Manage application lifecycle
- Orchestrate task scheduling
- Propagate events
- Manage memory pools

**Boundaries:**
- **UP**: Receives Commands from Resolver
- **DOWN**: Dispatches to App Layer
- **SIDE**: Interfaces with Adapter Layer

**Data Flow:**
```
Command → Router → Handler → App → Result
              ↓
         Scheduler → Task Queue → Worker
```

**Dependencies:**
- All core crates
- App implementations
- Adapter implementations (optional)

**What It Must NOT Do:**
- Parse user input
- Access engine types directly
- Own game state

---

### LAYER 5: APP LAYER

**Responsibility:**
- Implement domain-specific operations
- Own namespace-specific state
- Provide hint providers
- Register routes

**Boundaries:**
- **UP**: Receives commands from Runtime
- **DOWN**: May call Adapter or Protocol Layer
- **SIDE**: May call other apps via well-defined contracts

**Data Flow:**
```
Command → App Handler → Domain Logic → Result
```

**Dependencies:**
- leviathan-core, leviathan-protocol, leviathan-config
- Optional: leviathan-engine-binding (if needs engine access)

**What It Must NOT Do:**
- Bypass protocol contracts
- Access other apps' internal state
- Import engine types directly

---

### LAYER 6: PROTOCOL LAYER

**Responsibility:**
- Define all inter-component contracts
- Version and validate protocols
- Enforce invariants
- Manage type registry

**Boundaries:**
- **UP**: Used by all layers for contracts
- **DOWN**: None (foundational)
- **SIDE**: None

**Data Flow:**
```
Protocol Definition → Registry → Validation → Enforcement
```

**Dependencies:**
- leviathan-core only

**What It Must NOT Do:**
- Execute any runtime logic
- Depend on any other crate

---

### LAYER 7: ADAPTER LAYER

**Responsibility:**
- Implement EngineBinding trait
- Map engine types to Leviathan types
- Handle engine lifecycle
- Translate errors

**Boundaries:**
- **UP**: Implements EngineBinding trait for Runtime
- **DOWN**: Calls engine APIs
- **SIDE**: None

**Data Flow:**
```
EngineBinding Call → Adapter → Engine API → Result
```

**Dependencies:**
- leviathan-engine-binding (trait definitions)
- Engine-specific libraries (external)

**What It Must NOT Do:**
- Leak engine types to upper layers
- Modify core behavior
- Bypass error handling

---

### LAYER 8: ENGINE LAYER

**Responsibility:**
- Own game state and simulation
- Render frames
- Process physics
- Handle input events

**Boundaries:**
- **UP**: Called by Adapter
- **DOWN**: None (external system)
- **SIDE**: None

**Data Flow:**
```
Adapter Call → Engine API → Internal State → Result
```

**Dependencies:**
- External (engine-specific)

**What It Must NOT Do:**
- Depend on Leviathan
- Know about Leviathan internals

---

## CROSS-CUTTING CONCERNS

### Error Propagation

```
Engine Error → Adapter → EngineError → Runtime → Shell → User
```

Every layer must:
1. Catch errors from lower layers
2. Add context
3. Propagate upward
4. Never panic

### Logging

```
Log Event → Core Log System → Output
```

- Structured logging (JSON optional)
- Log levels: TRACE, DEBUG, INFO, WARN, ERROR
- Context: layer, component, operation

### Metrics

```
Metric Event → Collector → Aggregator → Export
```

- Operation latency
- Memory usage
- Error rates
- Throughput

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Layer Stack | 25% | All layers defined |
| Layer Specifications | 20% | Each layer detailed |
| Data Flow | 20% | Flow diagrams |
| Cross-Cutting | 15% | Error, logging, metrics |

**Overall: 20%** — Architecture defined, details pending
