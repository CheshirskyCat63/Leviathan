# LEVIATHAN_08_TEST_STRATEGY

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define the testing strategy for Leviathan: test categories, coverage requirements, test infrastructure, and quality gates.

---

## What This Document Must Contain

1. Test philosophy
2. Test categories
3. Coverage requirements
4. Test infrastructure
5. Quality gates
6. Test naming conventions
7. Test documentation requirements

---

## Why This Document Exists

Tests are the safety net for refactoring and evolution. Without a clear strategy, tests become inconsistent, coverage gaps appear, and confidence degrades.

---

## Test Philosophy

### Core Principles

1. **Test behavior, not implementation** — Tests verify what, not how
2. **Fast tests first** — Unit tests must run in < 1s total
3. **Isolation is mandatory** — No shared state between tests
4. **Deterministic by default** — No flaky tests allowed
5. **Coverage is a minimum, not a goal** — 80% minimum, quality over quantity

---

## Test Categories

### Unit Tests

**Location:** `src/` in each crate, `#[cfg(test)]` modules

**Purpose:** Test individual functions and types

**Characteristics:**
- No external dependencies
- Run in < 1ms each
- Total runtime < 1s per crate
- 100% isolation

**Example:**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_command_simple() {
        let result = parse_command("-var.seed.set.42");
        assert!(result.is_ok());
    }
}
```

---

### Integration Tests

**Location:** `tests/` in each crate

**Purpose:** Test component interactions

**Characteristics:**
- May use internal APIs
- May use test fixtures
- Run in < 100ms each
- Total runtime < 30s per crate

**Example:**
```rust
// tests/shell_integration.rs
use leviathan_shell::Shell;

#[test]
fn test_shell_execute_command() {
    let shell = Shell::new();
    let result = shell.execute("-var.seed.set.42");
    assert!(result.is_ok());
}
```

---

### Smoke Tests

**Location:** `tests/smoke/`

**Purpose:** Verify basic functionality quickly

**Characteristics:**
- Test critical paths only
- Run in < 1s each
- Total runtime < 30s
- Used for CI quick checks

**Coverage:**
- Each app has at least one smoke test
- Each major command has a smoke test
- Each adapter has a smoke test

**Example:**
```rust
// tests/smoke/var_smoke.rs
#[test]
fn smoke_var_seed() {
    let shell = Shell::new();
    
    // Set seed
    shell.execute("-var.seed.set.42").unwrap();
    
    // Get seed
    let result = shell.execute("-var.seed.get").unwrap();
    assert_eq!(result, "42");
}
```

---

### Performance Tests

**Location:** `tests/benchmark/`

**Purpose:** Verify performance budgets

**Characteristics:**
- Use criterion or similar
- Run separately from unit tests
- Compare against baseline
- Alert on regression

**Categories:**
- Micro-benchmarks (individual functions)
- Component benchmarks (shell, hints, router)
- End-to-end benchmarks (full command execution)
- Stress tests (extreme load)

---

### Contract Tests

**Location:** `tests/contract/`

**Purpose:** Verify protocol compliance

**Characteristics:**
- Generated from protocol definitions
- Test all implementations of a protocol
- Version-aware

**Example:**
```rust
// tests/contract/storage_contract.rs
#[test]
fn test_storage_contract_compliance() {
    let storage = create_test_storage();
    
    // Test store/retrieve contract
    let key = Key::new("test");
    let value = Value::new("data");
    
    storage.store(key.clone(), value.clone()).unwrap();
    let retrieved = storage.retrieve(&key).unwrap();
    
    assert_eq!(retrieved, Some(value));
}
```

---

### Adapter Tests

**Location:** `tests/adapter/`

**Purpose:** Verify adapter implementations

**Categories:**
- **Compliance tests**: Verify EngineBinding implementation
- **Integration tests**: Verify with actual/mock engine
- **Performance tests**: Verify adapter overhead

**Example:**
```rust
// tests/adapter/engene_compliance.rs
#[test]
fn test_engene_entity_lifecycle() {
    let adapter = EngeneBinding::new_test();
    
    let entity = adapter.create_entity().unwrap();
    assert!(adapter.entity_exists(entity).unwrap());
    
    adapter.destroy_entity(entity).unwrap();
    assert!(!adapter.entity_exists(entity).unwrap());
}
```

---

## Coverage Requirements

### Minimum Coverage by Category

| Category | Minimum | Target |
|----------|---------|--------|
| Core crates | 80% | 90% |
| Apps | 70% | 85% |
| Adapters | 70% | 85% |
| Shell/Hints | 80% | 90% |
| Protocol | 90% | 95% |

### Coverage Measurement

**Tool:** `cargo tarpaulin` or `cargo llvm-cov`

**CI Integration:**
```yaml
coverage:
  script:
    - cargo llvm-cov --workspace --lcov --output-path lcov.info
    - codecov upload
  artifacts:
    - lcov.info
