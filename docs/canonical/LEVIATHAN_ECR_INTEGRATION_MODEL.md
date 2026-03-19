# LEVIATHAN_ECR_INTEGRATION_MODEL

**Document Type:** Canonical Integration Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Technical Leads, Systems Architects

---

## Purpose

Define the boundary between Leviathan platform, ECR (ENGENE Contract Runtime), and ENGENE engine. Establish shared vocabulary, ownership boundaries, and integration rules.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](../canonical/LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)
- [ECR_00_MASTER_MODEL.md](ECR_00_MASTER_MODEL.md)

---

## System Boundary Overview

### Three-Layer Architecture

```
┌─────────────────────────────────────────────────────────┐
│                     LEVIATHAN                           │
│  Platform Layer: Shell, Apps, Config, CLI              │
│  Ownership: User interaction, commands, orchestration   │
└─────────────────────────────────────────────────────────┘
                          │
                          │ Commands / Contracts
                          ▼
┌─────────────────────────────────────────────────────────┐
│                        ECR                              │
│  Runtime Layer: Contracts, Views, Scheduler, Telemetry │
│  Ownership: Execution law, access discipline           │
└─────────────────────────────────────────────────────────┘
                          │
                          │ Engine Binding / Views
                          ▼
┌─────────────────────────────────────────────────────────┐
│                      ENGENE                             │
│  Engine Layer: ECS, Physics, Rendering, Simulation     │
│  Ownership: Simulation truth, world state              │
└─────────────────────────────────────────────────────────┘
```

---

## Ownership Boundaries

### Leviathan Owns

| Domain | Description |
|--------|-------------|
| User interaction | CLI, shell, commands |
| Command parsing | Tokenization, AST, dispatch |
| App logic | Domain-specific operations |
| Configuration | Config loading, validation |
| Orchestration | App coordination, lifecycle |
| Telemetry aggregation | Cross-app metrics |

### ECR Owns

| Domain | Description |
|--------|-------------|
| System contracts | Access declarations, scheduling hints |
| Access views | Narrow typed access to world |
| Execution schedule | Parallel batches, dependencies |
| Runtime telemetry | System timing, allocation tracking |
| Determinism | Reproducible execution |
| Architecture laws | Structural enforcement |

### ENGENE Owns

| Domain | Description |
|--------|-------------|
| World state | All entity and component data |
| Simulation | Physics, game logic, AI |
| Rendering | Graphics, visualization |
| Storage | ECS storage, queries |
| Engine lifecycle | Initialization, shutdown |

---

## Shared Concepts

### Source of Truth by Concept

| Concept | Source of Truth | Document |
|---------|-----------------|----------|
| Command syntax | Leviathan | LEVIATHAN_05_LANGUAGE_MODEL.md |
| Token types | Leviathan | LEVIATHAN_VOCABULARY_FREEZE.md |
| System contract | ECR | ECR_01_SYSTEM_CONTRACT_DSL.md |
| Access view | ECR | ECR_02_WORLD_ACCESS_VIEWS.md |
| Execution phase | ECR | ECR_04_PARALLEL_SCHEDULE_BUILDER.md |
| Entity ID | ENGENE | Engine documentation |
| Component type | ENGENE | Engine documentation |
| World state | ENGENE | Engine documentation |
| Adapter binding | Leviathan | LEVIATHAN_04_ADAPTER_BOUNDARY.md |
| Adapter capability | Leviathan | LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md |

### Terminology Mapping

| Leviathan Term | ECR Term | ENGENE Term | Relationship |
|----------------|----------|-------------|--------------|
| Command | System invocation | N/A | Leviathan triggers ECR |
| App | Domain | N/A | Leviathan concept |
| Route | System dispatch | N/A | Leviathan routing |
| N/A | Contract | N/A | ECR concept |
| N/A | View | Storage access | ECR provides view to ENGENE storage |
| N/A | Phase | N/A | ECR concept |
| N/A | Schedule | Execution graph | ECR builds schedule |
| N/A | System | System | ECR/ENGENE shared |
| N/A | Component | Component | ECR/ENGENE shared |
| N/A | Entity | Entity | ECR/ENGENE shared |

