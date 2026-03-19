# LEVIATHAN_RUNTIME_MODES_SPEC

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Purpose

Define the runtime modes of Leviathan: how the platform behaves in different execution contexts. Each mode has distinct characteristics, state management, and performance profiles.

---

## Canonical Reference

This document aligns with:
- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [LEVIATHAN_BINARY_RUNTIME_MODEL.md](LEVIATHAN_BINARY_RUNTIME_MODEL.md)
- [LEVIATHAN_LIFECYCLE_SPEC.md](../specs/LIFECYCLE_SPEC.md)
- [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)

---

## Scope

### In Scope

- Mode definitions and triggers
- Mode-specific behavior
- State management per mode
- Performance characteristics per mode
- Mode transitions

### Out of Scope

- Shell implementation details (see shell layer)
- Adapter behavior (see adapter layer)
- App-specific logic (see apps)

---

## Mode Definitions

### Mode Index

| Mode | ID | Trigger | Description |
|------|-----|---------|-------------|
| Interactive | `interactive` | No arguments, `-i` | REPL-style interaction |
| Batch | `batch` | `-f <file>` | Script execution |
| Command | `command` | `-c "<cmd>"` | Single command |
| CI | `ci` | `--ci` | CI/CD pipeline |
| Profile | `profile` | `--profile` | Profiling mode |
| Daemon | `daemon` | `--daemon` | Background service (future) |

---

## Mode 1: Interactive

### Trigger

| Condition | Description |
|-----------|-------------|
| No arguments | `leviathan` |
| `-i` flag | `leviathan -i` |
| `--interactive` flag | `leviathan --interactive` |

### Characteristics

| Characteristic | Value |
|----------------|-------|
| Input | REPL (read-eval-print loop) |
| Output | Human-readable, colored |
| State | Persistent across commands |
| Hints | Active |
| History | Enabled |
| Exit | Explicit (`exit` or Ctrl+D) |

### Execution Model

```
Loop:
  1. Display prompt
  2. Read input
  3. Generate hints (if space pressed)
  4. Parse command
  5. Execute command
  6. Display result
  7. Update history
  8. Continue until exit
```

### State Management

| State | Lifetime | Storage |
|-------|----------|---------|
| Variables | Session | Memory |
| History | Session | Memory + file |
| App state | Session | Memory |
| Configuration | Process | Memory |

### Performance Profile

| Metric | Budget |
|--------|--------|
| Prompt latency | < 1ms |
| Hint latency | < 20ms (target), < 50ms (ceiling) |
| Command execution | Depends on command |
| Memory | < 10MB normal, < 15MB heavy |

### Startup Sequence

| Phase | Timing | Action |
|-------|--------|--------|
| 0 | 0-1ms | Process load |
| 1 | 1-5ms | Argument decode |
| 2 | 5-50ms | Core init |
| 3 | 50-100ms | Shell init |
| 4 | 100-150ms | Ready (prompt displayed) |

### Shutdown Sequence

| Phase | Timing | Action |
|-------|--------|--------|
| 1 | 0-5ms | Stop accepting input |
| 2 | 5-50ms | Save history |
| 3 | 50-100ms | Release resources |
| 4 | 100-150ms | Exit |

---

## Mode 2: Batch

### Trigger

| Condition | Description |
|-----------|-------------|
| `-f <file>` | `leviathan -f script.lv` |
| Piped input | `cat script.lv \| leviathan` |

### Characteristics

| Characteristic | Value |
|----------------|-------|
| Input | Script file |
| Output | Human-readable (or CI if `--ci`) |
| State | Persistent across commands in script |
| Hints | Disabled |
| History | Disabled |
| Exit | On completion or error |

### Execution Model

```
1. Load script file
2. For each line:
   a. Parse command
   b. Execute command
   c. Log result
   d. Continue or stop on error
3. Exit with appropriate code
```

### Error Handling

| Flag | Behavior |
|------|----------|
| Default | Stop on first error |
| `--continue-on-error` | Continue on error |
| `--fail-fast` | Stop immediately on error |

### State Management

