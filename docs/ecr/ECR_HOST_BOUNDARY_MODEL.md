# ECR Host Boundary Model

**Document Type:** Canonical Architecture Specification
**Status:** Canonical
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Architects

---

## Purpose

Define the generic host boundary for ECR, establishing that ECR is a host-agnostic execution layer, not an engine-specific system.

---

## Core Principle

**Leviathan/ECR is a generic Rust application.**

ENGENE is one host implementation, not the definition of the system.

---

## Definitions

### Host

A **host** is any Rust system that provides:
- Data storage (not necessarily ECS)
- Capability negotiation
- Execution context

A host is NOT required to be:
- A game engine
- An ECS system
- A real-time system
- A simulation system

### Host Adapter

A **host adapter** is the bridge between ECR and a specific host.

Responsibilities:
- Translate ECR access requests to host-specific operations
- Report host capabilities
- Validate access patterns
- Provide storage bindings

A host adapter is NOT:
- A full abstraction layer
- A generic ECS interface
- A performance optimization layer

### Host Boundary

The **host boundary** is the interface between ECR and host adapters.

Properties:
- Generic (not engine-specific)
- Minimal (only what's needed)
- Explicit (no hidden assumptions)
- Negotiable (capabilities are queried)

---

## Architecture Model

### Layer Stack (Correct)

```
┌─────────────────────────────────────────┐
│           Leviathan Application          │
│         (Control Plane / Operator)       │
└────────────────────┬────────────────────┘
                     │
┌────────────────────▼────────────────────┐
│               ECR Core                   │
│     (Execution Contract Runtime)         │
│                                         │
│  • System Descriptors                    │
│  • Schedule Planning                     │
│  • Execution Timing                      │
│  • Contract Validation                   │
└────────────────────┬────────────────────┘
                     │
┌────────────────────▼────────────────────┐
│           Host Boundary                  │
│       (Generic Rust Interface)           │
│                                         │
│  • HostAdapter trait                     │
│  • HostCapabilities                      │
│  • StorageBinding                        │
└────────────────────┬────────────────────┘
                     │
        ┌────────────┼────────────┐
        │            │            │
┌───────▼──────┐ ┌───▼────┐ ┌─────▼─────┐
│ ENGENE       │ │ Test   │ │ Future    │
│ Adapter      │ │ Host   │ │ Hosts     │
│ (Specific)   │ │ (Mock) │ │ (TBD)     │
└──────────────┘ └────────┘ └───────────┘
```

### What ECR Core Knows

| Concept | ECR Knows | Reason |
|---------|-----------|--------|
| System descriptors | ✅ Yes | Core concept |
| Access patterns | ✅ Yes | Core concept |
| Execution phases | ✅ Yes | Core concept |
| Schedule planning | ✅ Yes | Core concept |
| Timing | ✅ Yes | Core concept |
| Host capabilities | ✅ Yes | Negotiation required |
| Component types | ❌ No | Host-specific |
| Entity model | ❌ No | Host-specific |
| Storage implementation | ❌ No | Host-specific |
| Rendering | ❌ No | Host-specific |
| Physics | ❌ No | Host-specific |
| Game logic | ❌ No | Host-specific |

---

## Host Adapter Contract

### Trait Definition

```rust
/// Generic host adapter for ECR integration.
///
/// A host is any Rust system that provides data storage
/// and execution context. It does NOT need to be a game engine.
pub trait HostAdapter {
    /// Query available capabilities.
    fn capabilities(&self) -> HostCapabilities;
    
    /// Check if a data type is available.
    fn has_data(&self, type_id: TypeId) -> bool;
    
    /// Get data type name for diagnostics.
    fn data_name(&self, type_id: TypeId) -> Option<&str>;
    
    /// Bind storage for a specific access pattern.
    fn bind_storage(&mut self, access: &AccessDescriptor) 
        -> Result<StorageBinding, HostError>;
    
    /// Validate that an access pattern is supported.
    fn validate_access(&self, access: &AccessDescriptor) 
        -> Result<(), HostError>;
}
```

### Capabilities

```rust
bitflags! {
    /// Host capabilities for adapter negotiation.
    pub struct HostCapabilities: u32 {
        /// Can provide read access to data
        const READ_DATA = 0b0001;
        /// Can provide write access to data
        const WRITE_DATA = 0b0010;
        /// Can provide resources (singleton data)
        const RESOURCES = 0b0100;
        /// Has entity-like concept (optional)
        const ENTITIES = 0b1000;
    }
}
```

### Storage Binding

```rust
/// Storage binding token.
///
/// Represents a successful binding to host storage.
/// This is a capability token, not actual data access.
pub struct StorageBinding {
    /// Data type this binding is for.
    pub data_type: TypeId,
    /// Data name for diagnostics.
    pub data_name: String,
    /// Whether this is read or write access.
    pub access: DataAccess,
}
```

---

## What ECR May Assume

### ECR MAY Assume

| Assumption | Reason |
|------------|--------|
| Host provides data storage | Core requirement |
| Host can report capabilities | Negotiation required |
| Host can validate access | Safety requirement |
| Host returns explicit errors | Debuggability |
| Host is Rust-based | Platform choice |

### ECR MUST NOT Assume

| Assumption | Reason |
|------------|--------|
| Host is a game engine | Too specific |
| Host uses ECS | Not required |
| Host has entities | Optional capability |
| Host has components | Too specific |
| Host has rendering | Not required |
| Host has physics | Not required |
| Host is real-time | Not required |
| Host runs in game loop | Not required |
| Host has single-threaded execution | Not required |
| Host uses specific data layout | Not required |

---

## Host Implementations

### ENGENE Adapter

**Type:** Specific adapter

**Purpose:** Bridge ECR to ENGENE engine

**Capabilities:**
- READ_DATA
- WRITE_DATA
- RESOURCES
- ENTITIES

**Location:** `adapters/engene/`

---

### Test Host

**Type:** Testing adapter

**Purpose:** Provide mock host for testing

**Capabilities:**
- READ_DATA
- WRITE_DATA

**Location:** `crates/adapter/src/mock.rs`

---

### Future Hosts (Examples)

| Host Type | Capabilities | Use Case |
|-----------|--------------|----------|
| Database Host | READ_DATA, WRITE_DATA | Data pipeline |
| File System Host | READ_DATA, WRITE_DATA, RESOURCES | File processing |
| Network Host | READ_DATA, WRITE_DATA | Network services |
| Simulation Host | READ_DATA, WRITE_DATA, ENTITIES | Scientific computing |
| Editor Host | READ_DATA, WRITE_DATA, RESOURCES | Tool development |

---

## Naming Policy

### Generic Terms (Use in Core)

| Term | Usage |
|------|-------|
| Host | Generic system that provides data |
| HostAdapter | Generic adapter trait |
| HostCapabilities | Generic capability flags |
| HostError | Generic error type |
| Data | Generic storage unit |
| StorageBinding | Generic access token |
| AccessDescriptor | Generic access request |

### Specific Terms (Use in Adapters)

| Term | Usage |
|------|-------|
| Engine | Only in engine-specific adapters |
| Component | Only in ECS adapters |
| Entity | Only in ECS adapters |
| World | Only in game engine adapters |
| System | Only in game engine adapters |

---

## Error Model

### Host Errors

```rust
/// Host adapter error type.
pub enum HostError {
    /// Requested capability not supported.
    UnsupportedCapability,
    
    /// Data type not found in host.
    DataNotFound(String),
    
    /// Access pattern not supported.
    UnsupportedAccess(String),
    
    /// Storage binding failed.
    BindingFailed(String),
    
    /// Host not initialized.
    NotInitialized,
    
    /// Host already shutdown.
    AlreadyShutdown,
}
```

### Error Handling Principles

1. **Explicit:** All errors are explicit, no silent failures
2. **Specific:** Error type indicates exact problem
3. **Actionable:** Error message suggests resolution
4. **Traceable:** Error includes context for debugging

---

## Capability Negotiation

### Process

1. ECR queries host capabilities
2. ECR validates access patterns against capabilities
3. ECR requests storage bindings
4. Host grants or denies each request
5. ECR proceeds only with granted bindings

### Example

```rust
// 1. Query capabilities
let caps = host.capabilities();

// 2. Check if read is supported
if !caps.contains(HostCapabilities::READ_DATA) {
    return Err(HostError::UnsupportedCapability);
}

// 3. Request binding
let binding = host.bind_storage(&access)?;

// 4. Use binding
assert!(binding.access.is_read());
```

---

## Separation of Concerns

### ECR Core Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Contract definition | Define system descriptors |
| Schedule planning | Build execution schedule |
| Timing | Measure execution |
| Validation | Validate contracts |
| Host negotiation | Query and negotiate capabilities |

### Host Adapter Responsibilities

| Responsibility | Description |
|----------------|-------------|
| Capability reporting | Tell ECR what's available |
| Data access | Provide narrow access to data |
| Access validation | Check access patterns |
| Error reporting | Report problems explicitly |

### NOT Host Adapter Responsibilities

| Non-Responsibility | Reason |
|-------------------|--------|
| Execution | ECR's job |
| Scheduling | ECR's job |
| Timing | ECR's job |
| Contract validation | ECR's job |
| Performance optimization | Separate concern |

---

## Migration Path

### From Current (Engine-Specific)

1. Rename `EngineAdapter` → `HostAdapter`
2. Rename `EngineCapabilities` → `HostCapabilities`
3. Rename `engene-adapter` crate → `ecr-host-adapter`
4. Update documentation to use "host" terminology
5. Create ENGENE-specific adapter in `adapters/engene/`

### To Future (Generic)

1. Keep host-agnostic core
2. Add more host adapters as needed
3. Expand capability model for new hosts
4. Maintain backward compatibility

---

## Verification Checklist

### Host Boundary Is Correct If:

- [ ] Core types use "host" not "engine"
- [ ] Core docs use "host" not "engine"
- [ ] ENGENE is mentioned only in adapter-specific locations
- [ ] Capability model is generic
- [ ] Error model is generic
- [ ] No game-specific assumptions in core
- [ ] No ECS-specific assumptions in core
- [ ] No rendering assumptions in core
- [ ] No physics assumptions in core

---

## Document Status

| Section | Completion |
|---------|------------|
| Definitions | 100% |
| Architecture Model | 100% |
| Host Adapter Contract | 100% |
| Assumptions | 100% |
| Implementations | 100% |
| Naming Policy | 100% |
| Error Model | 100% |
| Migration Path | 100% |

**Overall: 100%** — Host Boundary Model Canonical
