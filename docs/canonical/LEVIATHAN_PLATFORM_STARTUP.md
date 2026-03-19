# LEVIATHAN_PLATFORM_STARTUP

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## MINIMAL CONFIG

### Absolute Minimum Configuration

Leviathan operates with **zero configuration files** by default. All defaults are compiled in.

**Minimum viable startup requires:**
- Executable binary
- Terminal (interactive mode) or stdin (batch mode)

**No files required.**
**No environment variables required.**
**No configuration directory required.**

---

### Configuration Hierarchy

```
Priority (highest to lowest):
1. Command-line arguments
2. Environment variables (LEVIATHAN_*)
3. Project config (.leviathan/config.toml)
4. User config (~/.leviathan/config.toml)
5. Compiled defaults
```

**Minimum configuration state:**
- All defaults from compiled values
- No file reads on startup
- No network access
- No external dependencies

---

### Minimal Config File

If configuration is needed, minimum file:

```toml
# .leviathan/config.toml
[leviathan]
version = "0.1.0"
```

**That's it.** Everything else is optional.

---

## MINIMAL BOOT SEQUENCE

### Phase 0: Process Start (0-1ms)

```
OS loads binary
  ↓
Entry point (main)
  ↓
Set up signal handlers
  ↓
Initialize panic hook
  ↓
Initialize allocator (system default)
```

**No logging yet.**
**No configuration read yet.**
**No external access yet.**

---

### Phase 1: Argument Parsing (1-5ms)

```
Parse command-line arguments
  ↓
Determine mode:
  - Interactive (no args)
  - Command (-c "...")
  - Batch (-f ...)
  - Help (--help)
  - Version (--version)
```

**No allocation yet** (arguments on stack).
**No I/O yet.**

---

### Phase 2: Logging Init (5-10ms)

```
Initialize logging facade
  ↓
Set log level from:
  - CLI flag (--verbose, --quiet)
  - Env var (LEVIATHAN_LOG)
  - Default (Warn)
```

**Logging ready.**
**Still no external I/O.**

---

### Phase 3: Core Init (10-20ms)

```
Initialize error types
  ↓
Initialize protocol registry (empty)
  ↓
Initialize type registry (built-in types only)
```

**Core runtime ready.**
**No apps loaded yet.**
**No adapters loaded yet.**

---

### Phase 4: Shell Init (20-50ms)

```
Initialize shell engine
  ↓
Initialize parser
  ↓
Initialize tokenizer
  ↓
Initialize hint system (lazy)
  ↓
Load command history (if exists)
```

**Shell ready for input.**
**No apps registered yet.**
**No hints generated yet.**

---

### Phase 5: App Registration (50-100ms)

```
For each built-in app:
  Register app name
  Register routes
  Register hint providers (lazy)
```

**Apps registered.**
**No app state initialized.**
**All apps lazy.**

---

### Phase 6: Ready State (100-150ms total)

```
System ready for input
  ↓
Enter mode:
  - Interactive: REPL loop
  - Command: Execute once
  - Batch: Process file
```

**Total boot time: < 150ms**
**Memory footprint: < 5MB**
**CPU usage: 0% (idle)**

---

## MINIMAL FIRST COMMANDS

### Absolute First Command

```
-var.seed.get
```

**What it does:**
- Returns current seed value (default: 0)
- No side effects
- No I/O
- No allocation (value on stack)

**Execution path:**
```
parse: 0.1ms
resolve: 0.1ms
route: 0.05ms
execute: 0.05ms
output: 0.1ms
total: 0.4ms
```

---

### Minimal Initialization Command

```
-init.project.test
```

**What it does:**
- Creates `test/` directory
- Creates `.leviathan/config.toml`
- No other files
- No network access
- No background processes

**Execution path:**
```
parse: 0.1ms
resolve: 0.2ms
prepare: 1ms (directory check)
execute: 2ms (file creation)
output: 0.1ms
total: 3.4ms
```

---

### Minimal Diagnostic Command

```
-laws.list
```

**What it does:**
- Lists 12 steel laws
- No verification
- No I/O
- No allocation (static strings)

**Execution path:**
```
parse: 0.1ms
resolve: 0.05ms
execute: 0.05ms
output: 0.2ms
total: 0.4ms
```

---

## FIRST HEALTHY STATE

### Definition

A Leviathan instance is in **healthy state** when:

1. **Boot completed** (< 150ms)
2. **Shell ready** (accepting input)
3. **No errors logged** (since boot)
4. **Memory within budget** (< 5MB)
5. **CPU at idle** (0%)

---