| State | Lifetime | Storage |
|-------|----------|---------|
| Variables | Script execution | Memory |
| History | None | N/A |
| App state | Script execution | Memory |

### Performance Profile

| Metric | Budget |
|--------|--------|
| Script load | < 10ms per 1000 lines |
| Command execution | Depends on command |
| Memory | < 10MB + script size |

---

## Mode 3: Command

### Trigger

| Condition | Description |
|-----------|-------------|
| `-c "<cmd>"` | `leviathan -c "-var.seed.get"` |

### Characteristics

| Characteristic | Value |
|----------------|-------|
| Input | Single command |
| Output | Result only |
| State | Not persisted |
| Hints | Disabled |
| History | Disabled |
| Exit | Immediately after execution |

### Execution Model

```
1. Parse command
2. Execute command
3. Print result
4. Exit
```

### State Management

| State | Lifetime | Storage |
|-------|----------|---------|
| Variables | Command only | Memory (transient) |
| History | None | N/A |
| App state | Command only | Memory (transient) |

### Performance Profile

| Metric | Budget |
|--------|--------|
| Total execution | < 5ms (fast path) |
| Memory | < 5MB |

### Use Cases

| Use Case | Example |
|----------|---------|
| CI/CD | `leviathan -c "-contracts.verify"` |
| Scripting | `leviathan -c "-var.seed.get"` in shell script |
| Quick operation | One-off command |

---

## Mode 4: CI

### Trigger

| Condition | Description |
|-----------|-------------|
| `--ci` | `leviathan --ci -f script.lv` |
| Environment | `CI=true` environment variable |

### Characteristics

| Characteristic | Value |
|----------------|-------|
| Input | Script or command |
| Output | JSON, structured |
| State | Not persisted |
| Hints | Disabled |
| History | Disabled |
| Exit | Meaningful exit codes |

### Execution Model

```
1. Set JSON output mode
2. Disable colors
3. Enable verbose logging
4. Execute commands
5. Output JSON results
6. Exit with appropriate code
```

### Output Format

**Source:** [LEVIATHAN_REPORT_FORMAT_SPEC.md](LEVIATHAN_REPORT_FORMAT_SPEC.md)

All output is JSON:
```json
{
  "status": "success",
  "result": { ... },
  "metadata": { ... }
}
```

### Exit Code Requirements

| Requirement | Description |
|-------------|-------------|
| Meaningful codes | Use canonical exit codes |
| Non-zero on failure | Any failure returns non-zero |
| Specific codes | Use appropriate code for error type |

### Performance Profile

| Metric | Budget |
|--------|--------|
| Total execution | Depends on commands |
| Memory | < 10MB |
| Output | JSON only |

---

## Mode 5: Profile

### Trigger

| Condition | Description |
|-----------|-------------|
| `--profile` | `leviathan --profile -f script.lv` |
| `--profile-out <file>` | Output profile to file |

### Characteristics

| Characteristic | Value |
|----------------|-------|
| Input | Script or command |
| Output | Result + profile data |
| State | Not persisted |
| Hints | Disabled |
| History | Disabled |
| Exit | After profile complete |

### Execution Model

```
1. Start profiler
2. Execute commands
3. Collect metrics:
   - CPU time
   - Memory allocations
   - I/O operations
   - Command durations
4. Stop profiler
5. Output profile data
6. Exit
```

### Profile Data

| Metric | Description |
|--------|-------------|
| Total time | Wall-clock time |
| CPU time | User + system CPU |
| Memory peak | Maximum RSS |
| Allocations | Total allocations |
| Command times | Per-command duration |

### Output Format

```json
{
  "profile": {
    "total_time_ms": 150.5,
    "cpu_time_ms": 120.3,
    "memory_peak_kb": 8192,
    "allocations": 15000,
    "commands": [
      {"command": "-var.seed.get", "duration_ms": 0.5},
      {"command": "-contracts.verify", "duration_ms": 12.5}
    ]
  }
}
```

---

## Mode 6: Daemon (Future)

### Trigger

| Condition | Description |
|-----------|-------------|
| `--daemon` | `leviathan-daemon --start` |
| Systemd | System service |

