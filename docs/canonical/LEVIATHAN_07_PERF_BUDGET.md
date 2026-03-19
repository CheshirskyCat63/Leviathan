# LEVIATHAN_07_PERF_BUDGET

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define performance budgets for all Leviathan components: CPU, memory, latency, and throughput requirements.

---

## What This Document Must Contain

1. Performance philosophy
2. CPU budgets per component
3. Memory budgets per component
4. Latency requirements
5. Throughput requirements
6. Measurement methodology
7. Regression policy

---

## Why This Document Exists

Performance is a feature. Without explicit budgets, components grow without constraint. The "≤ 1% overhead" law becomes meaningless without measurement.

---

## Performance Philosophy

### Core Principle

> The control plane must not impact the runtime plane.

### Implications

1. **Idle overhead ≈ 0%** — When not in use, Leviathan costs nothing
2. **Active overhead ≤ 1%** — When in use, minimal impact
3. **Peak overhead ≤ 2%** — Under heavy use, still acceptable
4. **Latency < 1ms** — Commands execute instantly
5. **Memory < 1MB** — Small footprint, always

---

## CPU Budgets

### By Component

| Component | Idle | Active | Peak | Notes |
|-----------|------|--------|------|-------|
| **Core** |
| leviathan-core | 0% | 0% | 0% | No background work |
| leviathan-protocol | 0% | 0% | 0% | Compile-time only |
| leviathan-config | 0% | 0.1% | 0.2% | Config reload |
| leviathan-cli | 0% | 0.1% | 0.5% | Command processing |
| leviathan-shell | 0% | 0.1% | 0.5% | Command parsing |
| leviathan-hints | 0% | 0.5% | 1.0% | Hint generation |
| leviathan-router | 0% | 0.05% | 0.2% | Route dispatch |
| leviathan-memory | 0% | 0.1% | 0.3% | Allocation tracking |
| **Apps** |
| leviathan-init | 0% | 0.5% | 1.0% | Initialization |
| leviathan-contracts | 0% | 0.3% | 0.5% | Contract validation |
| leviathan-schedule | 0% | 0.2% | 0.5% | Task scheduling |
| leviathan-storage | 0% | 0.5% | 2.0% | I/O bound |
| leviathan-trace | 0% | 1.0% | 3.0% | Tracing overhead |
| leviathan-bench | 0% | 1.0% | 5.0% | Benchmarking |
| leviathan-alloc | 0% | 0.1% | 0.3% | Allocation stats |
| leviathan-laws | 0% | 0.5% | 1.0% | Law verification |
| leviathan-determinism | 0% | 0.3% | 0.5% | Determinism check |
| leviathan-bridge | 0% | 0.5% | 2.0% | External I/O |

### Aggregated Budgets

| Scenario | Budget |
|----------|--------|
| Idle (no interaction) | 0% |
| Light use (1 cmd/sec) | 0.5% |
| Normal use (5 cmd/sec) | 1.0% |
| Heavy use (20 cmd/sec) | 2.0% |
| Stress test (100 cmd/sec) | 5.0% |

---

## Memory Budgets

### By Component

| Component | Budget | Notes |
|-----------|--------|-------|
| **Core** |
| leviathan-core | 50KB | Platform metadata |
| leviathan-protocol | 0KB | Compile-time only |
| leviathan-config | 100KB | Config cache |
| leviathan-cli | 100KB | Argument parsing |
| leviathan-shell | 100KB | Parser state |
| leviathan-hints | 500KB | Hint cache |
| leviathan-router | 50KB | Routing table |
| leviathan-memory | 200KB | Allocation metadata |
| **Apps** |
| leviathan-init | 200KB | Initialization state |
| leviathan-contracts | 100KB | Contract cache |
| leviathan-schedule | 200KB | Task queue |
| leviathan-storage | 500KB | Buffer cache |
| leviathan-trace | 1MB | Trace buffer |
| leviathan-bench | 2MB | Benchmark data |
| leviathan-alloc | 100KB | Allocation stats |
| leviathan-laws | 100KB | Law registry |
| leviathan-determinism | 200KB | Determinism state |
| leviathan-bridge | 500KB | Bridge buffers |

### Total Budgets (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Scenario | Budget | Notes |
|----------|--------|-------|
| Idle | < 5MB | Shell + hints + minimal state |
| Normal | < 10MB | Typical operation |
| Heavy | < 15MB | Tracing, benchmarking active |
| Maximum | < 20MB | Hard limit, fail beyond |

---

## Latency Requirements

### Command Latency

| Command Type | Target | Maximum |
|--------------|--------|---------|
| Parse command | 100μs | 500μs |
| Route command | 50μs | 200μs |
| Execute (fast) | 1ms | 5ms |
| Execute (normal) | 10ms | 50ms |
| Execute (slow) | 100ms | 500ms |

