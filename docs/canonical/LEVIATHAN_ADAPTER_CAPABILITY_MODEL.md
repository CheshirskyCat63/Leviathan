# LEVIATHAN_ADAPTER_CAPABILITY_MODEL

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Adapter Developers

---

## Purpose

Define the capability model for engine adapters. Capabilities describe what an engine supports, allowing apps to query before use and fail gracefully when features are unavailable.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)
- [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)

---

## Capability Model Overview

### Purpose of Capabilities

Engines differ in functionality. An adapter exposes what its engine supports through capabilities. Apps query capabilities before using features.

### Capability Principles

| Principle | Description |
|-----------|-------------|
| Explicit | Capabilities are explicitly declared |
| Queryable | Apps can query capabilities at runtime |
| Immutable | Capabilities do not change after initialization |
| Complete | All engine features have corresponding capabilities |
| Fail-safe | Missing capability results in explicit error, not crash |

---

## Capability Categories

### Category 1: Entity Capabilities

Capabilities related to entity management.

| Capability | Description | Required |
|------------|-------------|----------|
| `entities.create` | Can create entities | No |
| `entities.destroy` | Can destroy entities | No |
| `entities.query` | Can query entities | No |
| `entities.iterate` | Can iterate over entities | No |
| `entities.get_component` | Can get entity components | No |
| `entities.set_component` | Can set entity components | No |

### Category 2: Component Capabilities

Capabilities related to component management.

| Capability | Description | Required |
|------------|-------------|----------|
| `components.register` | Can register component types | No |
| `components.query` | Can query components | No |
| `components.iterate` | Can iterate over components | No |
| `components.get` | Can get component data | No |
| `components.set` | Can set component data | No |

### Category 3: System Capabilities

Capabilities related to system execution.

| Capability | Description | Required |
|------------|-------------|----------|
| `systems.register` | Can register systems | No |
| `systems.enable` | Can enable/disable systems | No |
| `systems.query` | Can query system state | No |
| `systems.schedule` | Can schedule system execution | No |

### Category 4: Resource Capabilities

Capabilities related to resource management.

| Capability | Description | Required |
|------------|-------------|----------|
| `resources.create` | Can create resources | No |
| `resources.destroy` | Can destroy resources | No |
| `resources.get` | Can get resource data | No |
| `resources.set` | Can set resource data | No |

### Category 5: Event Capabilities

Capabilities related to event handling.

| Capability | Description | Required |
|------------|-------------|----------|
| `events.subscribe` | Can subscribe to events | No |
| `events.publish` | Can publish events | No |
| `events.query` | Can query event history | No |

### Category 6: Query Capabilities

Capabilities related to world queries.

| Capability | Description | Required |
|------------|-------------|----------|
| `queries.create` | Can create queries | No |
| `queries.execute` | Can execute queries | No |
| `queries.iterate` | Can iterate query results | No |

### Category 7: State Capabilities

Capabilities related to engine state.

| Capability | Description | Required |
|------------|-------------|----------|
| `state.snapshot` | Can create state snapshot | No |
| `state.restore` | Can restore state from snapshot | No |
| `state.serialize` | Can serialize state | No |
| `state.deserialize` | Can deserialize state | No |

### Category 8: Timing Capabilities

Capabilities related to timing and scheduling.

| Capability | Description | Required |
|------------|-------------|----------|
| `timing.frame_time` | Can get frame time | No |
| `timing.fixed_update` | Has fixed update loop | No |
| `timing.variable_update` | Has variable update loop | No |

### Category 9: Physics Capabilities

Capabilities related to physics simulation.

| Capability | Description | Required |
|------------|-------------|----------|
| `physics.simulate` | Can run physics simulation | No |
| `physics.raycast` | Can perform raycasts | No |
| `physics.collision_query` | Can query collisions | No |

### Category 10: Rendering Capabilities

Capabilities related to rendering.

| Capability | Description | Required |
|------------|-------------|----------|
| `render.frame` | Can render frames | No |
| `render.camera` | Can control camera | No |
| `render.query` | Can query render state | No |

---

## Capability Specification

### Capability Definition

Each capability has:

| Field | Type | Description |
|-------|------|-------------|
| `id` | String | Unique capability identifier |
| `category` | String | Category this capability belongs to |
| `description` | String | Human-readable description |
| `required` | Boolean | Whether adapter must support |
| `parameters` | Map | Capability-specific parameters |