### Verification Commands

```
# Verify shell is responsive
-var.seed.get
Expected: "0" or current seed

# Verify no errors
-laws.list
Expected: List of laws

# Verify apps registered
-contracts.list
Expected: List of contracts (may be empty)
```

---

### Healthy State Indicators

| Indicator | Expected Value | How to Verify |
|-----------|----------------|---------------|
| Boot time | < 150ms | Measure from start to prompt |
| Memory | < 5MB | OS tool (ps, top) |
| CPU | 0% | OS tool |
| Threads | 1 (main) | OS tool |
| File descriptors | < 10 | OS tool |
| Network connections | 0 | OS tool |

---

## FIRST DIAGNOSTIC PATH

### Step 1: Self-Check

```
# Basic responsiveness
-var.seed.get

# App registration
-init --help
-contracts --help
-schedule --help
...

# Law compliance
-laws.verify
```

---

### Step 2: Performance Check

```
# Measure boot time
time leviathan -c "var.seed.get"

# Expected: < 200ms total

# Measure command latency
time leviathan -c "var.seed.get"

# Expected: < 5ms
```

---

### Step 3: Memory Check

```
# Start Leviathan
leviathan

# In another terminal:
ps -o rss,vsz,command -p $(pgrep leviathan)

# Expected: RSS < 5MB, VSZ < 20MB
```

---

### Step 4: Stress Check

```
# Run 1000 commands
for i in {1..1000}; do
  leviathan -c "var.seed.get"
done

# Verify no memory growth
ps -o rss,vsz,command -p $(pgrep leviathan)

# Expected: RSS stable
```

---

## MINIMAL PROJECT STATE

### Required Files

```
project/
├── .leviathan/
│   └── config.toml
└── (nothing else required)
```

**config.toml minimum:**
```toml
[leviathan]
version = "0.1.0"
```

---

### Optional Files

```
project/
├── .leviathan/
│   ├── config.toml          # Required
│   ├── schemas/             # Optional
│   ├── templates/           # Optional
│   └── history.log          # Optional (created on use)
├── Cargo.toml               # If Rust project
├── README.md                # Documentation
└── src/                     # If code exists
```

---

### State Files (Created on Use)

```
project/.leviathan/
├── storage/                 # Created by storage app
│   └── data.db
├── traces/                  # Created by trace app
│   └── *.trace
├── recordings/              # Created by determinism app
│   └── *.rec
└── benchmarks/              # Created by bench app
    └── *.baseline
```

**None of these exist on day zero.**
**All created on demand.**

---

## WHAT MUST EXIST ON DAY ZERO

### In Repository

```
leviathan/
├── Cargo.toml               # Workspace definition
├── README.md                # Project overview
├── .gitignore               # Git ignore rules
├── docs/
│   └── canonical/           # Architecture docs
├── crates/
│   └── (crate skeletons)    # Directory structure
├── apps/
│   └── (app skeletons)      # Directory structure
├── adapters/
│   └── (adapter skeletons)  # Directory structure
└── tests/
    └── (test skeletons)     # Directory structure
```

---

### In Binary Distribution

```
leviathan.exe (or leviathan)
```

**Single binary.**
**No DLLs.**
**No config files.**
**No data files.**

---

### In Documentation

```
docs/canonical/
├── LEVIATHAN_00_VISION.md
├── LEVIATHAN_01_STEEL_LAWS.md
├── LEVIATHAN_02_PLATFORM_MAP.md
├── LEVIATHAN_03_PROTOCOL_MODEL.md
├── LEVIATHAN_04_ADAPTER_BOUNDARY.md
├── LEVIATHAN_05_LANGUAGE_MODEL.md
├── LEVIATHAN_06_SHELL_AND_HINTS.md
├── LEVIATHAN_07_PERF_BUDGET.md
├── LEVIATHAN_08_TEST_STRATEGY.md
├── LEVIATHAN_09_RELEASE_LEVELS.md
└── LEVIATHAN_10_SECURITY_AND_SAFETY.md
```

**All canonical docs must exist.**
**All must be at least 15% complete.**

---

## WHAT MUST NOT EXIST ON DAY ZERO

### No Generated Files

```
# Must NOT exist:
target/                      # Build artifacts
*.rs.bk                      # Editor backups
.DS_Store                    # OS files
.idea/                       # IDE configs
.vscode/                     # IDE configs
```

---

### No Runtime State

```
# Must NOT exist:
.leviathan/storage/          # Storage data
.leviathan/traces/           # Trace data
.leviathan/recordings/       # Recordings
.leviathan/benchmarks/       # Benchmarks
*.log                        # Log files
*.db                         # Database files
```