### Hint Latency (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Metric | Target | Pass Ceiling | Violation |
|--------|--------|--------------|-----------|
| Context analysis | 5ms | 10ms | > 10ms |
| Hint generation | 10ms | 20ms | > 20ms |
| Popup render | 5ms | 10ms | > 10ms |
| **Total** | **20ms** | **50ms** | **> 90ms** |

**Definitions:**
- **Target** — Performance goal, expected under normal conditions
- **Pass Ceiling** — Maximum acceptable latency in CI tests
- **Violation** — Latency that fails the test

### Response Time

| Operation | Target | Maximum |
|-----------|--------|---------|
| Keystroke to display | 10ms | 50ms |
| Command to result | 50ms | 200ms |
| Error to message | 20ms | 100ms |

---

## Throughput Requirements

### Command Throughput

| Scenario | Target | Minimum |
|----------|--------|---------|
| Fast commands | 1000/sec | 500/sec |
| Normal commands | 100/sec | 50/sec |
| Slow commands | 10/sec | 5/sec |

### Hint Throughput

| Scenario | Target | Minimum |
|----------|--------|---------|
| Hint generation | 100/sec | 50/sec |
| Popup updates | 60/sec | 30/sec |

---

## Measurement Methodology

### Benchmark Infrastructure

**Location:** `tests/benchmark/`

**Framework:** criterion or custom

**Configuration:**
```rust
BenchmarkConfig {
    warmup_time: Duration::from_secs(3),
    measurement_time: Duration::from_secs(10),
    sample_count: 100,
    noise_threshold: 0.05,
}
```

### CPU Measurement

**Method:** CPU time via `std::time::Instant` or `criterion`

**Metrics:**
- Average CPU time per operation
- 95th percentile
- 99th percentile
- Maximum observed

### Memory Measurement

**Method:** Allocation tracking via custom allocator or `jemalloc`

**Metrics:**
- Peak memory usage
- Allocation count
- Allocation size distribution
- Fragmentation

### Latency Measurement

**Method:** End-to-end timing

**Metrics:**
- Average latency
- 95th percentile
- 99th percentile
- Maximum observed

---

## Regression Policy

### Definition

A performance regression occurs when:
- CPU usage exceeds budget by > 10%
- Memory usage exceeds budget by > 20%
- Latency exceeds maximum by > 50%

### Response

1. **Critical regression** (> 2x budget): PR blocked, immediate fix required
2. **Major regression** (1.5x - 2x budget): PR blocked, fix required before merge
3. **Minor regression** (1.1x - 1.5x budget): PR flagged, fix recommended
4. **Noise** (< 1.1x budget): No action, monitor

### CI Integration

```yaml
# In CI pipeline
performance_test:
  script:
    - cargo bench --workspace
    - python scripts/check_perf_budget.py
  artifacts:
    - target/criterion/
  allow_failure: false
```

---

## Performance Test Categories

### Unit Benchmarks

**Location:** `benches/` in each crate

**Purpose:** Benchmark individual functions

**Example:**
```rust
#[bench]
fn bench_parse_command(b: &mut Bencher) {
    let input = "-var.seed.set.42";
    b.iter(|| parse_command(input));
}
```

### Integration Benchmarks

**Location:** `tests/benchmark/`

**Purpose:** Benchmark component interactions

**Example:**
```rust
#[bench]
fn bench_shell_end_to_end(b: &mut Bencher) {
    let shell = Shell::new();
    b.iter(|| shell.execute("-var.seed.set.42"));
}
```

### Stress Tests

**Location:** `tests/benchmark/stress/`

**Purpose:** Test under extreme load

**Example:**
```rust
#[test]
fn stress_hints() {
    let shell = Shell::new();
    for _ in 0..10000 {
        shell.generate_hints("var seed ");
    }
}
```

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Performance Philosophy | 15% | Principles stated |
| CPU Budgets | 20% | Budgets defined |
| Memory Budgets | 20% | Budgets defined |
| Latency Requirements | 20% | Targets set |
| Throughput Requirements | 15% | Targets set |
| Measurement Methodology | 15% | Methods outlined |
| Regression Policy | 15% | Policy defined |

**Overall: 17%** — Budgets defined, methodology outlined

---

## References

- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — LAW-12: Lightweight Shell
- [LEVIATHAN_06_SHELL_AND_HINTS.md](LEVIATHAN_06_SHELL_AND_HINTS.md) — Shell architecture
- [LEVIATHAN_08_TEST_STRATEGY.md](LEVIATHAN_08_TEST_STRATEGY.md) — Test methodology
