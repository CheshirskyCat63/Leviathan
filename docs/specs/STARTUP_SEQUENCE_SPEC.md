# LEVIATHAN_STARTUP_SEQUENCE_SPEC

**Document Type:** Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define the exact startup sequence for Leviathan platform, including timing budgets, state transitions, and failure handling.

---

## CANONICAL REFERENCE

This document aligns with [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md).

**Canonical Startup Phases:**
- Phase 0: Process Load (0-1ms)
- Phase 1: Argument Decode (1-5ms)
- Phase 2: Core Init (5-50ms)
- Phase 3: Shell Init (50-100ms)
- Phase 4: Ready (100-150ms)

---

## STARTUP OVERVIEW

### Total Budget

**Time to Ready State: < 150ms**

### Phase Breakdown

| Phase | Name | Start | End | Duration | Cumulative |
|-------|------|-------|-----|----------|------------|
| 0 | Process Load | 0ms | 1ms | 1ms | 1ms |
| 1 | Argument Decode | 1ms | 5ms | 4ms | 5ms |
| 2 | Core Init | 5ms | 50ms | 45ms | 50ms |
| 3 | Shell Init | 50ms | 100ms | 50ms | 100ms |
| 4 | Ready | 100ms | 150ms | 50ms | 150ms |

---

## PHASE 0: PROCESS LOAD

### Timing

| Metric | Budget |
|--------|--------|
| Start | 0ms |
| End | 1ms |
| Duration | < 1ms |

### Actions

**Action Sequence:**
```
0.0ms: OS loads binary into memory
0.1ms: Dynamic linker resolves symbols (if dynamic)
0.2ms: Entry point (main) called
0.3ms: Signal handlers registered
0.4ms: Panic hook registered
0.5ms: Global allocator initialized
0.6ms: Thread-local storage initialized
0.7ms: Static initialization complete
```

### State After Phase

| State | Value |
|-------|-------|
| Process | Running |
| Main thread | Active |
| Signal handlers | Registered |
| Panic hook | Registered |
| Allocator | Ready |
| Leviathan code | Not yet executing |

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Binary not found | OS | Exit before main |
| Missing library | OS/dynamic linker | Exit before main |
| Signal handler registration failed | Phase 0 | Log, continue without handlers |
| Panic hook registration failed | Phase 0 | Log, continue without hook |

### Verification

**Pass Criteria:**
- Process is running
- main() has been called
- No early crashes

**Verification Command:**
```bash
leviathan --version
# Expected: Exit 0, version printed
```

---

## PHASE 1: ARGUMENT DECODE

### Timing

| Metric | Budget |
|--------|--------|
| Start | 1ms |
| End | 5ms |
| Duration | < 4ms |

### Actions

**Action Sequence:**
```
1.0ms: argc/argv parsed
1.1ms: Short options decoded
1.2ms: Long options decoded
1.3ms: Positional arguments identified
1.4ms: Mode determined (interactive/batch/command)
1.5ms: Log level set from arguments
1.6ms: Config path determined (if specified)
1.7ms: Validation complete
```

### Arguments

| Argument | Type | Effect |
|----------|------|--------|
| (none) | Flag | Interactive mode |
| `-c <cmd>` | Option | Single command mode |
| `-f <file>` | Option | Batch mode |
| `--help` | Flag | Print help, exit |
| `--version` | Flag | Print version, exit |
| `--log-level <level>` | Option | Set log level |
| `--config <path>` | Option | Set config path |
| `--ci` | Flag | CI mode (JSON output) |

### State After Phase

| State | Value |
|-------|-------|
| Mode | Determined |
| Log level | Set |
| Config path | Set (or default) |
| Arguments | Validated |

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Unknown option | Parse | Print usage, exit 2 |
| Missing argument | Parse | Print usage, exit 2 |
| Invalid argument | Parse | Print usage, exit 2 |
| Conflicting options | Validation | Print error, exit 2 |

### Verification

**Pass Criteria:**
- Arguments parsed without error
- Mode determined
- No invalid arguments

**Verification Commands:**
```bash
leviathan --help
# Expected: Help printed, exit 0

leviathan --version
# Expected: Version printed, exit 0

leviathan -c "-var.seed.get"
# Expected: Command executed, exit 0

leviathan --invalid-option
# Expected: Error printed, exit 2
```

