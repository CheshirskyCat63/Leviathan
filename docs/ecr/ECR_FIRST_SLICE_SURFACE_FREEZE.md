# ECR_FIRST_SLICE_SURFACE_FREEZE

**Document Type:** Governance Specification
**Status:** Canonical - Frozen
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** All Contributors

---

## Purpose

Lock public API surface for first vertical slice. Prevent casual name changes. Define what is stable vs experimental.

---

## Frozen Status

**This document is FROZEN.**

**Cannot change without Technical Lead approval.**

---

## Frozen Crates

### Production Crates

| Crate | Version | Status | Breaking Change Policy |
|-------|---------|--------|------------------------|
| `engene-runtime-contract` | 0.1.0 | ✅ Frozen | Requires Tech Lead approval |
| `engene-scheduler` | 0.1.0 | ✅ Frozen | Requires Tech Lead approval |
| `engene-telemetry` | 0.1.0 | ✅ Frozen | Requires Tech Lead approval |

### Prototype Crates

| Crate | Version | Status | Breaking Change Policy |
|-------|---------|--------|------------------------|
| `engene-world` | 0.1.0 | ⚠️ Prototype | Can change in Wave 2 |

---

## Frozen Types

### engene-runtime-contract

#### SystemId (Frozen)

```rust
pub struct SystemId { ... }

impl SystemId {
    pub fn new(type_id: TypeId, name: &str) -> Self;
    pub fn type_id(&self) -> TypeId;
    pub fn name(&self) -> &str;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Constructor signature
- Method names

---

#### Phase (Frozen)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    PreUpdate,
    Update,
    PostUpdate,
    Simulation,
    Render,
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Enum name
- Variant names
- Variant order (affects ordering)

---

#### AccessKind (Frozen)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessKind {
    Read,
    Write,
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Enum name
- Variant names

---

#### AccessDescriptor (Frozen)

```rust
pub struct AccessDescriptor { ... }

