# ECR Boundary Refactor Plan

**Document Type:** Implementation Plan
**Status:** Approved
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Engineers

---

## Purpose

Plan minimal refactoring to fix engine-specific drift without breaking frozen surface.

---

## Principles

1. **Minimal Changes:** Only what's necessary
2. **No Breaking Changes:** Preserve frozen public API
3. **Clear Separation:** Generic core vs. specific adapters
4. **Documentation First:** Update mental model before code

---

## Scope

### In Scope

| Item | Reason |
|------|--------|
| Rename `EngineAdapter` → `HostAdapter` | Core type, not frozen |
| Rename `EngineCapabilities` → `HostCapabilities` | Core type, not frozen |
| Rename `engene-adapter` crate | Not frozen |
| Rename `leviathan-engine-binding` crate | Not frozen |
| Update documentation | Mental model |
| Create ENGENE adapter stub | Separation |

### Out of Scope

| Item | Reason |
|------|--------|
| Rename frozen crates | Breaking change |
| Change frozen public API | Breaking change |
| Add new features | Scope creep |
| Performance optimization | Separate concern |
| Add more adapters | Future work |

---

## Phase 1: Documentation (No Code Changes)

### 1.1 Update Core Docs

| Document | Changes |
|----------|---------|
| `ADAPTER_IMPLEMENTATION_REPORT.md` | "Engine truth" → "Host truth" |
| `ECR_00_MASTER_MODEL.md` | Add host boundary section |
| `ECR_01_SYSTEM_CONTRACT.md` | Generic terminology |
| `README.md` | Update crate descriptions |

### 1.2 Create New Docs

| Document | Purpose |
|----------|---------|
| `ECR_HOST_BOUNDARY_MODEL.md` | ✅ Created |
| `ECR_NAMING_AND_IDENTITY_POLICY.md` | ✅ Created |
| `ECR_HOST_AGNOSTIC_AUDIT.md` | ✅ Created |

### 1.3 Deliverables

- [x] Host boundary model documented
- [x] Naming policy documented
- [x] Audit completed
- [ ] Core docs updated (pending)

---

## Phase 2: Non-Frozen Code Changes

### 2.1 Rename Core Types

#### File: `crates/adapter/src/lib.rs`

| Current | New |
|---------|-----|
| `EngineAdapter` | `HostAdapter` |
| `NullAdapter` | (keep) |

#### File: `crates/adapter/src/capability.rs`

| Current | New |
|---------|-----|
| `EngineCapabilities` | `HostCapabilities` |
| `EngineCapability` | `HostCapability` |

#### File: `crates/adapter/src/error.rs`

| Current | New |
|---------|-----|
| `AdapterError` | `HostError` |
| `UnsupportedCapability` | (keep) |
| `ComponentNotFound` | `DataNotFound` |

#### File: `crates/adapter/src/mock.rs`

| Current | New |
|---------|-----|
| `MockAdapter` | (keep) |
| `EngineCapabilities` | `HostCapabilities` |

### 2.2 Rename Crate

#### File: `crates/adapter/Cargo.toml`

| Current | New |
|---------|-----|
| `name = "engene-adapter"` | `name = "ecr-host-adapter"` |

### 2.3 Update Dependencies

#### Files: All `Cargo.toml` files

| Current | New |
|---------|-----|
| `engene-adapter` | `ecr-host-adapter` |

### 2.4 Update Imports

#### Files: All source files

| Current | New |
|---------|-----|
| `use engene_adapter::EngineAdapter` | `use ecr_host_adapter::HostAdapter` |
| `use engene_adapter::EngineCapabilities` | `use ecr_host_adapter::HostCapabilities` |
| `use engene_adapter::AdapterError` | `use ecr_host_adapter::HostError` |

### 2.5 Deliverables

- [ ] Types renamed
- [ ] Crate renamed
- [ ] Dependencies updated
- [ ] Imports updated
- [ ] Tests pass

---

## Phase 3: Create ENGENE Adapter Stub

### 3.1 Purpose

Separate generic host adapter from ENGENE-specific implementation.

### 3.2 Structure

```
adapters/
└── engene/
    ├── Cargo.toml
    ├── src/
    │   ├── lib.rs
    │   ├── adapter.rs
    │   └── capabilities.rs
    └── tests/
        └── integration_tests.rs
```

### 3.3 Crate Name

```toml
name = "engene-ecr-adapter"
```

### 3.4 Dependencies

```toml
[dependencies]
ecr-host-adapter = { path = "../../crates/adapter" }
```

### 3.5 Types

```rust
/// ENGENE-specific host adapter.
pub struct EngeneAdapter {
    // ENGENE-specific fields
}

impl HostAdapter for EngeneAdapter {
    // Implementation
}
```

