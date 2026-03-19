# ECR_05 Implementation Plan: Hot Path Overhead Discipline Layer

**Document Type:** Implementation Plan
**Status:** Draft
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Engineers

---

## Executive Summary

**Goal:** Implement hot path overhead discipline layer, not just allocation logger.

**Purpose:** Guarantee zero hidden overhead in hot paths under real host workloads.

---

## Problem Statement

### Current Risk

ECR is an execution layer that adds value through:
- Access discipline
- Schedule quality
- Bounded runtime behavior

But any layer can become overhead if:
- It adds hidden allocations
- It performs background work
- It adds unexpected latency
- It has non-trivial idle cost

### The Iron Law

**ECR PERFORMANCE LAW:**

> ECR is allowed to exist only if its net effect is load-reducing or load-neutral under real host workloads.

**Implications:**
- If layer adds 0.5% CPU but gives 15% win → OK
- If layer is "smart" but eats 4% with no benefit → FAIL
- If layer is useful only on paper → FAIL

---

## Goals

### Primary Goal

**Zero hidden overhead in hot paths.**

### Secondary Goals

1. Near-zero idle overhead
2. Sub-percent active overhead
3. Net-positive runtime effect
4. Explicit diagnostic mode for heavy operations

---

## Non-Goals

| Item | Reason |
|------|--------|
| Always-on heavy tracing | Performance impact |
| File logging | I/O overhead |
| Heap profiler ambitions | Scope creep |
| Allocator framework religion | Not the point |
| Global runtime penalty | Unacceptable |

---

## Design Principles

### P1: Opt-In Heavy Operations

All expensive operations are:
- Disabled by default
- Explicitly enabled when needed
- Zero-cost when disabled

### P2: No Hidden Work

ECR does NOT:
- Spawn background threads
- Perform periodic cleanup
- Collect statistics without request
- Allocate in hot paths

### P3: Bounded Metadata

All metadata operations are:
- Pre-allocated
- Bounded in size
- No dynamic growth

### P4: Measurable Net Effect

Every feature must prove:
- Self-overhead budget
- Host benefit
- Net delta

---

## Metrics Framework

### A. Self-Overhead

| Metric | Budget | Measurement |
|--------|--------|-------------|
| Idle CPU | < 0.1% | Time without systems |
| Active CPU | < 1% | Time with systems |
| Memory footprint | < 1MB | Static allocation |
| Allocation count | 0 in hot path | Counted in tests |
| Latency contribution | < 0.1ms | Per-frame overhead |

### B. Host Benefit

| Metric | Target | Measurement |
|--------|--------|-------------|
| Frame time | Improved | With/without ECR |
| Scheduling efficiency | Improved | Worker occupancy |
| Stall reduction | Measurable | Conflict rate |
| Access narrowness | Enforced | No full-world access |

### C. Net Effect

| Metric | Target |
|--------|--------|
| Host with ECR | Measured |
| Host without ECR | Measured |
| Delta | Positive or neutral |

---

## Implementation Components

### Component 1: Hot Section Markers

**Purpose:** Mark code sections that must have zero overhead.

```rust
/// Mark a hot section with zero-allocation guarantee.
#[macro_export]
macro_rules! hot_section {
    ($name:expr, $block:block) => {
        // In debug mode: verify zero allocations
        // In release mode: no overhead
        $block
    };
}
```

**Tests:**
- Verify no allocations in marked sections
- Verify no panics in release mode
- Verify markers don't affect code generation

---

### Component 2: Allocation Counter (Diagnostic Mode)

**Purpose:** Count allocations in diagnostic builds only.

```rust
/// Allocation counter for diagnostic mode.
#[cfg(feature = "diagnostic")]
pub struct AllocationCounter {
    count: std::cell::Cell<usize>,
}

#[cfg(not(feature = "diagnostic"))]
pub struct AllocationCounter;

impl AllocationCounter {
    #[cfg(feature = "diagnostic")]
    pub fn increment(&self) {
        self.count.set(self.count.get() + 1);
    }
    
    #[cfg(not(feature = "diagnostic"))]
    pub fn increment(&self) {
        // No-op
    }
}
```

**Tests:**
- Diagnostic mode counts allocations
- Non-diagnostic mode has zero overhead
- Threshold violations detected

---

### Component 3: Threshold Failure (CI Mode)

**Purpose:** Fail tests when hot path allocates.

```rust
/// Hot path allocation threshold.
#[cfg(test)]
pub fn assert_no_allocations_in_hot_path<F: FnOnce()>(f: F) {
    #[cfg(feature = "diagnostic")]
    {
        let before = allocation_count();
        f();
        let after = allocation_count();
        assert_eq!(before, after, "Hot path allocated!");
    }
    
    #[cfg(not(feature = "diagnostic"))]
    {
        f();
    }
}
```

**Tests:**
- Test fails if allocation detected
- Test passes if no allocation
- CI enforces in diagnostic mode

---

### Component 4: Smoke Verification

**Purpose:** Verify no hidden growth in production.

```rust
/// Smoke test for no hidden overhead.
#[test]
fn smoke_no_hidden_overhead() {
    // Run basic ECR operations
    // Verify:
    // - No unexpected allocations
    // - No background threads spawned
    // - No file I/O
    // - No network I/O
}
```

