# SMOKE_TEST_MATRIX

**Document Type:** Test Specification
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define smoke test coverage for all Leviathan apps.

---

## Smoke Test Requirements

Every app must have:
- At least one smoke test file
- Coverage of all core commands
- Execution time < 5 seconds
- No external dependencies

---

## Test Matrix

### init

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-INIT-001 | `-init.project.test` | Project created |
| SMOKE-INIT-002 | `-init.config` | Config generated |
| SMOKE-INIT-003 | `-init.env.check` | Environment checked |

### contracts

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-CONTRACTS-001 | `-contracts.list` | List returned |
| SMOKE-CONTRACTS-002 | `-contracts.verify` | Verification result |
| SMOKE-CONTRACTS-003 | `-contracts.find.broken` | List returned |

### schedule

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-SCHEDULE-001 | `-schedule.task.test.run` | Task executed |
| SMOKE-SCHEDULE-002 | `-schedule.task.list` | List returned |
| SMOKE-SCHEDULE-003 | `-schedule.task.test.status` | Status returned |

### storage

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-STORAGE-001 | `-storage.set.key.value` | Value stored |
| SMOKE-STORAGE-002 | `-storage.get.key` | Value returned |
| SMOKE-STORAGE-003 | `-storage.list` | List returned |
| SMOKE-STORAGE-004 | `-storage.delete.key` | Value deleted |

### trace

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-TRACE-001 | `-trace.run.1` | Trace completed |
| SMOKE-TRACE-002 | `-trace.status` | Status returned |
| SMOKE-TRACE-003 | `-trace.show.last` | Trace shown |

### bench

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-BENCH-001 | `-bench.list` | List returned |
| SMOKE-BENCH-002 | `-bench.run.shell_parse` | Results returned |

### alloc

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-ALLOC-001 | `-alloc.strategy.get` | Strategy returned |
| SMOKE-ALLOC-002 | `-alloc.stats.show` | Stats shown |
| SMOKE-ALLOC-003 | `-alloc.leak.check` | Check completed |

### laws

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-LAWS-001 | `-laws.list` | List returned |
| SMOKE-LAWS-002 | `-laws.verify` | Verification result |
| SMOKE-LAWS-003 | `-laws.explain.LAW-01` | Explanation shown |

### determinism

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-DET-001 | `-determinism.seed.set.42` | Seed set |
| SMOKE-DET-002 | `-determinism.seed.get` | Seed returned |
| SMOKE-DET-003 | `-determinism.verify` | Verification result |

### bridge

| Test ID | Command | Expected Result |
|---------|---------|-----------------|
| SMOKE-BRIDGE-001 | `-bridge.list` | List returned |
| SMOKE-BRIDGE-002 | `-bridge.status.mock` | Status returned |

---

## Execution Order

1. Core tests (init, config)
2. Protocol tests (contracts, laws)
3. Operational tests (storage, schedule)
4. Diagnostic tests (trace, bench, alloc)
5. Integration tests (determinism, bridge)

---

## Document Status

**Overall: 15%** — Matrix defined, tests enumerated
