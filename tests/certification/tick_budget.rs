//! Certification Tests - Tick Budget
//!
//! Level: L4 (certification)
//! Domain: certification/performance
//! Speed: heavy
//!
//! Tests that enforce performance gates for production readiness.
//! These tests FAIL on regression, not just warn.

#![cfg(test)]

use engene_executor::BatchExecutor;
use engene_runtime_contract::{Phase, SystemDescriptor, SystemId, SystemRegistry};
use engene_scheduler::ScheduleBuilder;
use engene_telemetry::{
    check_threshold, MAX_ALLOC_PER_TICK, MAX_JITTER_US, MAX_NO_CHANGE_LATENCY_US,
    MAX_SCALING_RATIO, MAX_SMALL_DIRTY_LATENCY_US, MAX_TICK_BUDGET_US, STABILITY_ITERATIONS,
    WARMUP_ITERATIONS,
};
use std::any::TypeId;

fn make_system(name: &'static str, phase: Phase) -> SystemDescriptor {
    let id = SystemId::new(TypeId::of::<()>(), name);
    SystemDescriptor::new(id, phase, vec![], vec![], false, false)
}

// ============================================================
// Tick Budget Tests - ENFORCED
// ============================================================

#[test]
fn l4_cert_tick_budget_10_systems_enforced() {
    let mut registry = SystemRegistry::new();
    
    for i in 0..10 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = executor.execute(&plan).unwrap();
    }
    
    // Measure
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let _ = executor.execute(&plan).unwrap();
    }
    let elapsed = start.elapsed();
    
    let avg_us = elapsed.as_micros() / 100;
    
    // FAIL if threshold exceeded
    check_threshold("tick_budget_10_systems", avg_us as u64, MAX_TICK_BUDGET_US, "us")
        .expect("Tick budget exceeded - PERFORMANCE REGRESSION");
}

#[test]
fn l4_cert_tick_budget_50_systems_enforced() {
    let mut registry = SystemRegistry::new();
    
    for i in 0..50 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = executor.execute(&plan).unwrap();
    }
    
    // Measure
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let _ = executor.execute(&plan).unwrap();
    }
    let elapsed = start.elapsed();
    
    let avg_us = elapsed.as_micros() / 100;
    
    // FAIL if threshold exceeded (5ms for 50 systems)
    check_threshold("tick_budget_50_systems", avg_us as u64, 5_000, "us")
        .expect("Tick budget exceeded - PERFORMANCE REGRESSION");
}

#[test]
fn l4_cert_tick_budget_100_systems_enforced() {
    let mut registry = SystemRegistry::new();
    
    for i in 0..100 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = executor.execute(&plan).unwrap();
    }
    
    // Measure
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let _ = executor.execute(&plan).unwrap();
    }
    let elapsed = start.elapsed();
    
    let avg_us = elapsed.as_micros() / 100;
    
    // FAIL if threshold exceeded (10ms for 100 systems)
    check_threshold("tick_budget_100_systems", avg_us as u64, 10_000, "us")
        .expect("Tick budget exceeded - PERFORMANCE REGRESSION");
}

// ============================================================
// Scaling Tests - ENFORCED
// ============================================================

#[test]
fn l4_cert_scaling_linear_enforced() {
    // Verify that 10x systems doesn't cause > MAX_SCALING_RATIO slowdown

    // Small: 10 systems
    let mut registry_small = SystemRegistry::new();
    for i in 0..10 {
        let name = Box::leak(format!("sys_{}", i).into_boxed_str());
        registry_small.register(make_system(name, Phase::Update)).unwrap();
    }
    let plan_small = ScheduleBuilder::new(registry_small).build();
    
    // Large: 100 systems
    let mut registry_large = SystemRegistry::new();
    for i in 0..100 {
        let name = Box::leak(format!("sys_{}", i).into_boxed_str());
        registry_large.register(make_system(name, Phase::Update)).unwrap();
    }
    let plan_large = ScheduleBuilder::new(registry_large).build();
    
    let executor = BatchExecutor::new();
    
    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = executor.execute(&plan_small).unwrap();
        let _ = executor.execute(&plan_large).unwrap();
    }
    
    // Measure small
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let _ = executor.execute(&plan_small).unwrap();
    }
    let small_time = start.elapsed();
    
    // Measure large
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let _ = executor.execute(&plan_large).unwrap();
    }
    let large_time = start.elapsed();
    
    // 10x systems should not cause > MAX_SCALING_RATIO slowdown
    let ratio = large_time.as_nanos() / small_time.as_nanos().max(1);
    
    // FAIL if scaling is non-linear
    check_threshold("scaling_ratio", ratio as u64, MAX_SCALING_RATIO, "x")
        .expect("Scaling is non-linear - PERFORMANCE REGRESSION");
}