### 3.6 Deliverables

- [ ] Crate created
- [ ] Types defined
- [ ] Tests pass

---

## Phase 4: Update Leviathan Engine Binding

### 4.1 Rename Crate

| Current | New |
|---------|-----|
| `crates/engine-binding` | `crates/host-binding` |
| `leviathan-engine-binding` | `leviathan-host-binding` |

### 4.2 Update Types

| Current | New |
|---------|-----|
| `EngineBinding` | `HostBinding` |
| `EngineError` | `HostError` |

### 4.3 Deliverables

- [ ] Crate renamed
- [ ] Types renamed
- [ ] Tests pass

---

## Phase 5: Update Documentation

### 5.1 Core Docs

| Document | Changes |
|----------|---------|
| `README.md` | Update crate table |
| `ECR_00_MASTER_MODEL.md` | Add host boundary |
| `LEVIATHAN_ARCHITECTURE_MODEL.md` | Update layer model |
| `LEVIATHAN_ADAPTER_MODEL.md` | Rename to host model |

### 5.2 API Docs

| File | Changes |
|------|---------|
| `crates/adapter/src/lib.rs` | Update doc comments |
| `crates/adapter/src/capability.rs` | Update doc comments |
| `crates/adapter/src/error.rs` | Update doc comments |

### 5.3 Deliverables

- [ ] Core docs updated
- [ ] API docs updated
- [ ] Examples updated

---

## Frozen Surface Protection

### Cannot Change

| Item | Reason | Alternative |
|------|--------|-------------|
| `engene-runtime-contract` | Frozen | Add alias later |
| `engene-scheduler` | Frozen | Add alias later |
| `engene-telemetry` | Frozen | Add alias later |
| `engene-world` | Frozen | Add alias later |
| Public types in frozen crates | Frozen | Keep as-is |

### Safe to Change

| Item | Reason |
|------|--------|
| `engene-adapter` crate name | Not frozen |
| `EngineAdapter` type | Not frozen |
| `EngineCapabilities` type | Not frozen |
| `leviathan-engine-binding` crate name | Not frozen |
| Internal implementations | Not frozen |

---

## Test Strategy

### Before Changes

```bash
cargo test --workspace
```

Record: 88 tests passing

### After Each Phase

```bash
cargo test --workspace
```

Verify: Same 88 tests passing

### Regression Tests

| Test | Purpose |
|------|---------|
| `descriptor_to_adapter_path` | Core path still works |
| `adapter_rejects_missing_component` | Error handling |
| `no_world_wide_access_escape_hatch` | No escape hatch |

---

## Rollback Plan

### If Tests Fail

1. Revert specific change
2. Investigate failure
3. Fix or adjust plan

### If Breaking Change Detected

1. Stop immediately
2. Assess impact
3. Revise plan

---

## Timeline

| Phase | Duration | Status |
|-------|----------|--------|
| Phase 1: Documentation | 1 hour | ✅ Complete |
| Phase 2: Code Changes | 2 hours | Pending |
| Phase 3: ENGENE Adapter | 1 hour | Pending |
| Phase 4: Engine Binding | 1 hour | Pending |
| Phase 5: Doc Updates | 1 hour | Pending |

**Total:** 6 hours

---

## Success Criteria

### Must Have

- [ ] All tests pass (88 tests)
- [ ] No breaking changes to frozen API
- [ ] `EngineAdapter` renamed to `HostAdapter`
- [ ] `EngineCapabilities` renamed to `HostCapabilities`
- [ ] Crate renamed to `ecr-host-adapter`
- [ ] Documentation updated

### Should Have

- [ ] ENGENE adapter stub created
- [ ] `leviathan-engine-binding` renamed
- [ ] All docs use "host" terminology

### Nice to Have

- [ ] Alias crates for frozen names
- [ ] Linter rules for naming

---

## Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Breaking frozen API | Low | Critical | Careful review |
| Test failures | Medium | Medium | Incremental changes |
| Scope creep | Medium | Medium | Strict scope |
| Documentation drift | Low | Low | Update immediately |

---

## Approval

| Role | Name | Status |
|------|------|--------|
| Architect | — | Required |
| Tech Lead | — | Required |
| Engineer | — | Required |

---

## Document Status

| Section | Completion |
|---------|------------|
| Scope | 100% |
| Phase 1 | 100% |
| Phase 2 | 100% |
| Phase 3 | 100% |
| Phase 4 | 100% |
| Phase 5 | 100% |
| Test Strategy | 100% |
| Rollback Plan | 100% |
| Timeline | 100% |

**Overall: 100%** — Plan Ready for Execution
