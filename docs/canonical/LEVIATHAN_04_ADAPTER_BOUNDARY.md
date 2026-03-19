# LEVIATHAN_04_ADAPTER_BOUNDARY

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Canonical Reference

This document defines adapter restrictions. For adapter capabilities, see:

- **[LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md](LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md)** — Canonical source for adapter capabilities, query protocol, and failure modes
- **[LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)** — Canonical source for adapter layer responsibilities and boundaries
- **[LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)** — Canonical source for adapter state ownership

**This document defines:** What adapters MUST NOT do (restrictions)
**ADAPTER_CAPABILITY_MODEL defines:** What adapters CAN do (capabilities)

---

## Purpose

Define the adapter boundary: how engine-specific logic is isolated, how adapters implement engine-binding traits, and how the core remains engine-agnostic.

---

## What This Document Must Contain

1. Engine-binding trait definition
2. Adapter responsibilities
3. Core-adapter contract
4. Adapter lifecycle
5. Error handling across boundary
6. Testing strategy for adapters

---

## Why This Document Exists

Leviathan is engine-agnostic by design. Without a clear adapter boundary, engine-specific code leaks into core, creating coupling and portability issues. This boundary must be explicit, enforced, and documented.

---

## Boundary Architecture

```
┌─────────────────────────────────────────────────────────┐
│                      CORE CRATES                         │
│  ┌─────────────────────────────────────────────────┐    │
│  │              leviathan-engine-binding            │    │
│  │                                                  │    │
│  │  EngineBinding trait                             │    │
│  │  EngineCapabilities enum                         │    │
│  │  EngineError type                                │    │
│  │                                                  │    │
│  └──────────────────────┬──────────────────────────┘    │
│                         │                                │
│                         │ trait bound                    │
│                         │                                │
└─────────────────────────┼────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                    ADAPTER CRATES                        │
│  ┌─────────────────────────────────────────────────┐    │
│  │          leviathan-engene-adapter                │    │
│  │                                                  │    │
│  │  EngeneBinding struct                            │    │
│  │  impl EngineBinding for EngeneBinding            │    │
│  │  Engine-specific optimizations                   │    │
│  │                                                  │    │
│  └─────────────────────────────────────────────────┘    │
│                                                          │
│  (future adapters: unity-adapter, unreal-adapter, etc.)  │
│                                                          │
└──────────────────────────────────────────────────────────┘
```

---

## Engine-Binding Trait

### Core Definition

```rust
// In crates/engine-binding/src/lib.rs

/// Core trait for engine integration.
/// All engine adapters must implement this trait.
pub trait EngineBinding: Send + Sync {
    // === Identity ===
    
    /// Unique identifier for this engine
    fn engine_id(&self) -> &str;
    
    /// Engine version
    fn engine_version(&self) -> &str;
    
    /// Capabilities supported by this engine
    fn capabilities(&self) -> EngineCapabilities;
    
    // === Entity Operations ===
    
    /// Check if entity exists
    fn entity_exists(&self, id: EntityId) -> Result<bool, EngineError>;
    
    /// Get entity reference
    fn get_entity(&self, id: EntityId) -> Result<Option<EntityRef>, EngineError>;
    
    /// Create entity
    fn create_entity(&self) -> Result<EntityId, EngineError>;
    
    /// Destroy entity
    fn destroy_entity(&self, id: EntityId) -> Result<(), EngineError>;
    
    // === Component Operations ===
    
    /// Check if entity has component
    fn has_component<T: Component>(&self, entity: EntityId) -> Result<bool, EngineError>;
    
    /// Get component from entity
    fn get_component<T: Component>(&self, entity: EntityId) -> Result<Option<T>, EngineError>;
    
    /// Add component to entity
    fn add_component<T: Component>(&self, entity: EntityId, component: T) -> Result<(), EngineError>;
    
    /// Remove component from entity
    fn remove_component<T: Component>(&self, entity: EntityId) -> Result<(), EngineError>;
    
    // === Lifecycle ===
    
    /// Called before main loop iteration
    fn pre_update(&mut self) -> Result<(), EngineError>;
    
    /// Called after main loop iteration
    fn post_update(&mut self) -> Result<(), EngineError>;
    
    /// Shutdown engine
    fn shutdown(&mut self) -> Result<(), EngineError>;
}
```

### Capabilities

```rust
bitflags::bitflags! {
    pub struct EngineCapabilities: u32 {
        const ENTITIES = 0b0001;
        const COMPONENTS = 0b0010;
        const SYSTEMS = 0b0100;
        const PHYSICS = 0b1000;
        const RENDERING = 0b0001_0000;
        const AUDIO = 0b0010_0000;
        const INPUT = 0b0100_0000;
        const NETWORKING = 0b1000_0000;
    }
}
```

---

## Adapter Responsibilities

### What Adapters MUST Do

1. **Implement EngineBinding trait completely**
   - All methods must be implemented
   - All methods must return proper errors

2. **Map engine types to Leviathan types**
   - EntityId ↔ engine entity handle
   - Component ↔ engine component type
   - Errors ↔ EngineError variants

3. **Isolate engine-specific code**
   - No engine types in public API
   - No engine dependencies in Cargo.toml of core crates

4. **Document engine requirements**
   - Engine version compatibility
   - Required engine configuration
   - Known limitations

### What Adapters MUST NOT Do

