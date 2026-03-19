# LEVIATHAN_FIRST_PERF_VERIFICATION

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, QA Leads

---

## Purpose

Define how to measure and verify performance budgets for Leviathan. This document establishes measurement methodology, baseline scenarios, and pass/fail criteria.

---

## MEASUREMENT PRINCIPLES

### Core Principles

1. **Measure, don't guess** — All claims backed by data
2. **Automate everything** — Manual measurement is unreliable
3. **Fail on regression** — CI blocks on budget violation
4. **Isolate variables** — Measure one thing at a time
5. **Reproduce results** — Same input, same measurement
6. **Document conditions** — Environment matters

### Measurement Environment

**Hardware Baseline:**
- CPU: Modern x86-64 or ARM64
- RAM: ≥ 8GB
- Storage: SSD preferred
- OS: Linux, macOS, or Windows

**Software Baseline:**
- Rust: Latest stable
- Build: Release mode with optimizations
- Other processes: Minimal background load

**Environment Variables:**
```
LEVIATHAN_BENCH=1
LEVIATHAN_BENCH_ITERATIONS=1000
LEVIATHAN_BENCH_WARMUP=100
```

---

## LATENCY MEASUREMENT

### Measurement Method

**Tool:** `std::time::Instant` or `criterion`

**Resolution:** Nanoseconds

**Process:**
```
1. Warmup: Run operation N times (discard results)
2. Measure: Run operation M times (record results)
3. Analyze: Compute statistics
4. Report: Output metrics
```

### Latency Metrics

| Metric | Definition |
|--------|------------|
| Mean | Average latency |
| Median | 50th percentile |
| P95 | 95th percentile |
| P99 | 99th percentile |
| Max | Maximum observed |
| StdDev | Standard deviation |

### Latency Budgets

| Operation | Target | Maximum | P99 |
|-----------|--------|---------|-----|
| Parse command | 100μs | 500μs | 200μs |
| Route command | 50μs | 200μs | 100μs |
| Fast path execute | 1ms | 5ms | 2ms |
| Hint generate | 10ms | 50ms | 20ms |
| Shell startup | 150ms | 200ms | 180ms |

### Latency Measurement Code Pattern

```
fn measure_latency(operation: impl Fn(), iterations: usize) -> LatencyReport {
    // Warmup
    for _ in 0..warmup_iterations {
        operation();
    }
    
    // Measure
    let mut latencies = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let start = Instant::now();
        operation();
        let elapsed = start.elapsed();
        latencies.push(elapsed);
    }
    
    // Analyze
    latencies.sort();
    let mean = latencies.iter().sum::<Duration>() / iterations as u32;
    let median = latencies[iterations / 2];
    let p95 = latencies[(iterations as f64 * 0.95) as usize];
    let p99 = latencies[(iterations as f64 * 0.99) as usize];
    let max = latencies[iterations - 1];
    
    LatencyReport { mean, median, p95, p99, max }
}
```

---

## CPU MEASUREMENT

### Measurement Method

**Tool:** Process CPU time via `std::time::SystemTime` or OS-specific APIs

**Metric:** CPU time as percentage of wall time

**Process:**
```
1. Record start CPU time
2. Execute operations for fixed duration
3. Record end CPU time
4. Compute CPU % = (CPU time / Wall time) × 100
```

### CPU Metrics

| Metric | Definition |
|--------|------------|
| CPU % | CPU time / Wall time × 100 |
| User % | User-mode CPU time |
| System % | Kernel-mode CPU time |
| Idle % | 100 - CPU % |

### CPU Budgets

| Scenario | Target | Maximum |
|----------|--------|---------|
| Idle (no commands) | 0% | 0.1% |
| Light use (1 cmd/sec) | 0.5% | 1% |
| Normal use (5 cmd/sec) | 1% | 2% |
| Heavy use (20 cmd/sec) | 2% | 5% |
| Stress (100 cmd/sec) | 5% | 10% |

### CPU Measurement Code Pattern

```
fn measure_cpu(operation: impl Fn(), duration: Duration) -> CpuReport {
    let start_time = SystemTime::now();
    let start_cpu = get_process_cpu_time();
    
    let mut iterations = 0;
    while SystemTime::now().duration_since(start_time).unwrap() < duration {
        operation();
        iterations += 1;
    }
    
    let end_cpu = get_process_cpu_time();
    let wall_time = SystemTime::now().duration_since(start_time).unwrap();
    let cpu_time = end_cpu - start_cpu;
    let cpu_percent = (cpu_time.as_secs_f64() / wall_time.as_secs_f64()) * 100.0;
    
    CpuReport {
        cpu_percent,
        iterations,
        wall_time,
        cpu_time,
    }
}
```