### Capability Example

```
Capability {
    id: "entities.create",
    category: "entities",
    description: "Can create new entities in the engine",
    required: false,
    parameters: {
        "max_entities": Optional<usize>,
        "supports_hierarchy": bool
    }
}
```

---

## Capability Query Protocol

### Query Interface

Apps query capabilities through adapter:

| Method | Description |
|--------|-------------|
| `has(capability)` | Check if capability supported |
| `get(capability)` | Get capability details |
| `list()` | List all capabilities |
| `parameters(capability)` | Get capability parameters |

### Query Rules

| Rule | Description |
|------|-------------|
| No caching | Query directly from adapter |
| No assumption | Never assume capability exists |
| Explicit check | Check before use |
| Fail explicitly | Return error if capability missing |

### Query Flow

```
App wants to create entity
  ↓
Query adapter: has("entities.create")?
  ↓
If yes: proceed
If no: return error "entities.create not supported"
```

---

## Capability Registration

### Registration Timing

| Phase | Action |
|-------|--------|
| Adapter initialization | Adapter queries engine |
| Capability discovery | Adapter builds capability set |
| Registration | Adapter registers capabilities with platform |
| Availability | Capabilities available for query |

### Registration Rules

| Rule | Description |
|------|-------------|
| Once only | Capabilities registered once at init |
| Immutable | Capabilities do not change after registration |
| Complete | All supported capabilities registered |
| Accurate | Capabilities reflect actual engine support |

---

## Capability Enforcement

### Enforcement Points

| Point | Enforcement |
|-------|-------------|
| App initialization | App queries required capabilities |
| Command execution | App checks capability before use |
| Error handling | Missing capability returns explicit error |

### Enforcement Rules

| Rule | Description |
|------|-------------|
| Query before use | Always check capability before using feature |
| Fail explicitly | Return error if capability missing |
| No silent failure | Never silently ignore missing capability |
| No fallback | No automatic fallback to alternative |

### Enforcement Example

```
App wants to use entities:

fn create_entity(&self) -> Result<EntityId> {
    // Check capability
    if !self.adapter.has("entities.create") {
        return Err(Error::CapabilityNotSupported {
            capability: "entities.create",
            suggestion: "This engine does not support entity creation"
        });
    }
    
    // Use capability
    self.adapter.create_entity()
}
```

---

## Capability Failure Modes

### Failure Type 1: Capability Not Supported

**Condition:** Engine does not support capability.

**Detection:** Adapter query returns false.

**Handling:** Return explicit error to user.

**Recovery:** None. Feature unavailable.

---

### Failure Type 2: Capability Query Failed

**Condition:** Adapter cannot query engine.

**Detection:** Query returns error.

**Handling:** Treat as capability not supported.

**Recovery:** Retry query or fail.

---

### Failure Type 3: Capability Degraded

**Condition:** Capability partially supported.

**Detection:** Capability parameters indicate limitations.

**Handling:** Respect limitations, fail if exceeded.

**Recovery:** Use within limitations.

---

### Failure Type 4: Capability Changed

**Condition:** Engine capabilities changed at runtime.

**Detection:** Capability query returns different result.

**Handling:** This violates immutability rule.

**Recovery:** Log error, continue with cached capabilities.

---

## Capability Caching

### Cache Rules

| Rule | Description |
|------|-------------|
| Cache allowed | Apps may cache capability results |
| Cache read-only | Cached capabilities must not be modified |
| Cache bounded | Cache size must be bounded |
| Cache invalidated on error | If query fails, clear cache |

### Cache Lifetime

| Cache | Lifetime |
|-------|----------|
| Capability presence | Process lifetime (immutable) |
| Capability parameters | Process lifetime (immutable) |

---

## Adapter Capability Implementation

### Implementation Requirements

| Requirement | Description |
|-------------|-------------|
| Implement query | Adapter must implement capability query |
| Accurate reporting | Reported capabilities must be accurate |
| No false positives | Do not report capability if not supported |
| No false negatives | Do report capability if supported |

### Implementation Pattern

```
Adapter implements:

fn has(&self, capability: &str) -> bool {
    match capability {
        "entities.create" => self.engine.supports_entity_creation(),
        "entities.destroy" => self.engine.supports_entity_destruction(),
        "components.get" => self.engine.supports_component_access(),
        ...
        _ => false  // Unknown capability
    }
}

fn get(&self, capability: &str) -> Option<Capability> {
    if self.has(capability) {
        Some(Capability {
            id: capability,
            parameters: self.get_parameters(capability),
            ...
        })
    } else {
        None
    }
}
```

