# ECR Naming and Identity Policy

**Document Type:** Canonical Policy
**Status:** Canonical
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Architects, Engineers

---

## Purpose

Establish naming rules that enforce the principle: Leviathan/ECR is a generic Rust application, not an ENGENE-specific system.

---

## Core Principle

**Names create mental models.**

If the core uses "engine" names, developers will build engine-specific assumptions.

---

## Naming Categories

### Category 1: Core ECR Crates

These crates are the core execution contract runtime.

**Rule:** Use generic `ecr-*` or descriptive names.

| Current Name | Status | Correct Name |
|--------------|--------|--------------|
| `engene-runtime-contract` | ❌ FROZEN | `ecr-runtime-contract` (alias) |
| `engene-scheduler` | ❌ FROZEN | `ecr-scheduler` (alias) |
| `engene-telemetry` | ❌ FROZEN | `ecr-telemetry` (alias) |
| `engene-world` | ❌ FROZEN | `ecr-world` (alias) |
| `engene-adapter` | ⚠️ NOT FROZEN | `ecr-host-adapter` |

**Note:** Frozen crates cannot be renamed without breaking compatibility. Use aliases in documentation.

---

### Category 2: Application Crates

These crates are the Leviathan application layer.

**Rule:** Use `leviathan-*` prefix.

| Current Name | Status | Correct Name |
|--------------|--------|--------------|
| `leviathan-core` | ✅ OK | — |
| `leviathan-cli` | ✅ OK | — |
| `leviathan-config` | ✅ OK | — |
| `leviathan-shell` | ✅ OK | — |
| `leviathan-hints` | ✅ OK | — |
| `leviathan-router` | ✅ OK | — |
| `leviathan-memory` | ✅ OK | — |
| `leviathan-protocol` | ✅ OK | — |
| `leviathan-macros` | ✅ OK | — |
| `leviathan-engine-binding` | ❌ DRIFT | `leviathan-host-binding` |

---

### Category 3: Adapter Crates

These crates provide specific host implementations.

**Rule:** Use `<host>-ecr-adapter` pattern.

| Host | Crate Name | Location |
|------|------------|----------|
| ENGENE | `engene-ecr-adapter` | `adapters/engene/` |
| Test/Mock | (part of core) | `crates/adapter/src/mock.rs` |
| Future hosts | `<name>-ecr-adapter` | `adapters/<name>/` |

---

## Type Naming Rules

### Rule 1: Core Types Must Be Generic

| Category | Pattern | Examples |
|----------|---------|----------|
| Adapter trait | `HostAdapter` | `HostAdapter`, `MockAdapter` |
| Capabilities | `HostCapabilities` | `HostCapabilities` |
| Errors | `HostError` | `HostError`, `BindingError` |
| Storage | `StorageBinding`, `DataAccess` | `StorageBinding`, `ReadAccess` |

**Forbidden in Core:**
- `EngineAdapter`
- `EngineCapabilities`
- `EngineError`
- `ComponentAccess` (too ECS-specific)
- `WorldAccess` (too game-specific)

---

### Rule 2: Host-Specific Types Use Host Prefix

| Host | Prefix | Examples |
|------|--------|----------|
| ENGENE | `Engene` | `EngeneAdapter`, `EngeneWorld` |
| Bevy | `Bevy` | `BevyAdapter`, `BevyWorld` |
| Custom | `<Name>` | `<Name>Adapter` |

---

### Rule 3: Documentation Terms

| Context | Use | Avoid |
|---------|-----|-------|
| Core docs | "host", "data", "storage" | "engine", "component", "world" |
| ENGENE adapter docs | "engine", "component", "world" | — |
| Examples | "data", "storage" | "component" (unless ECS-specific) |

---

## Terminology Map

### Generic Terms (Use in Core)

| Term | Meaning | Example |
|------|---------|---------|
| Host | Any system providing data | Database, file system, engine |
| Data | Stored values | Position, velocity, config |
| Storage | Where data lives | Table, file, memory |
| Access | Read/write permission | Read access, write access |
| Binding | Token granting access | Storage binding |
| Capability | What host can do | READ_DATA, WRITE_DATA |
| Phase | Execution stage | PreUpdate, Update |
| Descriptor | Metadata about execution | SystemDescriptor |

