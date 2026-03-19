# Leviathan Test Architecture

## Overview

This document defines the structured test taxonomy for the Leviathan project.

## Test Levels

| Level | Name | Description | Speed |
|-------|------|-------------|-------|
| L0 | Unit/Atomics | Single contract, single entity, single invariant | quick |
| L1 | Component/Subsystem | One module or subsystem, no heavy integration | quick |
| L2 | Runtime Shell | Runtime assembly, resources, bootstrap, phase boundaries | medium |
| L3 | Integration/Cross-domain | Multiple subsystems together | medium |
| L4 | Certification/Perf/Regression | Speed, boundaries, no degradation, release-gates | heavy |

## Test Types

| Type | Description |
|------|-------------|
| semantic | Correctness of behavior |
| structural | Correctness of structure |
| boundary | Ownership/role correctness |
| safety | Fallback/invalid input handling |
| performance | Time, throughput, scaling |
| stability/regression | Prevent old bugs from returning |

## Test Domains

| Domain | Description |
|--------|-------------|
| kernel | Runtime contract, scheduler, executor, telemetry |
| ecs | Entity lifecycle, storage, queries, commands |
| world | World state, streaming, persistence, spatial |
| runtime_shell | Assemblies, bootstrap, phase boundaries |
| integration | Cross-domain routes |
| tools | Doctor, editor shell, tools purity |
| certification | Perf, scaling, regression |

## Naming Convention

Format: `l<level>_<domain>_<behavior>_<expected_result>`

Examples:
- `l0_kernel_system_id_creates_unique_ids`
- `l0_kernel_batch_accepts_non_conflicting`
- `l1_ecs_spawn_assigns_unique_entity_id`
- `l2_runtime_tools_bootstrap_has_no_world_grid`
- `l3_integration_damage_route_preserves_event_order`
- `l4_perf_spatial_small_dirty_is_cheaper_than_full_rebuild`

## Test Suites

### Quick Suite
Run continuously during development.

- kernel_atomic (L0)
- ecs_atomic (L0)
- world_atomic (L0)
- runtime_shell_atomic (L0)

### Medium Suite
Run before each commit.

- integration_atomic (L0-L1)
- tools_atomic (L0-L1)
- certification basic (L4)

### Heavy Suite
Run before merge/checkpoint.

- runtime_systems
- engine_contracts
- production_candidate
- perf/certification full

## Current Inventory

### Kernel Tests (107 total, 2 ignored)

| Crate | Count | Level | Domain | Performance Tests |
|-------|-------|-------|--------|-------------------|
| engene-runtime-contract | 24 | L0 | kernel | 3 (registration, iteration, find) |
| engene-scheduler | 20 | L0 | kernel | 2 (conflict check, empty batch) |
| engene-executor | 37 | L0 | kernel | 5 (repeated, empty, alloc, jitter, scaling) |
| engene-telemetry | 26 | L0 | kernel | 4 (disabled mode, repeated, aggregation) |

### Performance-Aware Tests

| Test | Type | What It Catches |
|------|------|-----------------|
| l0_kernel_executor_repeated_execution_stable | Stability | Execution time variance |
| l0_kernel_executor_empty_plan_is_constant_time | Latency | Empty plan overhead |
| l0_kernel_executor_no_alloc_growth_on_repeat | Memory | Memory leaks in hot path |
| l0_kernel_executor_latency_jitter_bounded | Stability | Latency spikes |
| l0_kernel_executor_scaling_is_linear | Scaling | Non-linear degradation |
| l0_kernel_batch_conflict_check_is_fast | Latency | O(n²) conflict detection |
| l0_kernel_batch_empty_batch_accepts_instantly | Latency | Empty batch overhead |
| l0_kernel_hot_section_disabled_mode_is_near_zero_cost | Overhead | Telemetry overhead |
| l0_kernel_hot_section_repeated_creation_no_growth | Memory | Allocation growth |
| l0_kernel_allocation_report_aggregation_is_linear | Scaling | Report aggregation cost |
| l0_kernel_registry_registration_is_constant_time | Scaling | O(n) registration |
| l0_kernel_registry_iteration_is_fast | Latency | Iteration cost |
| l0_kernel_registry_find_is_constant_time | Latency | Lookup cost |

### Integration Tests (12 tests)

| File | Tests | What They Prove |
|------|-------|-----------------|
| tests/integration_atomic/pipeline_atomic.rs | 12 | Pipeline execution, phase ordering, error propagation, scaling |

### Certification Tests (9 tests)

| File | Tests | What They Prove |
|------|-------|-----------------|
| tests/certification/tick_budget.rs | 9 | Tick budget gates, scaling, stability |

### Total Inventory

| Category | Count |
|----------|-------|
| Kernel atomic | 107 |
| Integration atomic | 12 |
| Certification | 9 |
| **Total** | **128** |

## Target: 500+ Tests

### Current Status: 128 tests (26% of target)

| Category | Current | Target | Gap |
|----------|---------|--------|-----|
| Kernel atomic | 107 | 200 | +93 |
| ECS atomic | 0 | 120 | +120 |
| World atomic | 0 | 70 | +70 |
| Runtime shell atomic | 0 | 80 | +80 |
| Integration atomic | 12 | 70 | +58 |
| Tools atomic | 0 | 40 | +40 |
| Certification | 9 | 50 | +41 |
| Regression | 0 | 50 | +50 |
| **Total** | **128** | **680** | **+552** |

### Performance Control Tests (Now: 18)

| Type | Current | Target | Purpose |
|------|---------|--------|---------|
| Repeated execution | 3 | 10 | Catch degradation over time |
| Latency bounds | 5 | 15 | Catch slow paths |
| Scaling tests | 4 | 15 | Catch non-linear growth |
| Memory discipline | 3 | 10 | Catch allocation leaks |
| Jitter tests | 3 | 10 | Catch unstable execution |

## Next Steps

1. Add missing kernel tests (memory, config)
2. Add ECS atomic tests (entity lifecycle, storage, queries)
3. Add world atomic tests (world state, streaming, persistence)
4. Add integration route tests
5. Add certification/perf tests
6. Add regression tests for each fixed bug
