# ECR Interposition Model

**Document Type:** Canonical Architecture Specification
**Status:** Canonical
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Architects

---

## Purpose

Define ECR as an **execution interposition layer** between authored Rust systems and host execution substrate.

This is NOT a helper library. This is a membrane that intercepts, validates, and controls execution.

---

## Core Definition

### What ECR Is

**ECR is an execution interposition layer.**

It sits between:
- **Above:** Authored Rust systems (user code)
- **Below:** Host execution substrate (engine, runtime, database, etc.)

### What ECR Does

ECR **intercepts**:
- Access patterns
- Execution scheduling
- Parallel dispatch
- Timing and telemetry
- Capability negotiation

ECR **does NOT intercept**:
- Core Rust semantics
- Host truth ownership
- Engine-specific domain logic
- Memory layout
- Data representation

---

## Position in Stack

### Full Stack

```
┌─────────────────────────────────────────────────────────┐
│                    Authored Rust Code                    │
│              (Systems, Functions, Logic)                 │
└─────────────────────────┬───────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                  ECR Interposition Layer                 │
│                                                         │
│  ┌─────────────────┐  ┌─────────────────┐              │
│  │ leviathan-macros│  │ Runtime Contract│              │
│  │ (Contract DSL)  │→ │ (Formal Model)  │              │
│  └─────────────────┘  └────────┬────────┘              │
│                                │                        │
│  ┌─────────────────┐  ┌────────▼────────┐              │
│  │ Scheduler       │  │ Host Adapter    │              │
│  │ (Execution Law) │→ │ (Host Boundary) │              │
│  └─────────────────┘  └────────┬────────┘              │
│                                │                        │
│  ┌─────────────────┐           │                        │
│  │ Telemetry       │           │                        │
│  │ (Measurement)   │           │                        │
│  └─────────────────┘           │                        │
└────────────────────────────────┼────────────────────────┘
                                 │
                                 ▼
┌─────────────────────────────────────────────────────────┐
│                    Host Substrate                        │
│          (ENGENE, Bevy, Database, File System, etc.)     │
└─────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Role | Intercepts |
|-----------|------|------------|
| `leviathan-macros` | Contract extraction | Source → Descriptor |
| `engene-runtime-contract` | Formal model | Access patterns |
| `engene-scheduler` | Execution law | Scheduling, parallelization |
| `ecr-host-adapter` | Host boundary | Capability, storage |
| `engene-telemetry` | Measurement | Timing, overhead |

---

## What Is Intercepted

### 1. Access Patterns

**Intercepted:** Direct data access

**Mechanism:**
- System declares access via `#[system]` macro
- Access converted to `AccessDescriptor`
- Validated against host capabilities
- Narrow view granted via `StorageBinding`

**Result:**
- No direct `&mut World` access
- No uncontrolled data mutation
- Access is explicit and validated

```rust
// Before ECR (direct access)
fn system(world: &mut World) {
    let pos = world.get_mut::<Position>(entity);
}

// After ECR (interposed access)
#[system(reads = [Velocity], writes = [Position])]
fn physics(vel: View<Velocity>, mut pos: ViewMut<Position>) {
    // Access is already validated and narrowed
}
```

---

### 2. Execution Scheduling

**Intercepted:** When and how systems run

**Mechanism:**
- Systems declare phase
- Scheduler builds dependency graph
- Schedule plan enforces order
- No arbitrary execution

**Result:**
- Execution is deterministic
- Dependencies are explicit
- No hidden ordering

---

### 3. Parallel Dispatch

**Intercepted:** Which systems run concurrently

**Mechanism:**
- Access patterns analyzed for conflicts
- Non-conflicting systems marked parallel
- Conflicting systems serialized
- Parallel execution is safe by default

**Result:**
- Parallelism is automatic
- No data races
- Maximum safe parallelism

---

### 4. Timing and Telemetry

**Intercepted:** How long systems take

**Mechanism:**
- Systems timed automatically
- Hot paths identified
- Overhead measured
- Violations detected

**Result:**
- Performance is visible
- Regressions caught
- Optimization guided

---

### 5. Capability Negotiation

**Intercepted:** What operations are allowed

**Mechanism:**
- Host reports capabilities
- Systems declare requirements
- Requirements matched against capabilities
- Unsupported operations rejected

**Result:**
- No runtime surprises
- Graceful degradation
- Clear error messages

---

## What Is NOT Intercepted

### Core Rust Semantics

ECR does NOT change:
- Type system
- Ownership rules
- Borrowing rules
- Lifetime rules
- Function semantics

Systems are still Rust functions. They follow Rust rules.

### Host Truth Ownership

ECR does NOT own:
- Data storage
- Entity management
- Component lifecycle
- Resource lifecycle

The host owns all truth. ECR only provides narrow views.

### Engine-Specific Domain Logic

ECR does NOT know about:
- Physics simulation
- Rendering pipelines
- AI systems
- Game logic

ECR is domain-agnostic. It only knows access patterns and execution.

### Memory Layout

ECR does NOT control:
- Data layout
- Memory allocation
- Cache optimization
- SIMD arrangement

The host controls memory. ECR only controls access.

---

## Execution Packet Model

### From System to Execution Packet