---

### Component 5: No-Op Overhead When Disabled

**Purpose:** Guarantee zero overhead when features disabled.

```rust
/// Measure overhead of disabled features.
#[test]
fn disabled_features_zero_overhead() {
    // Run with all diagnostic features disabled
    // Measure CPU time
    // Verify < 0.1% overhead
}
```

---

## Forbidden Patterns

### Forbidden in Hot Path

| Pattern | Reason | Alternative |
|---------|--------|-------------|
| `Vec::push` | Allocation | Pre-allocated buffer |
| `String::push` | Allocation | Pre-allocated string |
| `HashMap::insert` | Allocation | Pre-sized map |
| `format!` | Allocation | Pre-formatted strings |
| `clone()` | Allocation | References |
| `Box::new` | Allocation | Stack allocation |
| `Arc::new` | Allocation | References |
| Iterator `collect()` | Allocation | For loops |

### Forbidden Always

| Pattern | Reason |
|---------|--------|
| Background threads | Unpredictable overhead |
| Periodic cleanup | Hidden work |
| File I/O | Latency |
| Network I/O | Latency |
| Global mutable state | Thread safety cost |
| Locks in hot path | Contention |

---

## Test Strategy

### Unit Tests

| Test | Purpose |
|------|---------|
| `hot_section_no_alloc` | Verify hot section marker |
| `counter_disabled_zero_overhead` | Verify counter is no-op |
| `threshold_fails_on_alloc` | Verify threshold detection |
| `no_hidden_threads` | Verify no background work |

### Integration Tests

| Test | Purpose |
|------|---------|
| `full_pipeline_no_alloc` | End-to-end verification |
| `idle_overhead_minimal` | Verify idle overhead |
| `active_overhead_bounded` | Verify active overhead |

### Performance Tests

| Test | Purpose |
|------|---------|
| `benchmark_idle_cpu` | Measure idle overhead |
| `benchmark_active_cpu` | Measure active overhead |
| `benchmark_memory` | Measure memory footprint |

---

## Proof Points

### P1: Zero Allocations in Hot Path

**Evidence:**
- All hot sections marked
- Tests verify no allocations
- CI enforces in diagnostic mode

### P2: Near-Zero Idle Overhead

**Evidence:**
- Idle CPU < 0.1%
- No background threads
- No periodic work

### P3: Sub-Percent Active Overhead

**Evidence:**
- Active CPU < 1%
- Bounded metadata work
- No hidden allocations

### P4: Net-Positive Effect

**Evidence:**
- Host with ECR measured
- Host without ECR measured
- Delta positive or neutral

---

## Pass/Fail Criteria

### Pass

| Criterion | Threshold |
|-----------|-----------|
| All tests pass | 100% |
| Hot path allocations | 0 |
| Idle CPU overhead | < 0.1% |
| Active CPU overhead | < 1% |
| Memory footprint | < 1MB |
| Net effect | Positive or neutral |

### Fail

| Criterion | Failure Condition |
|-----------|-------------------|
| Hot path allocations | > 0 |
| Idle CPU overhead | > 0.1% |
| Active CPU overhead | > 1% |
| Hidden background work | Any |
| Net effect | Negative |

---

## Implementation Phases

### Phase 1: Core Infrastructure (Week 1)

- [ ] Hot section markers
- [ ] Allocation counter (diagnostic mode)
- [ ] Threshold failure (CI mode)
- [ ] Basic tests

### Phase 2: Verification (Week 2)

- [ ] Smoke tests
- [ ] Integration tests
- [ ] Performance benchmarks
- [ ] CI integration

### Phase 3: Documentation (Week 2)

- [ ] API documentation
- [ ] Performance guide
- [ ] Best practices
- [ ] Troubleshooting

---

## Dependencies

### Required

| Dependency | Purpose |
|------------|---------|
| `ecr-host-adapter` | Host integration |
| `engene-runtime-contract` | Core types |

### Optional

| Dependency | Purpose | Feature |
|------------|---------|---------|
| Allocation tracking | Diagnostic mode | `diagnostic` |

---

## Risks

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| False positives in tests | Medium | Medium | Tunable thresholds |
| Performance regression | Low | High | Benchmarks in CI |
| Feature creep | Medium | Medium | Strict scope |
| Platform differences | Low | Medium | Cross-platform tests |

---

## Success Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Hot path allocations | 0 | Counted in tests |
| Idle overhead | < 0.1% | CPU time |
| Active overhead | < 1% | CPU time |
| Memory footprint | < 1MB | Static |
| Test pass rate | 100% | CI |
| Net effect | Positive | Benchmark |

---

## Document Status

| Section | Completion |
|---------|------------|
| Problem Statement | 100% |
| Goals | 100% |
| Design Principles | 100% |
| Metrics Framework | 100% |
| Implementation Components | 100% |
| Forbidden Patterns | 100% |
| Test Strategy | 100% |
| Proof Points | 100% |
| Pass/Fail Criteria | 100% |

**Overall: 100%** — Implementation Plan Ready