```

### Coverage Reports

- Generated on every PR
- Compared against main branch
- Blocking if coverage decreases by > 2%

---

## Test Infrastructure

### Test Harness

**Location:** `tests/harness/`

**Purpose:** Shared test utilities

**Components:**
- Test shell instance
- Mock adapters
- Test fixtures
- Assertion helpers

**Example:**
```rust
// tests/harness/mod.rs
pub fn create_test_shell() -> Shell {
    Shell::new()
        .with_adapter(MockAdapter::new())
        .with_config(TestConfig::default())
}
```

---

### Mock Infrastructure

**Location:** `tests/mocks/`

**Purpose:** Mock implementations for testing

**Components:**
- MockEngineBinding
- MockStorage
- MockScheduler

**Example:**
```rust
pub struct MockEngineBinding {
    entities: HashSet<EntityId>,
}

impl EngineBinding for MockEngineBinding {
    fn entity_exists(&self, id: EntityId) -> Result<bool, EngineError> {
        Ok(self.entities.contains(&id))
    }
    // ... other methods
}
```

---

### Test Fixtures

**Location:** `tests/fixtures/`

**Purpose:** Test data and configurations

**Types:**
- Configuration files
- Sample data
- Expected outputs

---

## Quality Gates

### Pre-Merge Gates

| Gate | Requirement |
|------|-------------|
| Unit tests | All pass |
| Integration tests | All pass |
| Smoke tests | All pass |
| Coverage | ≥ minimum |
| Lint | No errors |
| Format | Correct |

### Pre-Release Gates

| Gate | Requirement |
|------|-------------|
| All pre-merge gates | Pass |
| Performance tests | No regression |
| Contract tests | All pass |
| Adapter tests | All pass |
| Documentation | Up to date |

---

## Test Naming Conventions

### Pattern

```
<category>_<component>_<scenario>_<expected_result>
```

### Examples

```
unit_parser_command_simple_parses_successfully
unit_parser_command_invalid_returns_error
integration_shell_command_set_executes_correctly
smoke_var_seed_basic_works
contract_storage_store_retrieve_roundtrip
adapter_engene_entity_lifecycle_compliant
bench_shell_parse_command_latency
```

---

## Test Documentation Requirements

### Each Test Must Have

1. **Purpose** — What is being tested
2. **Scenario** — What conditions are tested
3. **Expected** — What result is expected

### Example

```rust
/// Test: var.seed.set command
/// Purpose: Verify seed can be set and retrieved
/// Scenario: Set seed to 42, then retrieve it
/// Expected: Retrieved value equals set value
#[test]
fn test_var_seed_set_and_get() {
    // ...
}
```

---

## Test Matrix

### Apps vs Test Types

| App | Unit | Integration | Smoke | Contract | Performance |
|-----|------|-------------|-------|----------|-------------|
| init | ✓ | ✓ | ✓ | - | - |
| contracts | ✓ | ✓ | ✓ | ✓ | - |
| schedule | ✓ | ✓ | ✓ | ✓ | ✓ |
| storage | ✓ | ✓ | ✓ | ✓ | ✓ |
| trace | ✓ | ✓ | ✓ | - | ✓ |
| bench | ✓ | ✓ | ✓ | - | ✓ |
| alloc | ✓ | ✓ | ✓ | - | ✓ |
| laws | ✓ | ✓ | ✓ | - | - |
| determinism | ✓ | ✓ | ✓ | - | ✓ |
| bridge | ✓ | ✓ | ✓ | ✓ | ✓ |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Test Philosophy | 15% | Principles stated |
| Test Categories | 20% | Categories defined |
| Coverage Requirements | 20% | Requirements set |
| Test Infrastructure | 15% | Components outlined |
| Quality Gates | 15% | Gates defined |
| Naming Conventions | 20% | Pattern defined |
| Test Matrix | 15% | Matrix created |

**Overall: 17%** — Strategy defined, infrastructure outlined

---

## References

- [LEVIATHAN_07_PERF_BUDGET.md](LEVIATHAN_07_PERF_BUDGET.md) — Performance budgets
- [LEVIATHAN_03_PROTOCOL_MODEL.md](LEVIATHAN_03_PROTOCOL_MODEL.md) — Contract tests
- [LEVIATHAN_04_ADAPTER_BOUNDARY.md](LEVIATHAN_04_ADAPTER_BOUNDARY.md) — Adapter tests
