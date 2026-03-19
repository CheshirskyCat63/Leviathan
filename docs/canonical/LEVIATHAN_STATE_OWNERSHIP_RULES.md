# LEVIATHAN_STATE_OWNERSHIP_RULES

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define strict rules for state ownership across Leviathan. State ownership determines who creates, reads, modifies, and releases each piece of state. Ambiguous ownership leads to bugs, race conditions, and memory leaks.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)
- [LEVIATHAN_CROSS_APP_LAWS.md](LEVIATHAN_CROSS_APP_LAWS.md)

---

## State Ownership Principles

### Principle 1: Single Owner

Every piece of state has exactly one owner.

**Rule:** State is owned by the component that creates it.

**Violation:** Multiple components modify same state.

**Consequence:** Race conditions, undefined behavior.

---

### Principle 2: Explicit Ownership

Ownership is explicit in code, not implicit.

**Rule:** Every state variable has documented owner.

**Violation:** State created without clear owner.

**Consequence:** Memory leaks, unclear responsibility.

---

### Principle 3: No Hidden State

All state is visible and traceable.

**Rule:** No global mutable state without explicit ownership.

**Violation:** Hidden state in static variables.

**Consequence:** Impossible to test, debug, or reason about.

---

### Principle 4: Bounded State

All state has explicit bounds.

**Rule:** Every state container has maximum size.

**Violation:** Unbounded collections.

**Consequence:** Memory exhaustion, OOM.

---

### Principle 5: Transient State

State is transient unless explicitly persistent.

**Rule:** State is released after use unless stored.

**Violation:** State never released.

**Consequence:** Memory leak.

---

## State Categories

### Category 1: Platform State

State owned by platform core.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Platform metadata | Core | Process lifetime | < 1KB |
| Error registry | Core | Process lifetime | Static |
| Log configuration | Core | Process lifetime | < 1KB |
| Protocol registry | Protocol | Process lifetime | < 10KB |
| Type registry | Protocol | Process lifetime | < 10KB |

**Access:** Read-only to all layers.

**Modification:** None after initialization.

---

### Category 2: Configuration State

State owned by config layer.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Config values | Config | Process lifetime | < 100KB |
| Config cache | Config | Process lifetime | < 100KB |

**Access:** Read-only to all layers.

**Modification:** None after load (immutable).

---

### Category 3: Shell State

State owned by shell layer.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Input buffer | Shell | Command duration | < 1KB |
| Parser state | Shell | Command duration | < 1KB |
| AST nodes | Shell | Command duration | < 10KB |
| History | Shell | Process lifetime | < 100KB |
| Output buffer | Shell | Command duration | < 10KB |

**Access:** Shell only.

**Modification:** Shell only.

---

### Category 4: Router State

State owned by router layer.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Route table | Router | Process lifetime | < 50KB |
| Middleware chain | Router | Process lifetime | < 10KB |

**Access:** Router only.

**Modification:** None after registration.

---

### Category 5: Hint State

State owned by hints layer.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Hint cache | Hints | Process lifetime | < 500KB |
| Provider registry | Hints | Process lifetime | < 10KB |

**Access:** Hints layer only.

**Modification:** Hints layer only.

---

### Category 6: Memory State

State owned by memory layer.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Memory pools | Memory | Process lifetime | Configurable |
| Allocation stats | Memory | Process lifetime | < 100KB |

**Access:** Memory layer only.

**Modification:** Memory layer only.

---

### Category 7: App State

State owned by individual apps.

| App | State | Owner | Lifetime | Bound |
|-----|-------|-------|----------|-------|
| init | None (transient) | — | — | — |
| contracts | Contract cache | contracts | Process lifetime | < 100KB |
| schedule | Task queue | schedule | Process lifetime | < 200KB |
| storage | Key-value store | storage | Process lifetime | < 5MB |
| trace | Trace buffer | trace | Session duration | < 10MB |
| bench | Benchmark data | bench | Session duration | < 2MB |
| alloc | Allocation stats | alloc | Process lifetime | < 100KB |
| laws | Law registry | laws | Process lifetime | < 100KB |
| determinism | Determinism state | determinism | Process lifetime | < 200KB |
| bridge | Bridge buffers | bridge | Connection duration | < 500KB |