---

## Integration Points

### Point 1: Command → System Invocation

**Leviathan → ECR**

| Aspect | Description |
|--------|-------------|
| Trigger | User executes command |
| Leviathan role | Parse command, dispatch to app |
| ECR role | Execute system with contract |
| Data flow | Command → System invocation |

**Example:**
```
User: -physics.step.run
Leviathan: Parse command, route to physics app
Physics app: Invoke ECR system with contract
ECR: Execute physics system with view
```

---

### Point 2: View → Storage Access

**ECR → ENGENE**

| Aspect | Description |
|--------|-------------|
| Trigger | System execution |
| ECR role | Construct view from contract |
| ENGENE role | Provide storage access |
| Data flow | View → Storage → Data |

**Example:**
```
ECR: Construct PhysicsView {
    position: WriteStorage<Position>,
    velocity: WriteStorage<Velocity>,
}
ENGENE: Provide storage references
System: Access components through view
```

---

### Point 3: Telemetry Aggregation

**ECR → Leviathan**

| Aspect | Description |
|--------|-------------|
| Trigger | System execution complete |
| ECR role | Collect timing, allocations |
| Leviathan role | Aggregate cross-app metrics |
| Data flow | ECR telemetry → Leviathan aggregation |

**Example:**
```
ECR: System timing = 2.5ms
Leviathan: Aggregate all system timings
Report: Frame breakdown by app/system
```

---

### Point 4: Adapter Binding

**Leviathan → ECR → ENGENE**

| Aspect | Description |
|--------|-------------|
| Trigger | Engine operation needed |
| Leviathan role | Provide adapter binding |
| ECR role | Use adapter through contract |
| ENGENE role | Execute engine operation |

**Example:**
```
Leviathan: Register ENGENE adapter
ECR: Query adapter capabilities
ENGENE: Execute via adapter binding
```

---

## Leviathan Apps Using ECR

### App Structure with ECR

```
App {
    name: String,
    contracts: Vec<SystemContract>,  // ECR contracts
    views: Vec<ViewDescriptor>,      // ECR views
    systems: Vec<System>,            // ECR systems
    routes: Vec<Route>,              // Leviathan routes
    hints: Vec<HintProvider>,        // Leviathan hints
}
```

### App Integration Pattern

```
1. App defines systems with contracts
2. App registers contracts with ECR
3. App registers routes with Leviathan
4. Leviathan dispatches command to app
5. App invokes ECR system
6. ECR executes with view
7. ECR collects telemetry
8. Leviathan aggregates results
```

### Example: Physics App

```
// App definition
PhysicsApp {
    name: "physics",
    
    // ECR contracts
    contracts: [
        PhysicsStepContract {
            phase: Simulation,
            reads: [Mass, Collider],
            writes: [Position, Velocity],
            parallel: WithinPhase,
            hot: true,
            deterministic: true,
        },
    ],
    
    // Leviathan routes
    routes: [
        "-physics.step.run" -> physics_step_system,
        "-physics.status" -> physics_status,
    ],
    
    // Leviathan hints
    hints: [
        PhysicsHintProvider,
    ],
}
```

---

## What Leviathan Must NOT Do

### Forbidden: Direct Engine Access

```
FORBIDDEN: Leviathan app directly accesses ENGENE storage
```

**Reason:** Bypasses ECR access discipline.

**Alternative:** Use ECR views.

---

### Forbidden: Define System Contracts

```
FORBIDDEN: Leviathan defines its own contract format
```

**Reason:** ECR owns contract definition.

**Alternative:** Use ECR contract DSL.

---

### Forbidden: Build Execution Schedule

```
FORBIDDEN: Leviathan builds its own parallel schedule
```

**Reason:** ECR owns scheduling.

**Alternative:** Use ECR schedule builder.

---

### Forbidden: Own World State

```
FORBIDDEN: Leviathan stores entity/component data
```

**Reason:** ENGENE owns simulation truth.

**Alternative:** Access through ECR views.

---

### Forbidden: Duplicate Telemetry

```
FORBIDDEN: Leviathan implements its own system timing
```

**Reason:** ECR owns runtime telemetry.