```
┌─────────────────┐
│ Authored System │
│   fn physics()  │
└────────┬────────┘
         │
         ▼ leviathan-macros extracts contract
┌─────────────────┐
│ SystemDescriptor│
│ - reads: [...]  │
│ - writes: [...] │
│ - phase: Sim    │
│ - parallel: yes │
└────────┬────────┘
         │
         ▼ Scheduler builds plan
┌─────────────────┐
│ ExecutionPacket │
│ - system_id     │
│ - access_grants │
│ - dependencies  │
│ - parallel_safe │
└────────┬────────┘
         │
         ▼ Host adapter prepares
┌─────────────────┐
│ HostWorkItem    │
│ - system_fn     │
│ - narrow_views  │
│ - ready: bool   │
└────────┬────────┘
         │
         ▼ Dispatched to host
┌─────────────────┐
│ Host Execution  │
│ (ENGENE/...)    │
└─────────────────┘
```

### Execution Packet Properties

| Property | Guarantee |
|----------|-----------|
| Access | Validated, narrow, safe |
| Dependencies | Resolved, ordered |
| Parallelism | Conflicts detected, safe |
| Capability | Negotiated, granted |
| Timing | Bounded, measured |

---

## Parallel Dispatch Law

### Law

**ECR automatically parallelizes systems that do not conflict on access.**

### Conflict Detection

| System A | System B | Conflict? | Parallel? |
|----------|----------|-----------|-----------|
| Read X | Read X | No | Yes |
| Read X | Write X | Yes | No |
| Write X | Write X | Yes | No |
| Read X | Read Y | No | Yes |
| Read X | Write Y | No | Yes |

### Dispatch Algorithm

```
1. Group systems by phase
2. For each phase:
   a. Build conflict graph from access patterns
   b. Find maximum parallel set
   c. Schedule non-conflicting systems in parallel
   d. Serialize conflicting systems
3. Execute phases in order
```

### Guarantee

**If two systems run in parallel, they are guaranteed not to conflict.**

No data races. No undefined behavior. No manual synchronization needed.

---

## Overhead Law

### The Iron Law

**ECR must behave as a near-zero idle, bounded-overhead execution interposition layer whose total cost is lower than the load it eliminates.**

### Breakdown

| State | Budget | Reason |
|-------|--------|--------|
| Idle | < 0.1% CPU | No work, no cost |
| Active | < 1% CPU | Bounded overhead |
| Memory | < 1MB | Static allocation |
| Allocations | 0 in hot path | No hidden cost |
| Latency | < 0.1ms per frame | Bounded contribution |

### Net Effect

| Scenario | Requirement |
|----------|-------------|
| ECR adds overhead | Must provide benefit |
| ECR reduces load | OK to have overhead |
| Net effect | Must be positive or neutral |

### Measurement

```
Net Effect = (Host without ECR) - (Host with ECR)

If Net Effect > 0: PASS (ECR helps)
If Net Effect = 0: PASS (ECR is neutral)
If Net Effect < 0: FAIL (ECR hurts)
```

---

## Why Not a Compiler Replacement

### What ECR Is NOT

ECR is NOT:
- A new programming language
- A Rust compiler replacement
- A syntax extension
- A macro-only DSL that generates arbitrary code

### What ECR IS

ECR IS:
- A runtime interposition layer
- A contract enforcement system
- An execution membrane
- A safety and performance layer

### The Distinction

| Approach | What It Does |
|----------|--------------|
| New language | Replaces Rust |
| Compiler plugin | Changes compilation |
| ECR | Intercepts at runtime |

### Why This Matters

- ECR works with standard Rust
- ECR does not require custom toolchain
- ECR does not break IDE support
- ECR does not change semantics

---

## Future Path Toward Simplified SDK Layer

### Current State

ECR is a runtime interposition layer. Systems are authored in Rust with macros.

### Future Possibility

A simplified SDK layer could:
- Provide more ergonomic API
- Reduce macro complexity
- Offer better error messages
- Enable visual tooling

### Not Yet

This is a **trajectory**, not current implementation.

The interposition model is the foundation. SDK ergonomics come later.

---

## Integration Points

### For Host Implementers

| Task | Component |
|------|-----------|
| Implement `HostAdapter` | `ecr-host-adapter` |
| Report capabilities | `HostCapabilities` |
| Provide storage | Host-owned |
| Execute work | Host runtime |

### For System Authors

| Task | Component |
|------|-----------|
| Define system | `#[system]` macro |
| Declare access | `reads`, `writes` |
| Specify phase | `phase` parameter |
| Get views | Function parameters |

### For ECR Extenders

| Task | Component |
|------|-----------|
| Add new phases | `engene-scheduler` |
| Add new capabilities | `ecr-host-adapter` |
| Add new telemetry | `engene-telemetry` |
| Add new validation | `engene-runtime-contract` |

---

## Verification

### ECR Is Correct If

- [ ] All access goes through interposition
- [ ] No direct host access from systems
- [ ] Execution is scheduled, not arbitrary
- [ ] Parallelism is safe by construction
- [ ] Overhead is bounded and measured
- [ ] Host truth remains in host

### ECR Is NOT Correct If

- [ ] Systems bypass interposition
- [ ] Direct `&mut World` access allowed
- [ ] Execution order is arbitrary
- [ ] Parallelism has data races
- [ ] Overhead is unbounded
- [ ] ECR owns data

---

## Document Status

| Section | Completion |
|---------|------------|
| Core Definition | 100% |
| Position in Stack | 100% |
| What Is Intercepted | 100% |
| What Is NOT Intercepted | 100% |
| Execution Packet Model | 100% |
| Parallel Dispatch Law | 100% |
| Overhead Law | 100% |
| Why Not Compiler | 100% |
| Future Path | 100% |

**Overall: 100%** — Interposition Model Canonical