**Access:** App only.

**Modification:** App only.

---

### Category 8: Adapter State

State owned by adapter layer.

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| Engine connection | Adapter | Connection duration | N/A |
| Capability cache | Adapter | Process lifetime | < 10KB |
| Error translations | Adapter | Process lifetime | Static |

**Access:** Adapter only.

**Modification:** Adapter only.

---

### Category 9: Engine State

State owned by engine (external).

| State | Owner | Lifetime | Bound |
|-------|-------|----------|-------|
| All game state | Engine | Engine lifetime | Unbounded (engine owns) |

**Access:** Adapter only (via query).

**Modification:** Engine only (via adapter calls).

---

## State Access Rules

### Read Access

| State Category | Can Read | Cannot Read |
|----------------|----------|-------------|
| Platform | All layers | None |
| Configuration | All layers | None |
| Shell | Shell | All other layers |
| Router | Router | All other layers |
| Hints | Hints | All other layers |
| Memory | Memory | All other layers |
| App | Owning app only | All other apps/layers |
| Adapter | Owning adapter | All other layers |
| Engine | Adapter only | All other layers |

### Write Access

| State Category | Can Write | Cannot Write |
|----------------|-----------|--------------|
| Platform | None (immutable) | All layers |
| Configuration | None (immutable) | All layers |
| Shell | Shell | All other layers |
| Router | None (static) | All layers |
| Hints | Hints | All other layers |
| Memory | Memory | All other layers |
| App | Owning app only | All other apps/layers |
| Adapter | Owning adapter | All other layers |
| Engine | Engine only | All Leviathan layers |

---

## State Lifecycle Rules

### Creation Rules

| Rule | Description |
|------|-------------|
| Owner creates | Only owner can create state |
| Explicit creation | Creation must be explicit, not implicit |
| Bounded creation | Creation must respect bounds |
| Documented creation | Creation point must be documented |

### Modification Rules

| Rule | Description |
|------|-------------|
| Owner modifies | Only owner can modify state |
| No hidden modification | All modifications traceable |
| Atomic modification | Modifications are atomic or transactional |
| Validated modification | Modifications are validated |

### Destruction Rules

| Rule | Description |
|------|-------------|
| Owner destroys | Only owner can destroy state |
| Explicit destruction | Destruction must be explicit |
| Complete destruction | All resources released |
| No dangling references | References invalidated after destruction |

---

## Forbidden State Patterns

### Pattern 1: Shared Mutable State

**Definition:** State that can be modified by multiple components.

**Example:**
```
static mut GLOBAL_STATE: State = State::new();
// Component A modifies
// Component B modifies
// No clear owner
```

**Forbidden Reason:** Race conditions, undefined behavior.

**Alternative:** Each component owns its own state, communicates via protocols.

---

### Pattern 2: Hidden Global State

**Definition:** State stored in static variables without explicit ownership.

**Example:**
```
static CACHE: Lazy<Cache> = Lazy::new(|| Cache::new());
// Who owns this?
// Who can modify?
// When is it released?
```

**Forbidden Reason:** Unclear ownership, cannot test, cannot reason about.

**Alternative:** Explicit state owned by specific component.

---

### Pattern 3: Unbounded State

**Definition:** State that can grow without limit.

**Example:**
```
struct Cache {
    entries: HashMap<K, V>,  // No size limit
}
```

**Forbidden Reason:** Memory exhaustion.

**Alternative:** Bounded collection with eviction policy.

---

### Pattern 4: Leaked State

**Definition:** State that is never released.

**Example:**
```
fn process() {
    let state = allocate_state();
    // Never released
}
```

**Forbidden Reason:** Memory leak.

**Alternative:** Explicit release in finally/cleanup block.

---

### Pattern 5: Cross-Layer State

**Definition:** State that belongs to one layer but is accessed by another.