**Alternative:** Aggregate ECR telemetry.

---

## What ECR Must NOT Do

### Forbidden: User Interaction

```
FORBIDDEN: ECR handles CLI or shell
```

**Reason:** Leviathan owns user interaction.

**Alternative:** Leviathan dispatches to ECR.

---

### Forbidden: Command Parsing

```
FORBIDDEN: ECR parses user commands
```

**Reason:** Leviathan owns command parsing.

**Alternative:** Leviathan invokes ECR systems.

---

### Forbidden: Own Simulation Truth

```
FORBIDDEN: ECR stores entity/component data
```

**Reason:** ENGENE owns simulation truth.

**Alternative:** Access through views.

---

### Forbidden: Engine-Specific Logic

```
FORBIDDEN: ECR implements engine-specific operations
```

**Reason:** ECR is engine-agnostic.

**Alternative:** Use adapter binding.

---

## What ENGENE Must NOT Do

### Forbidden: Know About Leviathan

```
FORBIDDEN: ENGENE imports Leviathan types
```

**Reason:** Engine is independent.

**Alternative:** Engine exposes API, Leviathan adapts.

---

### Forbidden: Know About ECR

```
FORBIDDEN: ENGENE imports ECR types
```

**Reason:** Engine is independent.

**Alternative:** Engine exposes storage API, ECR wraps in views.

---

### Forbidden: Handle User Commands

```
FORBIDDEN: ENGENE parses user commands
```

**Reason:** Engine is simulation-focused.

**Alternative:** Leviathan dispatches to engine via adapter.

---

## Integration Rules

### Rule 1: Single Source of Truth

| Domain | Owner | No Other Sources |
|--------|-------|------------------|
| World state | ENGENE | ECR and Leviathan do not store |
| Contracts | ECR | Leviathan uses ECR contracts |
| Commands | Leviathan | ECR and ENGENE do not parse |

### Rule 2: Unidirectional Dependency

```
Leviathan → ECR → ENGENE
```

**No reverse dependencies.**

### Rule 3: Explicit Boundaries

| Boundary | Mechanism |
|----------|-----------|
| Leviathan ↔ ECR | System contracts, views |
| ECR ↔ ENGENE | Storage API, adapter binding |
| Leviathan ↔ ENGENE | Adapter only (no direct access) |

### Rule 4: No Leakage

| From | To | No Leakage Of |
|------|-----|---------------|
| ENGENE | ECR | Engine types |
| ENGENE | Leviathan | Engine types |
| ECR | Leviathan | Schedule internals |

---

## Integration Testing

### Test Categories

| Category | Description |
|----------|-------------|
| Contract integration | Leviathan apps use ECR contracts |
| View integration | ECR views access ENGENE storage |
| Telemetry integration | ECR telemetry aggregates to Leviathan |
| Adapter integration | Leviathan adapter works with ECR |

### Integration Tests

| Test | Description |
|------|-------------|
| Command to system | Command triggers ECR system |
| View to storage | View accesses ENGENE storage |
| Telemetry flow | ECR timing reaches Leviathan |
| Adapter flow | Adapter works end-to-end |

---

## Migration Path

### From Pure Leviathan to Leviathan + ECR

| Step | Action |
|------|--------|
| 1 | Identify hot systems in Leviathan apps |
| 2 | Define contracts for hot systems |
| 3 | Generate views from contracts |
| 4 | Migrate systems to use views |
| 5 | Enable ECR scheduler |
| 6 | Enable ECR telemetry |
| 7 | Validate performance |

### Migration Rules

| Rule | Description |
|------|-------------|
| Incremental | Migrate one system at a time |
| Validated | Each migration validated by tests |
| Measured | Performance measured at each step |
| Reversible | Can roll back if regression |

---

## Document Status

| Section | Completion |
|---------|------------|
| Boundary Overview | 100% |
| Ownership Boundaries | 100% |
| Shared Concepts | 100% |
| Integration Points | 100% |
| Leviathan Apps with ECR | 100% |
| Forbidden Actions | 100% |
| Integration Rules | 100% |
| Testing | 100% |
| Migration Path | 100% |

**Overall: 100%** — Integration Model canonical