---

## Engine-Specific Capabilities

### ENGENE Adapter Capabilities

| Capability | Supported | Parameters |
|------------|-----------|------------|
| `entities.create` | Yes | max_entities: 100000 |
| `entities.destroy` | Yes | — |
| `entities.query` | Yes | — |
| `entities.iterate` | Yes | — |
| `entities.get_component` | Yes | — |
| `entities.set_component` | Yes | — |
| `components.register` | Yes | — |
| `components.query` | Yes | — |
| `components.iterate` | Yes | — |
| `systems.register` | Yes | — |
| `systems.enable` | Yes | — |
| `resources.create` | Yes | — |
| `resources.get` | Yes | — |
| `events.subscribe` | Yes | — |
| `events.publish` | Yes | — |
| `queries.create` | Yes | — |
| `queries.execute` | Yes | — |
| `state.snapshot` | No | — |
| `state.restore` | No | — |
| `timing.frame_time` | Yes | — |
| `physics.simulate` | Yes | — |
| `render.frame` | Yes | — |

---

## Capability Security

### Security Rules

| Rule | Description |
|------|-------------|
| No capability escalation | Apps cannot gain capabilities not granted |
| No capability spoofing | Adapters cannot report false capabilities |
| Capability audit | Capability usage is logged |

### Security Verification

| Check | Method |
|-------|--------|
| Capability reported | Verify engine actually supports |
| Capability used | Verify app has checked capability |
| No bypass | Verify no direct engine access |

---

## Forbidden Capability Patterns

### Pattern 1: Assumed Capability

**Definition:** App assumes capability exists without checking.

**Example:**
```
fn create_entity(&self) {
    self.adapter.create_entity()  // No check
}
```

**Forbidden Reason:** Crash if capability missing.

**Alternative:** Check capability first.

---

### Pattern 2: Cached Capability Check Bypass

**Definition:** App caches capability check and bypasses future checks.

**Example:**
```
static HAS_ENTITIES: OnceCell<bool> = OnceCell::new();

fn create_entity(&self) {
    let has = HAS_ENTITIES.get_or_init(|| self.adapter.has("entities.create"));
    if !has { return Err(...); }
    // Bypass check on subsequent calls
}
```

**Forbidden Reason:** Cache can become stale if adapter changes.

**Alternative:** Cache is acceptable for immutable capabilities, but document clearly.

---

### Pattern 3: Silent Capability Failure

**Definition:** Capability missing, but no error returned.

**Example:**
```
fn create_entity(&self) {
    if self.adapter.has("entities.create") {
        self.adapter.create_entity();
    }
    // Silently do nothing if capability missing
}
```

**Forbidden Reason:** User expects entity to be created.

**Alternative:** Return explicit error.

---

### Pattern 4: Capability Fallback Without Warning

**Definition:** Fallback to alternative capability without informing user.

**Example:**
```
fn get_entity(&self, id: EntityId) -> Entity {
    if self.adapter.has("entities.get_direct") {
        self.adapter.get_entity_direct(id)
    } else {
        self.adapter.get_entity_query(id)  // Silent fallback
    }
}
```

**Forbidden Reason:** User expects specific behavior.

**Alternative:** Inform user of fallback or require explicit choice.

---

## Pass/Fail Interpretation

### Capability Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Capability query | All queries return correct result | Incorrect result |
| Capability check | All uses preceded by check | Use without check |
| Error handling | Missing capability returns error | Silent failure |
| Accuracy | Reported capabilities match engine | Mismatch |
| Immutability | Capabilities do not change | Capabilities change |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Capability Overview | 30% | Principles and purpose |
| Capability Categories | 35% | 10 categories |
| Capability Specification | 30% | Definition and example |
| Query Protocol | 30% | Interface and rules |
| Registration | 25% | Timing and rules |
| Enforcement | 30% | Points and rules |
| Failure Modes | 30% | 4 failure types |
| Implementation | 25% | Requirements and pattern |
| Engine-Specific | 25% | ENGENE capabilities |
| Forbidden Patterns | 30% | 4 patterns |
| Pass/Fail | 25% | Compliance tests |

**Overall: 29%** — Adapter capability model complete