---

### No Hidden Dependencies

```
# Must NOT be required:
~/.leviathan/                # User config (optional)
/etc/leviathan/              # System config (optional)
Environment variables        # Not required
Network access               # Not required
External services            # Not required
```

---

## ZERO SMOKE PATH

### Definition

The **zero smoke path** is the minimum sequence of operations that proves the system is functional.

---

### Zero Smoke Path Sequence

```
1. Boot
   leviathan
   Expected: Prompt appears in < 150ms

2. First command
   -var.seed.get
   Expected: "0" in < 5ms

3. Basic operation
   -var.seed.set.42
   Expected: "OK" in < 5ms

4. Verify
   -var.seed.get
   Expected: "42" in < 5ms

5. Exit
   exit
   Expected: Process terminates in < 50ms
```

**Total time: < 200ms**
**Total commands: 5**
**Total allocations: < 100KB**

---

### Zero Smoke Path Success Criteria

| Criterion | Threshold | Measurement |
|-----------|-----------|-------------|
| Boot time | < 150ms | Time to prompt |
| First command | < 5ms | Time to output |
| Memory at idle | < 5MB | RSS after boot |
| CPU at idle | 0% | CPU when waiting for input |
| Exit time | < 50ms | Time to terminate |

---

## MINIMAL OPERATIONAL PATH

### Interactive Mode

```
1. User starts: leviathan
2. System boots: < 150ms
3. Prompt appears
4. User types: -var.seed.get
5. System responds: "0"
6. User types: exit
7. System terminates: < 50ms
```

**Total session: < 1 second**
**Memory peak: < 5MB**
**CPU peak: < 1%**

---

### Batch Mode

```
1. User starts: leviathan -f script.lv
2. System boots: < 150ms
3. Script executes
4. System terminates: < 50ms after completion
```

**Memory peak: depends on script**
**CPU peak: up to 100% during execution**

---

### Single Command Mode

```
1. User starts: leviathan -c "-var.seed.get"
2. System boots: < 150ms
3. Command executes: < 5ms
4. Output: "0"
5. System terminates: < 50ms
```

**Total time: < 200ms**
**Memory peak: < 5MB**
**CPU peak: < 5%**

---

## BOOT TIME BUDGET

### Budget Allocation

| Phase | Budget | Accumulated |
|-------|--------|-------------|
| Process start | 1ms | 1ms |
| Argument parsing | 4ms | 5ms |
| Logging init | 5ms | 10ms |
| Core init | 10ms | 20ms |
| Shell init | 30ms | 50ms |
| App registration | 50ms | 100ms |
| Ready state | 50ms | 150ms |

**Total budget: 150ms**
**Hard limit: 200ms**

---

### Boot Time Violations

**If boot time exceeds 200ms:**

1. Log warning
2. Record boot phases
3. Alert on repeated violations
4. Require investigation

**Boot time regression is a blocking issue.**

---

## MINIMAL RESOURCE USAGE

### Memory Budget at Idle

| Region | Budget | Notes |
|--------|--------|-------|
| Code | 5MB | Executable |
| Static data | 1MB | Constants |
| Heap | 1MB | Minimal allocations |
| Stack | 1MB | Default stack |
| **Total** | **8MB** | **Maximum at idle** |

---

### CPU Budget at Idle

| Component | Budget | Notes |
|-----------|--------|-------|
| Main thread | 0% | Blocked on input |
| Background threads | 0 | None at idle |
| Timer threads | 0 | None at idle |
| **Total** | **0%** | **At idle** |

---

### File Descriptor Budget at Idle

| Type | Count | Notes |
|------|-------|-------|
| stdin | 1 | Standard input |
| stdout | 1 | Standard output |
| stderr | 1 | Standard error |
| Config files | 0 | Not opened at idle |
| Log files | 0-1 | Optional |
| **Total** | **3-4** | **Maximum at idle** |

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Minimal Config | 25% | Defined |
| Minimal Boot Sequence | 25% | Phases defined |
| Minimal First Commands | 25% | Examples given |
| First Healthy State | 20% | Criteria defined |
| First Diagnostic Path | 20% | Steps defined |
| Minimal Project State | 25% | Structure defined |
| What Must Exist | 25% | Lists complete |
| What Must Not Exist | 25% | Lists complete |
| Zero Smoke Path | 25% | Sequence defined |
| Boot Time Budget | 25% | Budgets allocated |
| Minimal Resource Usage | 25% | Budgets defined |

**Overall: 24%** — Startup model defined
