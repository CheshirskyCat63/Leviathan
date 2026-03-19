# LEVIATHAN_LANGUAGE_EVOLUTION_MODEL

**Document Type:** Concept Documentation
**Status:** Planning
**Version:** 1.0.0
**Classification:** Internal / Strategic
**Audience:** Architects, Language Designers

---

## Purpose

Document the evolution path for Leviathan's simplified systems DSL / SDK language. This is not a replacement for Rust, but a layer of simplified expression for systems, tasks, and queries.

---

## 1. Purpose

### What This Is

- A **simplified expression layer** for declaring systems, tasks, and queries
- A **contract-first DSL** that compiles to ECR constructs
- An **SDK language** for game logic authors who don't need full Rust power
- A **shell language seed** that evolves into richer forms

### What This Is Not

- **NOT** a replacement for the Rust compiler
- **NOT** a general-purpose programming language
- **NOT** a dynamic/scripting language with runtime reflection
- **NOT** a complete Rust syntax duplicate

---

## 2. Evolution Path

### Phase 1: Shell Language (Current)

**Scope:** Command-line interaction with Leviathan runtime.

**Features:**
- Command tokens: `-app.verb [args]`
- Dot-chain navigation: `-physics.step.run`
- Simple argument forms: numbers, strings, paths
- Hint completion: `--hint` prefix

**Example:**
```
-physics.step.run
-physics.status --format json
-hints.list
```

---

### Phase 2: Command DSL

**Scope:** Structured command definitions with contracts.

**Features:**
- Named commands with declared effects
- Input/output contracts
- Composable command pipelines
- Validation at parse time

**Example:**
```
command physics.step {
  requires: [simulation_running]
  effects: [updates Position, Velocity]
  returns: [step_count]
}

run physics.step -> physics.status
```

---

### Phase 3: Task/Query DSL

**Scope:** Declarative task and query definitions.

**Features:**
- Task declarations with dependencies
- Query expressions with filters
- Parallel task specifications
- Result aggregation

**Example:**
```
task update_physics {
  systems: [physics_step, collision_detect]
  parallel: true
  phase: simulation
}

query active_entities {
  from: Position, Velocity
  where: Velocity.speed > 0
  select: Entity, Position
}
```

---

### Phase 4: Typed SDK Scripting Subset

**Scope:** Type-safe scripting for game logic.

**Features:**
- Typed variables and parameters
- Structured control flow (limited)
- Function definitions (restricted)
- Contract-checked calls

**Example:**
```
fn apply_gravity(entity: Entity, dt: f32) {
  let vel = entity.get<Velocity>();
  vel.y -= GRAVITY * dt;
}

system physics_integration {
  phase: simulation
  parallel: true
  body: {
    for entity in query Position, Velocity {
      apply_gravity(entity, dt);
    }
  }
}
```

---

### Phase 5: Simplified Systems Language

**Scope:** Full systems definition without full Rust complexity.

**Features:**
- System definition syntax
- Automatic contract inference
- Bounded control flow
- Explicit data flow
- No arbitrary memory access

**Example:**
```
system physics_step {
  reads: [Position, Velocity]
  writes: [CollisionCache]
  phase: simulation
  parallel: true
  
  for each (pos, vel) in (Position, Velocity) {
    pos.x += vel.x * dt;
    pos.y += vel.y * dt;
  }
}
```

---

## 3. Non-Goals

| Non-Goal | Reason |
|----------|--------|
| Replace Rust compiler | Rust is the implementation language |
| Full general-purpose language | Domain-specific for systems/queries |
| Direct unsafe/ownership exposure | Safety through contracts |
| Complete Rust syntax coverage | Simplicity over completeness |
| Runtime reflection | Compile-time contracts only |
| Dynamic typing | Type safety is core value |
| Arbitrary code execution | Bounded semantics |

---

## 4. Syntax Principles

### Token Design

| Principle | Rationale |
|-----------|-----------|
| Short tokens | Fast to type, easy to parse |
| Minimal special characters | Reduce syntax noise |
| Dot-chain style | Natural navigation |
| Spaces for expansion | Clear separation |
| Arrow-first navigation | Explicit data flow |

### Examples

```
# Dot-chain navigation
-physics.step.run

# Explicit data flow
query positions -> filter active -> transform world_space

# Contract declaration
system physics {
  reads: [Position, Velocity]
  writes: [CollisionCache]
}
```

---

## 5. Semantic Principles