---

## MEMORY MEASUREMENT

### Measurement Method

**Tool:** Allocation tracking via custom allocator or `jemalloc` stats

**Metrics:**
- Peak memory usage
- Total allocations
- Allocation count
- Deallocation count
- Memory at exit

### Memory Metrics

| Metric | Definition |
|--------|------------|
| Peak | Maximum memory at any point |
| Current | Memory at measurement point |
| Allocated | Total bytes allocated |
| Freed | Total bytes freed |
| Leaked | Allocated - Freed |
| Count | Number of allocations |

### Memory Budgets

| Scenario | Target | Maximum |
|----------|--------|---------|
| Idle | < 5MB | < 10MB |
| Normal operation | < 10MB | < 15MB |
| Heavy operation | < 15MB | < 20MB |
| Maximum allowed | — | 20MB (fail beyond) |

### Memory Measurement Code Pattern

```
fn measure_memory(operation: impl Fn()) -> MemoryReport {
    let before = get_memory_usage();
    
    operation();
    
    let after = get_memory_usage();
    let peak = get_peak_memory_usage();
    
    MemoryReport {
        before,
        after,
        peak,
        delta: after - before,
    }
}
```

### Allocation Tracking

**Custom Allocator:**

```
#[global_allocator]
static ALLOC: TrackingAllocator = TrackingAllocator::new(System);

struct TrackingAllocator {
    inner: System,
    stats: AtomicStats,
}

impl TrackingAllocator {
    fn stats(&self) -> AllocatorStats {
        AllocatorStats {
            total_allocated: self.stats.total_allocated.load(),
            total_freed: self.stats.total_freed.load(),
            current: self.stats.current.load(),
            peak: self.stats.peak.load(),
            allocation_count: self.stats.allocation_count.load(),
        }
    }
}
```

---

## ALLOCATION MEASUREMENT

### Allocation Metrics

| Metric | Definition |
|--------|------------|
| Count | Number of allocations |
| Size | Total bytes allocated |
| Average | Average allocation size |
| Max | Largest single allocation |
| Hot path allocs | Allocations during fast command |

### Allocation Budgets

| Operation | Max Allocations | Max Bytes |
|-----------|-----------------|-----------|
| Parse command | 10 | 1KB |
| Route command | 5 | 512B |
| Fast path execute | 20 | 2KB |
| Hint generate | 100 | 10KB |
| Shell startup | 1000 | 100KB |

### Zero-Allocation Verification

For operations marked "zero-allocation":

```
fn verify_zero_allocation(operation: impl Fn()) {
    let before = ALLOC.stats().current;
    operation();
    let after = ALLOC.stats().current;
    
    assert!(
        after <= before,
        "Zero-allocation operation allocated {} bytes",
        after - before
    );
}
```

---

## BASELINE SCENARIOS

### Scenario 1: Shell Startup

**Purpose:** Verify boot time budget

**Command:**
```
leviathan -c "-var.seed.get"
```

**Measurement:**
- Time from process start to command completion
- Memory at exit
- CPU during execution

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| Total time | < 200ms | ≥ 200ms |
| Memory at exit | < 10MB | ≥ 10MB |
| CPU during | < 5% | ≥ 5% |

---

### Scenario 2: Fast Path Command

**Purpose:** Verify fast path latency

**Command:**
```
-var.seed.get
```

**Measurement:**
- Parse latency
- Route latency
- Execute latency
- Total latency

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| Parse | < 100μs | ≥ 100μs |
| Route | < 50μs | ≥ 50μs |
| Execute | < 1ms | ≥ 1ms |
| Total | < 5ms | ≥ 5ms |
| Allocations | < 10 | ≥ 10 |
| Memory delta | < 1KB | ≥ 1KB |

---

### Scenario 3: State Modification

**Purpose:** Verify state operations

**Command:**
```
-var.seed.set.42
```

**Measurement:**
- Total latency
- Memory delta
- Allocations

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| Total latency | < 5ms | ≥ 5ms |
| Memory delta | < 1KB | ≥ 1KB |
| Allocations | < 20 | ≥ 20 |

---

### Scenario 4: Hint Generation

**Purpose:** Verify hint budget

**Input:**
```
-var seed 
```
(Note: trailing space triggers hints)

**Measurement:**
- Context analysis time
- Hint generation time
- Total hint time
- Hint count

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| Total time | < 50ms | ≥ 50ms |
| Hint count | ≤ 100 | > 100 |
| Memory delta | < 10KB | ≥ 10KB |