---

## PHASE 2: CORE INIT

### Timing

| Metric | Budget |
|--------|--------|
| Start | 5ms |
| End | 50ms |
| Duration | < 45ms |

### Actions

**Action Sequence:**
```
5ms:   Logging system initialized
7ms:   Error types created
10ms:  Protocol registry created (empty)
15ms:  Type registry created (built-ins only)
20ms:  Symbol table created (empty)
25ms:  Memory pools created
30ms:  Default configuration loaded
35ms:  Platform metadata initialized
40ms:  Core self-test (optional)
45ms:  Core init complete
```

### Components Initialized

| Component | Budget | State |
|-----------|--------|-------|
| Logging | 2ms | Ready |
| Error types | 1ms | Ready |
| Protocol registry | 5ms | Empty |
| Type registry | 5ms | Built-ins only |
| Symbol table | 3ms | Empty |
| Memory pools | 10ms | Pre-allocated |
| Configuration | 10ms | Loaded |
| Platform metadata | 5ms | Initialized |

### State After Phase

| State | Value |
|-------|-------|
| Logging | Ready |
| Protocol registry | Created, empty |
| Type registry | Built-in types only |
| Symbol table | Created, empty |
| Memory pools | Ready |
| Configuration | Loaded |
| Core | Ready |

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Logging init failed | Phase 2 | Continue without logging |
| Protocol registry failed | Phase 2 | Exit 3, cannot continue |
| Type registry failed | Phase 2 | Exit 3, cannot continue |
| Memory pool failed | Phase 2 | Exit 3, cannot continue |
| Config load failed | Phase 2 | Use defaults, log warning |

### Verification

**Pass Criteria:**
- Core components initialized
- No critical errors
- Memory within budget

**Verification Command:**
```bash
leviathan -c "-var.seed.get"
# Expected: Output "0", exit 0
# Verifies: Core init successful, shell can execute
```

---

## PHASE 3: SHELL INIT

### Timing

| Metric | Budget |
|--------|--------|
| Start | 50ms |
| End | 100ms |
| Duration | < 50ms |

### Actions

**Action Sequence:**
```
50ms:  Parser created
52ms:  Tokenizer created
54ms:  Lexer created
56ms:  Router created
58ms:  Resolver created
60ms:  History loaded (if exists)
65ms:  Hint system created (lazy)
70ms:  App registration begins
72ms:  init app registered
74ms:  contracts app registered
76ms:  schedule app registered
78ms:  storage app registered
80ms:  trace app registered
82ms:  bench app registered
84ms:  alloc app registered
86ms:  laws app registered
88ms:  determinism app registered
90ms:  bridge app registered
95ms:  Route table built
98ms:  Shell self-test (optional)
100ms: Shell init complete
```

### Components Initialized

| Component | Budget | State |
|-----------|--------|-------|
| Parser | 2ms | Ready |
| Tokenizer | 2ms | Ready |
| Lexer | 2ms | Ready |
| Router | 2ms | Ready |
| Resolver | 2ms | Ready |
| History | 5ms | Loaded or empty |
| Hints | 5ms | Created, lazy |
| App registration | 30ms | All apps registered |

### Apps Registered

| App | Registration Time | Routes |
|-----|-------------------|--------|
| init | 2ms | init.* |
| contracts | 2ms | contracts.* |
| schedule | 2ms | schedule.* |
| storage | 2ms | storage.* |
| trace | 2ms | trace.* |
| bench | 2ms | bench.* |
| alloc | 2ms | alloc.* |
| laws | 2ms | laws.* |
| determinism | 2ms | determinism.* |
| bridge | 2ms | bridge.* |

### State After Phase

| State | Value |
|-------|-------|
| Parser | Ready |
| Router | Ready |
| Resolver | Ready |
| History | Loaded |
| Hints | Ready (lazy) |
| Apps | Registered |
| Routes | Built |

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Parser creation failed | Phase 3 | Exit 4, cannot continue |
| Router creation failed | Phase 3 | Exit 4, cannot continue |
| History load failed | Phase 3 | Continue without history |
| App registration failed | Phase 3 | Skip app, log warning |
| No apps registered | Phase 3 | Exit 4, cannot continue |

### Verification

**Pass Criteria:**
- Shell components ready
- At least one app registered
- Routes available