impl AccessDescriptor {
    pub fn read(component_type: TypeId, component_name: &str) -> Self;
    pub fn write(component_type: TypeId, component_name: &str) -> Self;
    pub fn component_type(&self) -> TypeId;
    pub fn component_name(&self) -> &str;
    pub fn kind(&self) -> AccessKind;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Constructor names
- Method names

---

#### SystemDescriptor (Frozen)

```rust
pub struct SystemDescriptor { ... }

impl SystemDescriptor {
    pub fn new(
        id: SystemId,
        phase: Phase,
        reads: Vec<AccessDescriptor>,
        writes: Vec<AccessDescriptor>,
        parallel: bool,
        hot: bool,
    ) -> Self;
    
    pub fn id(&self) -> &SystemId;
    pub fn phase(&self) -> Phase;
    pub fn reads(&self) -> &[AccessDescriptor];
    pub fn writes(&self) -> &[AccessDescriptor];
    pub fn is_parallel(&self) -> bool;
    pub fn is_hot(&self) -> bool;
    pub fn access_count(&self) -> usize;
    pub fn accesses_component(&self, type_id: TypeId) -> bool;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Constructor signature
- Method names

---

#### SystemRegistry (Frozen)

```rust
pub struct SystemRegistry { ... }

impl SystemRegistry {
    pub fn new() -> Self;
    pub fn register(&mut self, descriptor: SystemDescriptor) -> Result<(), RegistryError>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn contains(&self, id: &SystemId) -> bool;
    pub fn iter(&self) -> impl Iterator<Item = &SystemDescriptor>;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

### engene-scheduler

#### ScheduleBatch (Frozen)

```rust
pub struct ScheduleBatch { ... }

impl ScheduleBatch {
    pub fn new(index: usize) -> Self;
    pub fn index(&self) -> usize;
    pub fn systems(&self) -> &[SystemDescriptor];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn can_accept(&self, system: &SystemDescriptor) -> bool;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

#### SchedulePlan (Frozen)

```rust
pub struct SchedulePlan { ... }

impl SchedulePlan {
    pub fn new() -> Self;
    pub fn get_phase(&self, phase: Phase) -> Option<&PhaseGroup>;
    pub fn phases(&self) -> &[PhaseGroup];
    pub fn system_count(&self) -> usize;
    pub fn batch_count(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn all_batches(&self) -> impl Iterator<Item = &ScheduleBatch>;
    pub fn all_systems(&self) -> impl Iterator<Item = &SystemDescriptor>;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

#### ScheduleBuilder (Frozen)

```rust
pub struct ScheduleBuilder { ... }

impl ScheduleBuilder {
    pub fn new(registry: SystemRegistry) -> Self;
    pub fn build(&self) -> SchedulePlan;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

#### conflicts (Frozen)

```rust
pub fn conflicts(a: &SystemDescriptor, b: &SystemDescriptor) -> bool;
```

**Status:** ✅ Frozen

**Cannot change:**
- Function name
- Signature

---

### engene-telemetry

#### TelemetryScope (Frozen)

```rust
pub struct TelemetryScope { ... }

impl TelemetryScope {
    pub fn new(name: impl Into<String>) -> Self;
    pub fn elapsed(&self) -> Duration;
    pub fn name(&self) -> &str;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

#### SystemTimingRecord (Frozen)

```rust
pub struct SystemTimingRecord {
    pub name: String,
    pub phase: String,
    pub duration: Duration,
    pub batch_index: usize,
}

impl SystemTimingRecord {
    pub fn new(name: String, phase: String, duration: Duration, batch_index: usize) -> Self;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Field names
- Constructor signature

---

#### BatchTimingRecord (Frozen)

```rust
pub struct BatchTimingRecord {
    pub index: usize,
    pub phase: String,
    pub system_count: usize,
    pub duration: Duration,
}

impl BatchTimingRecord {
    pub fn new(index: usize, phase: String, system_count: usize, duration: Duration) -> Self;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Field names
- Constructor signature

---

#### TelemetryCollector (Frozen)

```rust
pub struct TelemetryCollector { ... }

impl TelemetryCollector {
    pub fn new() -> Self;
    pub fn start(&mut self);
    pub fn stop(&mut self);
    pub fn record_system(&mut self, record: SystemTimingRecord);
    pub fn record_batch(&mut self, record: BatchTimingRecord);
    pub fn systems(&self) -> &[SystemTimingRecord];
    pub fn batches(&self) -> &[BatchTimingRecord];
    pub fn total_duration(&self) -> Option<Duration>;
    pub fn clear(&mut self);
    pub fn into_report(self) -> TelemetryReport;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

#### TelemetryReport (Frozen)

```rust
pub struct TelemetryReport { ... }

impl TelemetryReport {
    pub fn systems(&self) -> &[SystemTimingRecord];
    pub fn batches(&self) -> &[BatchTimingRecord];
    pub fn total_duration(&self) -> Option<Duration>;
    pub fn is_empty(&self) -> bool;
    pub fn system_count(&self) -> usize;
    pub fn batch_count(&self) -> usize;
}
```

**Status:** ✅ Frozen

**Cannot change:**
- Type name
- Method names

---

#### dump_plan (Frozen)

```rust
pub fn dump_plan(plan: &SchedulePlan) -> String;
```

**Status:** ✅ Frozen

**Cannot change:**
- Function name
- Signature
- Output format (stable)

---

#### dump_timings (Frozen)

```rust
pub fn dump_timings(report: &TelemetryReport) -> String;
```

**Status:** ✅ Frozen

**Cannot change:**
- Function name
- Signature
- Output format (stable)

---

## Experimental/Demo Types

### engene-world (Prototype)

**Status:** ⚠️ Prototype - Can change in Wave 2

| Type | Status | Notes |
|------|--------|-------|
| `ToyWorld` | ⚠️ Prototype | Will be replaced by real world |
| `ReadStorage` | ⚠️ Prototype | Pattern proven, may be replaced |
| `WriteStorage` | ⚠️ Prototype | Pattern proven, may be replaced |
| `ViewBuilder` | ⚠️ Prototype | Pattern proven, may evolve |
| `PhysicsView` | ⚠️ Demo | Example only |
| `CollisionView` | ⚠️ Demo | Example only |

---

### engene-telemetry (Demo Functions)

**Status:** ⚠️ Demo - Can change in Wave 2

| Function | Status | Notes |
|----------|--------|-------|
| `execute_plan_noop` | ⚠️ Demo | Testing only |
| `execute_plan_with_demo_systems` | ⚠️ Demo | Testing only |
| `DemoSystemFn` | ⚠️ Demo | Testing only |

---

## Frozen Module Structure

### engene-runtime-contract

```
engene_runtime_contract
├── SystemId (frozen)
├── Phase (frozen)
├── AccessKind (frozen)
├── AccessDescriptor (frozen)
├── SystemDescriptor (frozen)
├── SystemRegistry (frozen)
├── RegistryBuilder (frozen)
└── RegistryError (frozen)
```

**Cannot change:** Module names, type locations

---

### engene-scheduler

```
engene_scheduler
├── batch
│   ├── ScheduleBatch (frozen)
│   └── conflicts (frozen)
├── plan
│   ├── SchedulePlan (frozen)
│   └── PhaseGroup (frozen)
└── builder
    └── ScheduleBuilder (frozen)
```

**Cannot change:** Module names, type locations

---

### engene-telemetry

```
engene_telemetry
├── timing
│   ├── TelemetryScope (frozen)
│   ├── SystemTimingRecord (frozen)
│   └── BatchTimingRecord (frozen)
├── collector
│   ├── TelemetryCollector (frozen)
│   └── TelemetryReport (frozen)
├── executor (demo)
│   ├── execute_plan_noop (demo)
│   ├── execute_plan_with_demo_systems (demo)
│   └── DemoSystemFn (demo)
└── dump
    ├── dump_plan (frozen)
    └── dump_timings (frozen)
```

**Cannot change:** Module names for frozen types

---

## Change Policy

### Frozen Types

**Cannot change without approval:**
- Type names
- Method names
- Field names (public)
- Constructor signatures
- Module locations

**Can change with review:**
- Internal implementation
- Private fields
- Performance optimizations

**Requires Tech Lead approval:**
- Breaking API changes
- Adding new public methods
- Changing method signatures

---

### Prototype Types

**Can change:**
- Type names
- Method names
- Implementation
- Module location

**Requires review:**
- Breaking changes that affect tests

---

### Demo Types

**Can change freely:**
- All aspects
- May be removed entirely

---

## Naming Conventions (Frozen)

### Type Names

| Pattern | Example | Status |
|---------|---------|--------|
| `System*` | `SystemId`, `SystemDescriptor` | ✅ Frozen |
| `Schedule*` | `ScheduleBatch`, `SchedulePlan` | ✅ Frozen |
| `Telemetry*` | `TelemetryScope`, `TelemetryCollector` | ✅ Frozen |
| `*Record` | `SystemTimingRecord` | ✅ Frozen |
| `*Builder` | `ScheduleBuilder` | ✅ Frozen |

---

### Method Names

| Pattern | Example | Status |
|---------|---------|--------|
| `new` | `SystemId::new` | ✅ Frozen |
| `build` | `ScheduleBuilder::build` | ✅ Frozen |
| `len` | `ScheduleBatch::len` | ✅ Frozen |
| `is_empty` | `SchedulePlan::is_empty` | ✅ Frozen |
| `iter` | `SystemRegistry::iter` | ✅ Frozen |

---

## Compatibility Promise

### For Wave 2

**Guaranteed:**
- All frozen types will remain available
- All frozen method signatures will not break
- All frozen module paths will not change

**Not Guaranteed:**
- Prototype crate (`engene-world`) API stability
- Demo function stability
- Internal implementation details

---

## Breaking Change Process

### Detection

1. Run `cargo check` after changes
2. Check for compilation errors in dependent crates
3. Review diff against this document

### Approval

| Change Type | Required Approval |
|-------------|-------------------|
| Add method | Code review |
| Change implementation | Code review |
| Change signature | Tech Lead + Doc update |
| Remove type | Tech Lead + Architecture review |
| Rename type | Tech Lead + Doc update |

---

## Verification

### Before Wave 2

- [ ] All frozen types compile
- [ ] All frozen methods accessible
- [ ] No unexpected breaking changes
- [ ] This document matches reality

---

## Document Status

| Section | Completion |
|---------|------------|
| Frozen Crates | 100% |
| Frozen Types | 100% |
| Experimental Types | 100% |
| Module Structure | 100% |
| Change Policy | 100% |
| Naming Conventions | 100% |

**Overall: 100%** — Surface freeze documented