**Example:**
```
// In app layer
use leviathan_shell::PARSER_STATE;  // Accessing shell state
```

**Forbidden Reason:** Violates layer boundaries.

**Alternative:** Access via protocol, not direct reference.

---

### Pattern 6: Engine State in Core

**Definition:** Engine-specific state stored in core layer.

**Example:**
```
// In leviathan-core
struct EngineState {
    entities: Vec<Entity>,  // Engine type in core
}
```

**Forbidden Reason:** Violates adapter boundary law.

**Alternative:** Engine state owned by adapter or engine.

---

## State Ownership Matrix

### By Layer

| Layer | Owns | Does Not Own |
|-------|------|--------------|
| Engine | All game state | Leviathan state |
| Adapter | Connection, capabilities | Engine state, core state |
| Protocol | None (stateless) | Any state |
| Core | Platform metadata | App state, engine state |
| Config | Configuration | Any other state |
| Shell | Input, parser, history | App state |
| Hints | Hint cache | Any other state |
| Router | Route table | App state |
| Memory | Pools, stats | App state |
| Apps | App-specific state | Other app state |

### By Component

| Component | Owns | Does Not Own |
|-----------|------|--------------|
| init | Nothing (transient) | Any state |
| contracts | Contract cache | Other app state |
| schedule | Task queue | Storage state |
| storage | Key-value store | Schedule state |
| trace | Trace buffer | Storage state |
| bench | Benchmark data | Trace state |
| alloc | Allocation stats | Memory pools |
| laws | Law registry | Contract cache |
| determinism | Determinism state | Any other state |
| bridge | Bridge buffers | External state |

---

## State Transfer Rules

### When State Can Transfer

| From | To | Condition |
|------|-----|-----------|
| Shell | App | Command data passed to handler |
| App | Storage | Data stored explicitly |
| App | Trace | Events logged explicitly |
| Adapter | App | Query results returned |

### When State Cannot Transfer

| From | To | Reason |
|------|-----|--------|
| App A | App B | Apps do not share state |
| Core | Engine | Core does not know engine |
| Engine | Core | Engine does not know core |

### Transfer Protocol

When state is transferred:

1. **Ownership transfers** — Receiver becomes new owner
2. **Sender releases** — Sender no longer owns
3. **Explicit transfer** — Transfer is explicit in code
4. **Documented** — Transfer point documented

---

## State Isolation

### Isolation Guarantee

Each app's state is isolated from other apps.

**Guarantee:** App A cannot access App B's state directly.

**Mechanism:** Apps communicate via protocols only.

**Violation:** Direct access to another app's state.

**Consequence:** Architecture violation, PR rejected.

### Isolation Verification

| Check | Method |
|-------|--------|
| Import check | No app imports another app |
| Access check | No direct state access |
| Communication check | All communication via protocol |

---

## Failure Isolation

### State Failure Containment

When state operation fails:

| Failure | Containment |
|---------|-------------|
| Allocation fail | Fail operation, do not corrupt other state |
| State corrupt | Isolate to owning component |
| State overflow | Fail explicitly, do not overflow other components |

### Recovery Rules

| Failure | Recovery |
|---------|----------|
| Transient state fail | Discard state, continue |
| Persistent state fail | Restore from backup or fail explicitly |
| Shared state fail | Isolate, do not affect other components |

---

## Pass/Fail Interpretation

### Ownership Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Single owner | Every state has one owner | Multiple owners |
| Explicit ownership | All ownership documented | Undocumented state |
| No hidden state | All state visible | Hidden global state |
| Bounded state | All state bounded | Unbounded state |
| Transient state | State released | State leaked |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Ownership Principles | 30% | 5 principles |
| State Categories | 35% | 9 categories |
| Access Rules | 30% | Read/write rules |
| Lifecycle Rules | 30% | Create/modify/destroy |
| Forbidden Patterns | 35% | 6 patterns |
| Ownership Matrix | 30% | By layer and component |
| Transfer Rules | 25% | When/how state transfers |
| Failure Isolation | 25% | Containment rules |

**Overall: 30%** — State ownership rules complete