### Characteristics

| Characteristic | Value |
|----------------|-------|
| Input | IPC (socket, pipe) |
| Output | To connected clients |
| State | Persistent |
| Hints | N/A |
| History | N/A |
| Exit | On signal or command |

### Execution Model

```
1. Start daemon process
2. Create IPC endpoint
3. Wait for connections
4. For each connection:
   a. Accept connection
   b. Handle requests
   c. Send responses
5. On shutdown signal:
   a. Stop accepting connections
   b. Complete pending requests
   c. Exit
```

### State Management

| State | Lifetime | Storage |
|-------|----------|---------|
| Variables | Process lifetime | Memory + disk |
| App state | Process lifetime | Memory + disk |
| Connections | Connection lifetime | Memory |

---

## Mode Transitions

### Transition Rules

| From | To | Trigger |
|------|-----|---------|
| Interactive | Exit | `exit` command, Ctrl+D |
| Batch | Exit | Script complete, error |
| Command | Exit | Command complete |
| CI | Exit | Commands complete |
| Profile | Exit | Profile complete |
| Daemon | Exit | Shutdown signal |

### No Dynamic Transitions

| Rule | Description |
|------|-------------|
| Mode is fixed | Mode determined at startup |
| No mode switching | Cannot switch from interactive to batch |
| No mode nesting | Cannot run batch within interactive |

---

## Mode Comparison

| Characteristic | Interactive | Batch | Command | CI |
|----------------|-------------|-------|---------|-----|
| Input | REPL | Script | Single | Script |
| Output | Human | Human | Result | JSON |
| State | Session | Script | Transient | Transient |
| Hints | Yes | No | No | No |
| History | Yes | No | No | No |
| Exit | Explicit | Complete | Complete | Complete |

---

## Forbidden Patterns

### Pattern 1: Mode Assumption

**Definition:** Code assumes specific mode without checking.

**Example:**
```
fn execute() {
    // Assumes interactive mode
    println!("Enter value: ");
    let input = read_line();
}
```

**Forbidden Reason:** Fails in batch/command mode.

**Alternative:** Check mode and handle appropriately.

---

### Pattern 2: State Leakage Between Modes

**Definition:** State persists across mode invocations.

**Example:**
```bash
# First invocation
leviathan -c "-var.seed.set.42"

# Second invocation
leviathan -c "-var.seed.get"
# Expects: 42 (but state not persisted)
```

**Forbidden Reason:** Command mode is stateless.

**Alternative:** Use storage app for persistence.

---

### Pattern 3: Interactive Features in CI

**Definition:** Interactive features active in CI mode.

**Example:**
```
// In CI mode
if should_prompt() {
    prompt_user();  // Wrong!
}
```

**Forbidden Reason:** CI cannot handle prompts.

**Alternative:** Check mode, skip prompts in CI.

---

### Pattern 4: Unbounded Execution in Batch

**Definition:** Batch script runs indefinitely.

**Example:**
```bash
# script.lv
-loop.run.forever  # Infinite loop
```

**Forbidden Reason:** Batch should complete.

**Alternative:** Add timeout or iteration limit.

---

## Pass/Fail Interpretation

### Mode Compliance Test

| Test | Pass | Fail |
|------|------|------|
| Mode trigger | Correct mode activated | Wrong mode |
| Mode behavior | Follows specification | Deviation |
| State management | Correct for mode | Incorrect persistence |
| Exit codes | Meaningful for mode | Missing or wrong |
| Output format | Correct for mode | Wrong format |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Mode Definitions | 35% | 6 modes defined |
| Interactive Mode | 35% | Full specification |
| Batch Mode | 35% | Full specification |
| Command Mode | 35% | Full specification |
| CI Mode | 35% | Full specification |
| Profile Mode | 30% | Specification defined |
| Daemon Mode | 20% | Future mode outlined |
| Mode Transitions | 30% | Rules defined |
| Forbidden Patterns | 30% | 4 patterns |
| Pass/Fail | 25% | Compliance tests |

**Overall: 31%** — Runtime modes specification complete