1. **Leak engine types across boundary**
   - No `pub use engine::*` in adapter public API

2. **Modify core behavior**
   - Adapters implement traits, they don't change core

3. **Introduce global state**
   - All state must be owned by adapter instance

4. **Bypass protocol contracts**
   - All operations must honor protocol contracts

---

## Core-Adapter Contract

### Contract Definition

```
CoreAdapterContract {
    version: "1.0.0",
    
    // Core provides:
    core_provides: [
        EngineBinding trait,
        EngineCapabilities flags,
        EngineError type,
        Component trait,
        EntityId type,
    ],
    
    // Adapter provides:
    adapter_provides: [
        EngineBinding implementation,
        Engine-specific type mappings,
        Engine lifecycle management,
    ],
    
    // Core guarantees:
    core_guarantees: [
        Stable trait signature across minor versions,
        Deprecation notice before breaking changes,
        Migration path for major version bumps,
    ],
    
    // Adapter guarantees:
    adapter_guarantees: [
        All trait methods implemented,
        No panics in trait methods,
        Proper error propagation,
    ],
}
```

---

## Adapter Lifecycle

**Canonical Source:** [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)

Adapter lifecycle follows canonical layer lifecycle:

| Phase | Action |
|-------|--------|
| Registration | Register adapter with platform |
| Initialization | Connect to engine, query capabilities |
| Active | Handle binding calls |
| Shutdown | Disconnect from engine |
| Cleanup | Release connection resources |

**Note:** Adapter initialization is NOT part of canonical startup phases (0-4). Adapters initialize lazily on first use.

### Initialization

```
1. Core requests engine binding
2. Adapter creates engine context
3. Adapter initializes engine resources
4. Adapter returns binding instance
```

### Runtime

```
1. Core calls pre_update() before frame
2. Core performs operations via trait methods
3. Core calls post_update() after frame
4. Adapter syncs with engine
```

### Shutdown

```
1. Core calls shutdown()
2. Adapter releases engine resources
3. Adapter invalidates all handles
4. Adapter returns success/failure
```

---

## Error Handling

### EngineError Type

```rust
pub enum EngineError {
    /// Entity not found
    EntityNotFound { id: EntityId },
    
    /// Component not found
    ComponentNotFound { entity: EntityId, component: ComponentTypeId },
    
    /// Operation not supported by engine
    UnsupportedOperation { operation: String },
    
    /// Engine internal error
    Internal { message: String },
    
    /// Engine not initialized
    NotInitialized,
    
    /// Engine already shut down
    AlreadyShutdown,
}
```

### Error Propagation

```
Engine → Adapter → EngineError → Core → App → Shell → User
```

Every layer must:
1. Preserve error context
2. Add relevant information
3. Not swallow errors

---

## Testing Strategy

### Adapter Test Categories

#### 1. Contract Compliance Tests

**Purpose:** Verify adapter implements EngineBinding correctly

**Location:** `tests/adapter/compliance/`

**Example:**
```rust
#[test]
fn test_entity_lifecycle() {
    let adapter = create_test_adapter();
    
    let entity = adapter.create_entity().unwrap();
    assert!(adapter.entity_exists(entity).unwrap());
    
    adapter.destroy_entity(entity).unwrap();
    assert!(!adapter.entity_exists(entity).unwrap());
}
```

#### 2. Engine Integration Tests

**Purpose:** Verify adapter works with actual engine

**Location:** `tests/adapter/integration/`

**Requirements:**
- Engine available in test environment
- Engine mock/stub for CI

#### 3. Performance Tests

**Purpose:** Verify adapter overhead is minimal

**Location:** `tests/adapter/performance/`

**Metrics:**
- Operation latency
- Memory overhead
- Throughput

---

## Adapter Documentation Requirements

Every adapter must provide:

1. **Engine Compatibility Matrix**
   ```
   | ENGENE Version | Adapter Version | Status |
   |----------------|-----------------|--------|
   | 1.0.x          | 0.1.x           | Beta   |
   | 2.0.x          | 0.2.x           | Stable |
   ```

2. **Capability Mapping**
   ```
   | Leviathan Capability | ENGENE Feature |
   |----------------------|----------------|
   | ENTITIES             | EntityManager  |
   | COMPONENTS           | ComponentStore |
   | PHYSICS              | PhysicsEngine  |
   ```

3. **Known Limitations**
   ```
   - Component size limited to 64KB
   - Entity count limited to 100,000
   - No hot-reload support
   ```

4. **Configuration**
   ```
   [adapter.engene]
   entity_pool_size = 10000
   component_pool_size = 100000
   thread_count = 4
   ```

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Boundary Architecture | 15% | Diagram created |
| Engine-Binding Trait | 20% | Core trait defined |
| Adapter Responsibilities | 15% | Must/Must-not listed |
| Core-Adapter Contract | 15% | Contract outlined |
| Adapter Lifecycle | 10% | Phases defined |
| Error Handling | 15% | Error type defined |
| Testing Strategy | 15% | Categories defined |

**Overall: 15%** — Boundary defined, details pending

---

## References

- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — LAW-02: Engine Adapter Boundary
- [LEVIATHAN_02_PLATFORM_MAP.md](LEVIATHAN_02_PLATFORM_MAP.md) — Platform structure
- [LEVIATHAN_03_PROTOCOL_MODEL.md](LEVIATHAN_03_PROTOCOL_MODEL.md) — Protocol contracts