**Verification Commands:**
```bash
leviathan -c "-var.seed.get"
# Expected: Output "0", exit 0

leviathan -c "-contracts.list"
# Expected: List of contracts, exit 0

leviathan -c "-storage.list"
# Expected: List of items, exit 0
```

---

## PHASE 4: READY

### Timing

| Metric | Budget |
|--------|--------|
| Start | 100ms |
| End | 150ms |
| Duration | < 50ms |

### Actions

**Action Sequence:**
```
100ms: Enter determined mode
105ms: Interactive: Display prompt
110ms: Batch: Open script file
115ms: Command: Execute single command
120ms: Wait for input (interactive)
130ms: First health check
140ms: Ready state confirmed
150ms: Startup complete
```

### Mode-Specific Actions

| Mode | Actions |
|------|---------|
| Interactive | Display prompt, wait for input |
| Batch | Open file, begin execution |
| Command | Execute command, exit |
| Help | Print help, exit |
| Version | Print version, exit |
| CI | Set JSON output, begin execution |

### State After Phase

| State | Value |
|-------|-------|
| Mode | Entered |
| Prompt | Displayed (interactive) |
| Input | Waiting (interactive) |
| Health | Verified |

### Healthy State Indicators

| Indicator | Expected Value |
|-----------|----------------|
| Process running | Yes |
| Memory usage | < 5MB |
| CPU usage | 0% (idle) |
| File descriptors | < 10 |
| Threads | 1 |
| Network connections | 0 |

### Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Prompt display failed | Phase 4 | Exit 4, cannot continue |
| Script file not found | Phase 4 | Exit 6, file not found |
| Command execution failed | Phase 4 | Exit 1, command error |

### Verification

**Pass Criteria:**
- Platform in expected mode
- Healthy state indicators met
- Ready for input (interactive)

**Verification Commands:**
```bash
# Interactive mode
leviathan
# Expected: Prompt displayed in < 150ms

# Command mode
leviathan -c "-var.seed.get"
# Expected: Output "0", exit 0, total time < 150ms

# Batch mode
echo "-var.seed.get" > test.lv
leviathan -f test.lv
# Expected: Output "0", exit 0
```

---

## STARTUP MEASUREMENT

### Measurement Points

| Point | Location | Metric |
|-------|----------|--------|
| T0 | main() entry | Process start |
| T1 | Arguments parsed | Phase 0 complete |
| T2 | Core init complete | Phase 1 complete |
| T3 | Shell init complete | Phase 2 complete |
| T4 | Prompt displayed | Phase 3 complete |

### Timing Verification

```bash
# Measure startup time
time leviathan -c "-var.seed.get"

# Expected output:
# real    0m0.150s  (or less)
# user    0m0.050s  (or less)
# sys     0m0.020s  (or less)
```

### CI Integration

```yaml
startup_test:
  script:
    - start=$(date +%s%N)
    - leviathan -c "-var.seed.get" > /dev/null
    - end=$(date +%s%N)
    - duration=$(( (end - start) / 1000000 ))
    - test $duration -lt 150
  allow_failure: false
```

---

## STARTUP FAILURE RECOVERY

### Recovery Strategy

| Phase | Failure | Recovery |
|-------|---------|----------|
| 0 | Process load | Cannot recover, OS handles |
| 1 | Argument decode | Print usage, exit 2 |
| 2 | Core init | Exit 3, cannot continue |
| 3 | Shell init | Exit 4, cannot continue |
| 4 | Ready | Exit 1, command error |

### Partial Startup

If startup fails partway:

1. Log error with phase
2. Release any initialized resources
3. Exit with appropriate code
4. User must fix and retry

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Startup Overview | 30% | Phases defined |
| Phase 0 | 30% | Detailed |
| Phase 1 | 30% | Detailed |
| Phase 2 | 30% | Detailed |
| Phase 3 | 30% | Detailed |
| Phase 4 | 30% | Detailed |
| Measurement | 25% | Methods defined |
| Failure Recovery | 25% | Strategy defined |

**Overall: 29%** — Startup sequence fully specified

---

## REFERENCES

- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md) — Canonical phases
- [LEVIATHAN_LIFECYCLE_SPEC.md](LIFECYCLE_SPEC.md) — Lifecycle model
- [LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md](../canonical/LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md) — Bootstrap details