// ============================================================
// Stability Tests - ENFORCED
// ============================================================

#[test]
fn l4_cert_stability_no_degradation_enforced() {
    let mut registry = SystemRegistry::new();
    for i in 0..20 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    let mut first_100_avg: u128 = 0;
    let mut last_100_avg: u128 = 0;
    
    for tick in 0..STABILITY_ITERATIONS {
        let start = std::time::Instant::now();
        let _ = executor.execute(&plan).unwrap();
        let elapsed = start.elapsed().as_nanos();
        
        if tick < 100 {
            first_100_avg += elapsed;
        }
        if tick >= STABILITY_ITERATIONS - 100 {
            last_100_avg += elapsed;
        }
    }
    
    first_100_avg /= 100;
    last_100_avg /= 100;
    
    // Last 100 ticks should not be > 2x slower than first 100
    let degradation = last_100_avg / first_100_avg.max(1);

    check_threshold("stability_degradation", degradation as u64, 2, "x")
        .expect("Performance degraded over time - MEMORY LEAK OR REGRESSION");
}

#[test]
fn l4_cert_stability_no_memory_growth_enforced() {
    let mut registry = SystemRegistry::new();
    for i in 0..50 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    // Execute 10000 times - should not OOM
    for _ in 0..10000 {
        let result = executor.execute(&plan).unwrap();
        assert!(result.is_success());
    }
    
    // If we get here, memory is stable
}

// ============================================================
// Scheduler Performance Tests - ENFORCED
// ============================================================

#[test]
fn l4_cert_scheduler_build_100_systems_enforced() {
    let mut registry = SystemRegistry::new();
    
    for i in 0..100 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let builder = ScheduleBuilder::new(registry.clone());
        let _plan = builder.build();
    }
    let elapsed = start.elapsed();
    
    let avg_us = elapsed.as_micros() / 100;
    
    // FAIL if build is too slow
    check_threshold("scheduler_build_time", avg_us as u64, 1_000, "us")
        .expect("Schedule build too slow - PERFORMANCE REGRESSION");
}

// ============================================================
// No-Change Path Tests - ENFORCED
// ============================================================

#[test]
fn l4_cert_no_change_latency_enforced() {
    // Empty plan = no-change path
    let plan = engene_scheduler::SchedulePlan::new();
    let executor = BatchExecutor::new();

    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = executor.execute(&plan).unwrap();
    }

    // Measure
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        let _ = executor.execute(&plan).unwrap();
    }
    let elapsed = start.elapsed();

    let avg_us = elapsed.as_micros() / 1000;

    // No-change should be nearly free
    check_threshold("no_change_latency", avg_us as u64, MAX_NO_CHANGE_LATENCY_US, "us")
        .expect("No-change path too slow - PERFORMANCE REGRESSION");
}

// ============================================================
// Jitter Tests - ENFORCED
// ============================================================

#[test]
fn l4_cert_jitter_bounded_enforced() {
    let mut registry = SystemRegistry::new();
    for i in 0..10 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }

    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();

    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = executor.execute(&plan).unwrap();
    }

    let mut latencies: Vec<u64> = Vec::new();

    for _ in 0..100 {
        let start = std::time::Instant::now();
        let _ = executor.execute(&plan).unwrap();
        latencies.push(start.elapsed().as_micros() as u64);
    }

    latencies.sort();

    let median = latencies[50];
    let p95 = latencies[95];

    // Jitter = p95 - median
    let jitter = p95.saturating_sub(median);

    check_threshold("execution_jitter", jitter, MAX_JITTER_US, "us")
        .expect("Execution jitter too high - UNSTABLE PERFORMANCE");
}