---

### Scenario 5: Repeated Commands

**Purpose:** Verify no memory leak

**Command:**
```
-var.seed.set.42
```
Repeated 10,000 times

**Measurement:**
- Memory at start
- Memory at end
- Memory growth

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| Memory growth | < 100KB | ≥ 100KB |
| Peak memory | < 15MB | ≥ 15MB |
| Latency stability | < 10% variance | ≥ 10% variance |

---

### Scenario 6: Idle Overhead

**Purpose:** Verify zero idle overhead

**Setup:**
- Start shell
- Wait 60 seconds
- No commands executed

**Measurement:**
- CPU usage during idle
- Memory at start
- Memory at end

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| CPU during idle | < 0.1% | ≥ 0.1% |
| Memory growth | < 10KB | ≥ 10KB |
| Thread count | 1 | > 1 |

---

### Scenario 7: Heavy Load

**Purpose:** Verify behavior under stress

**Command:**
```
-var.seed.set.42
```
Repeated as fast as possible for 60 seconds

**Measurement:**
- Commands per second
- CPU usage
- Memory growth
- Latency degradation

**Pass Criteria:**
| Metric | Pass | Fail |
|--------|------|------|
| CPU | < 10% | ≥ 10% |
| Memory growth | < 1MB | ≥ 1MB |
| Latency P99 | < 10ms | ≥ 10ms |
| Commands/sec | > 100 | ≤ 100 |

---

## PASS/FAIL CRITERIA

### Overall Pass Criteria

A build passes performance verification when:

1. **All baseline scenarios pass**
2. **No memory leaks detected**
3. **No CPU usage at idle**
4. **Fast path < 5ms**
5. **Hint generation < 50ms**
6. **Startup < 200ms**
7. **No allocation regression**

### Overall Fail Criteria

A build fails performance verification when:

1. **Any baseline scenario fails**
2. **Memory leak detected**
3. **CPU usage at idle > 0.1%**
4. **Fast path ≥ 5ms**
5. **Hint generation ≥ 50ms**
6. **Startup ≥ 200ms**
7. **Allocation regression > 20%**

### Regression Definition

| Metric | Regression |
|--------|------------|
| Latency | > 20% increase from baseline |
| CPU | > 20% increase from baseline |
| Memory | > 20% increase from baseline |
| Allocations | > 50% increase from baseline |

---

## TEST INFRASTRUCTURE

### Test Location

```
leviathan/
├── tests/
│   ├── perf/
│   │   ├── bench_startup.rs
│   │   ├── bench_fast_path.rs
│   │   ├── bench_hints.rs
│   │   ├── bench_memory.rs
│   │   └── bench_load.rs
│   └── verify/
│       ├── verify_latency.rs
│       ├── verify_cpu.rs
│       ├── verify_memory.rs
│       └── verify_allocations.rs
```

### Test Execution

**Manual:**
```bash
cargo test --release --test perf
```

**CI:**
```yaml
perf_test:
  script:
    - cargo build --release
    - cargo test --release --test perf
    - python scripts/check_perf_budget.py
  artifacts:
    - target/perf-results/
```

### Result Reporting

**Format:**
```
SCENARIO: shell_startup
  metric: total_time
  value: 156ms
  target: < 200ms
  result: PASS

SCENARIO: fast_path
  metric: total_latency
  value: 2.3ms
  target: < 5ms
  result: PASS
  
SCENARIO: idle_overhead
  metric: cpu_percent
  value: 0.05%
  target: < 0.1%
  result: PASS
```

---

## MEASUREMENT TOOLS

### Built-in Tools

| Tool | Purpose |
|------|---------|
| `leviathan-bench` | Run performance benchmarks |
| `leviathan-trace` | Capture execution traces |
| `leviathan-alloc` | Track allocations |

### External Tools

| Tool | Purpose |
|------|---------|
| `perf` | Linux CPU profiling |
| `Instruments` | macOS profiling |
| `VTune` | Intel profiling |
| `valgrind` | Memory debugging |
| `heaptrack` | Heap profiling |

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Measurement Principles | 25% | Defined |
| Latency Measurement | 30% | Methods defined |
| CPU Measurement | 30% | Methods defined |
| Memory Measurement | 30% | Methods defined |
| Allocation Measurement | 30% | Methods defined |
| Baseline Scenarios | 35% | 7 scenarios |
| Pass/Fail Criteria | 30% | Defined |
| Test Infrastructure | 25% | Structure defined |

**Overall: 30%** — Verification methodology defined