---

### Specific Terms (Use in Adapters Only)

| Term | Meaning | Host Type |
|------|---------|-----------|
| Engine | Game engine host | ENGENE, Bevy |
| Component | ECS data unit | ECS hosts |
| Entity | ECS identifier | ECS hosts |
| World | ECS container | ECS hosts |
| System | ECS function | ECS hosts |
| Resource | Singleton data | ECS hosts |

---

## Directory Naming Rules

### Rule: Directories Are Generic

| Directory | Purpose | Naming |
|-----------|---------|--------|
| `crates/adapter` | Generic host adapter | ✅ OK |
| `crates/runtime-contract` | Core contracts | ✅ OK |
| `crates/scheduler` | Scheduling | ✅ OK |
| `crates/telemetry` | Telemetry | ✅ OK |
| `crates/world` | Toy world | ⚠️ Could be `data-view` |
| `crates/engine-binding` | Engine binding | ❌ Use `host-binding` |
| `adapters/engene` | ENGENE adapter | ✅ OK |

---

## Documentation Naming Rules

### Rule: Core Docs Use Generic Terms

| Document Type | Terms |
|---------------|-------|
| Core architecture | "host", "adapter", "data" |
| Core API docs | "host", "adapter", "storage" |
| Core examples | "data", "storage" |
| Core tests | "data", "storage" |

| Document Type | Terms |
|---------------|-------|
| ENGENE adapter docs | "engine", "component", "world" |
| ENGENE examples | "component", "entity", "system" |
| ENGENE tests | "component", "entity" |

---

## Migration Policy

### Phase 1: New Code (Immediate)

All new code follows naming policy.

### Phase 2: Non-Frozen Code (Wave 2)

Rename non-frozen types and crates:
- `EngineAdapter` → `HostAdapter`
- `EngineCapabilities` → `HostCapabilities`
- `engene-adapter` → `ecr-host-adapter`
- `leviathan-engine-binding` → `leviathan-host-binding`

### Phase 3: Frozen Code (Wave 3+)

Create aliases for frozen names:
- `ecr-runtime-contract` → re-export `engene-runtime-contract`
- `ecr-scheduler` → re-export `engene-scheduler`
- `ecr-telemetry` → re-export `engene-telemetry`
- `ecr-world` → re-export `engene-world`

---

## Enforcement

### Code Review Checklist

- [ ] No "engine" in core type names
- [ ] No "component" in core type names
- [ ] No "world" in core type names
- [ ] No "entity" in core type names
- [ ] Host-specific terms only in adapter crates
- [ ] Documentation uses correct terminology

### CI Enforcement (Future)

Add linter rules:
- Warn on `Engine` prefix in core crates
- Warn on `Component` in core crates
- Warn on `World` in core crates
- Error on `EngineAdapter` in core crates

---

## Exceptions

### Allowed Exceptions

| Exception | Reason |
|-----------|--------|
| `Phase::Render` | Domain-specific but not blocking |
| `Phase::Simulation` | Domain-specific but not blocking |
| Example `Position`, `Velocity` | Demo types, not core |
| Historical frozen names | Cannot break compatibility |

### Require Justification

| Exception | Requires |
|-----------|----------|
| Any "engine" in core | Architect approval |
| Any "component" in core | Architect approval |
| Any "world" in core | Architect approval |

---

## Summary Table

| Category | Prefix | Location | Examples |
|----------|--------|----------|----------|
| Core crates | `ecr-*` | `crates/` | `ecr-host-adapter` |
| App crates | `leviathan-*` | `crates/` | `leviathan-core` |
| Adapter crates | `<host>-ecr-adapter` | `adapters/` | `engene-ecr-adapter` |
| Core types | `Host*` | Core crates | `HostAdapter` |
| Adapter types | `<Host>*` | Adapter crates | `EngeneAdapter` |

---

## Document Status

| Section | Completion |
|---------|------------|
| Naming Categories | 100% |
| Type Naming Rules | 100% |
| Terminology Map | 100% |
| Directory Rules | 100% |
| Documentation Rules | 100% |
| Migration Policy | 100% |
| Enforcement | 100% |
| Exceptions | 100% |

**Overall: 100%** — Naming Policy Canonical