| Principle | Description |
|-----------|-------------|
| **Explicit data flow** | All inputs/outputs declared |
| **Explicit contracts** | No hidden mutation |
| **Bounded runtime** | No infinite loops, recursion limits |
| **Compile-time first** | Validate before execution |
| **No hidden allocation** | Memory budget explicit |
| **Deterministic by default** | Reproducible execution |

---

## 6. Relation to ECR

```
┌─────────────────────────────────────┐
│   Language Layer (Phases 1-5)       │
│   - Produces contracts              │
│   - Produces commands               │
│   - Produces tasks/queries          │
└─────────────────────────────────────┘
                 │
                 │ Compiles to
                 ▼
┌─────────────────────────────────────┐
│   ECR (ENGENE Contract Runtime)     │
│   - Enforces contracts              │
│   - Executes with law               │
│   - Validates access                │
└─────────────────────────────────────┘
                 │
                 │ Binds to
                 ▼
┌─────────────────────────────────────┐
│   ENGENE Engine                     │
│   - Owns world state                │
│   - Provides storage                │
│   - Executes simulation             │
└─────────────────────────────────────┘
```

**Key Relationship:**
- Language produces **metadata** (contracts, commands, tasks)
- ECR provides **execution law** (validation, scheduling, access)
- Engine provides **truth** (world state, simulation)

---

## 7. Relation to Leviathan Shell

### Shell Language (Phase 1 Seed)

| Aspect | Shell Language |
|--------|----------------|
| **Focus** | Operator interaction |
| **Style** | Command-first |
| **Target** | CLI users, operators |
| **Power** | Limited to built-in commands |

### SDK Language (Phases 2-5)

| Aspect | SDK Language |
|--------|--------------|
| **Focus** | Author expression |
| **Style** | Declaration-first |
| **Target** | Game logic authors |
| **Power** | System definition, query authoring |

### Evolution

```
Shell Language (Phase 1)
    │
    ├─→ Command DSL (Phase 2)
    │       │
    │       └─→ Task/Query DSL (Phase 3)
    │               │
    │               └─→ SDK Scripting (Phase 4)
    │                       │
    │                       └─→ Systems Language (Phase 5)
    │
    └─→ Remains as operator interface
```

**Not all shell forms survive into SDK language.** Shell remains operator-focused; SDK language becomes author-focused.

---

## 8. Forbidden Mistakes

| Mistake | Consequence | Prevention |
|---------|-------------|------------|
| **Too much like full Rust** | Complexity without benefit | Keep minimal, focused |
| **Too dynamic** | Loss of safety guarantees | Compile-time contracts |
| **Reflection-heavy** | Runtime overhead, unpredictability | Static dispatch only |
| **Parse-heavy and slow** | Poor developer experience | Simple grammar, fast parser |
| **Adding syntax before semantics** | Incoherent language | Semantics first, syntax serves |

---

## 9. First Prototype Boundary

### What Counts as First Prototype

A first prototype of the language should be able to:

| Capability | Example |
|------------|---------|
| **Describe a system contract** | `system physics { reads: [...], writes: [...] }` |
| **Describe a variable operation** | `let x = query Position` |
| **Describe a task pipeline** | `run physics -> collision -> response` |

### What Is NOT in First Prototype

| Excluded | Reason |
|----------|--------|
| User-defined functions | Phase 4+ |
| Loops | Phase 4+ |
| Arbitrary expressions | Phase 4+ |
| Custom control flow | Phase 4+ |
| Generic types | Phase 5+ |

---

## 10. Implementation Strategy

### Current State (Post-A3)

| Component | Status |
|-----------|--------|
| Contract types | ✓ Implemented (runtime-contract) |
| Contract registry | ✓ Implemented (runtime-contract) |
| System macro | ✓ Implemented (leviathan-macros) |
| Shell language | Existing in shell crate |
| Command DSL | Not started |
| Task/Query DSL | Not started |
| SDK scripting | Not started |

### Next Steps

| Phase | Priority | Prerequisites |
|-------|----------|---------------|
| Phase 2: Command DSL | After B1 | ViewBuilder prototype |
| Phase 3: Task/Query DSL | After C1 | Schedule prototype |
| Phase 4: SDK Scripting | After MVP | Full ECR MVP |
| Phase 5: Systems Language | Wave 2+ | Production ECR |

---

## Document Status

| Section | Completion |
|---------|------------|
| Purpose | 100% |
| Evolution Path | 100% |
| Non-Goals | 100% |
| Syntax Principles | 100% |
| Semantic Principles | 100% |
| ECR Relation | 100% |
| Shell Relation | 100% |
| Forbidden Mistakes | 100% |
| First Prototype | 100% |

**Overall: 100%** — Language evolution model documented
