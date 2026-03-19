# LEVIATHAN_BINARY_RUNTIME_MODEL

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Canonical Reference

This document provides binary and runtime overview. For canonical specifications, see:

- **[LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)** — Canonical source for layer responsibilities
- **[LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)** — Canonical source for state ownership
- **[LEVIATHAN_COMMAND_DISPATCH_SPEC.md](LEVIATHAN_COMMAND_DISPATCH_SPEC.md)** — Canonical source for command dispatch
- **[LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)** — Canonical source for startup phases and memory budgets

---

## BINARY COMPONENTS

### Primary Binary: `leviathan-cli`

**Purpose:** Main entry point for all Leviathan operations

**Build Target:** `src/bin/leviathan.rs`

**Linkage:** Static linking of all internal crates

**Modes:**
```
leviathan                    → Interactive shell
leviathan -c "command"       → Single command
leviathan -f script.lv       → Batch script
leviathan --help             → Help
leviathan --version          → Version info
```

**Startup Sequence:**
```
1. Parse CLI arguments
2. Initialize logging system
3. Load global configuration
4. Initialize protocol registry
5. Load adapters (if configured)
6. Initialize shell engine
7. Enter mode (interactive / batch / command)
```

**Shutdown Sequence:**
```
1. Flush pending operations
2. Save state (if configured)
3. Shutdown adapters
4. Release resources
5. Exit with appropriate code
```

---

### Secondary Binary: `leviathan-daemon` (Future)

**Purpose:** Background service for long-running operations

**Build Target:** `src/bin/leviathan-daemon.rs`

**Modes:**
```
leviathan-daemon --start     → Start daemon
leviathan-daemon --stop      → Stop daemon
leviathan-daemon --status    → Check status
```

**Communication:** Unix socket / Named pipe

---

### Tool Binaries

| Binary | Purpose | Status |
|--------|---------|--------|
| `leviathan-bench` | Standalone benchmark runner | Future |
| `leviathan-trace-analyzer` | Trace file analysis | Future |
| `leviathan-config-check` | Config validation | Future |

---

## PROCESS MODEL

### Primary Model: Single Process

**Architecture:**
```
┌─────────────────────────────────────────────────────────┐
│                    SINGLE PROCESS                        │
│  ┌─────────────────────────────────────────────────┐    │
│  │                  MAIN THREAD                      │    │
│  │  - Input handling                                │    │
│  │  - Command parsing                               │    │
│  │  - Command execution                             │    │
│  │  - Output rendering                              │    │
│  └─────────────────────────────────────────────────┘    │
│                                                          │
│  ┌─────────────────────────────────────────────────┐    │
│  │                THREAD POOL (optional)            │    │
│  │  - Parallel hint generation                      │    │
│  │  - Background tasks                              │    │
│  │  - Async operations                              │    │
│  └─────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────┘
```

**Rationale:**
- Minimal IPC overhead
- Simple state management
- Low latency for interactive mode
- Predictable memory usage

**Thread Count:**
- Minimum: 1 (main thread only)
- Default: 1 + N (N = available parallelism for thread pool)
- Maximum: Configurable, default 4

---

### Alternative Model: Multi-Process (Future)

**Architecture:**
```
┌──────────────────┐     IPC      ┌──────────────────┐
│   CLI PROCESS    │◄────────────►│  DAEMON PROCESS  │
│  - Input         │              │  - Execution     │
│  - Output        │              │  - State         │
└──────────────────┘              └──────────────────┘
```

**Use Cases:**
- Remote execution
- Multiple clients
- Persistent state

**IPC Mechanisms:**
- Unix domain sockets (Unix)
- Named pipes (Windows)
- TCP loopback (cross-platform)

---

## RUNTIME MODES

### MODE 1: Interactive

**Trigger:** No arguments or `-i` flag

**Characteristics:**
- REPL-style interaction
- Persistent state between commands
- Hint system active
- History navigation enabled
- Real-time output

**Execution Model:**
```
Loop:
  1. Read input
  2. Generate hints (if space pressed)
  3. Parse command
  4. Execute command
  5. Display result
  6. Update history
```

**State Management:**
- Variables: In-memory map
- Tasks: In-memory queue
- History: In-memory list + optional file

---

### MODE 2: Batch

**Trigger:** `-f <file>` or piped input

**Characteristics:**
- No interactivity
- No hint system
- State persists across commands
- Exit on completion or error

**Execution Model:**
```
For each line in file:
  1. Parse command
  2. Execute command
  3. Log result
  4. Continue on error (if configured)
```

**Error Handling:**
- Default: Stop on first error
- `--continue-on-error`: Continue execution
- Exit code: Number of failed commands

---

### MODE 3: Single Command

**Trigger:** `-c "<command>"`

**Characteristics:**
- Execute one command
- Exit immediately
- No state persistence
- Minimal overhead

**Execution Model:**
```
1. Parse command
2. Execute command
3. Print result
4. Exit
```

**Use Cases:**
- CI/CD pipelines
- Scripting
- Quick operations

---

### MODE 4: CI/CD

**Trigger:** `--ci` flag

**Characteristics:**
- Machine-readable output (JSON)
- No colors
- Verbose logging
- Exit codes meaningful

**Execution Model:**
```
Same as batch, with:
  - JSON output format
  - Structured logging
  - Detailed error messages
```

---

### MODE 5: Profiling

**Trigger:** `--profile` flag

**Characteristics:**
- Enable performance counters
- Record allocation stats
- Trace all operations
- Output profile data

**Execution Model:**
```
1. Start profiler
2. Execute commands
3. Stop profiler
4. Output profile data
```

---

## FEATURE FLAGS

### Build-Time Features

| Feature | Description | Default |
|---------|-------------|---------|
| `default` | Standard build | Yes |
| `full` | All features | No |
| `minimal` | Core only | No |
| `trace` | Tracing support | No |
| `bench` | Benchmarking support | No |
| `engine-engene` | ENGENE adapter | No |
| `daemon` | Daemon mode | No |

### Feature Dependencies

```toml
[features]
default = ["shell", "hints", "storage"]
full = ["default", "trace", "bench", "daemon"]
minimal = []
trace = ["tracing"]
bench = ["criterion"]
engine-engene = ["leviathan-engene-adapter"]
daemon = ["tokio"]
```

---

## LINKING MODEL

### Static Linking (Default)

**All internal crates:** Statically linked

**Rationale:**
- Single binary distribution
- No DLL hell
- Predictable behavior
- Simpler deployment

**Binary Size:**
- Debug: ~50-100 MB
- Release (stripped): ~5-15 MB
- Release (LTO + strip): ~3-8 MB

---

### Dynamic Linking (Optional)

**Use Cases:**
- Custom adapters
- Plugin system (future)
- Reduced binary size for multiple tools

**ABI Stability:**
- Protocol layer defines stable ABI
- Adapter interface is versioned
- Breaking changes require major version bump

---

## STARTUP PATH (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

### Canonical Startup Phases

| Phase | Name | Timing | Description |
|-------|------|--------|-------------|
| 0 | Process Load | 0-1ms | OS loads binary, entry point |
| 1 | Argument Decode | 1-5ms | Parse argv, determine mode |
| 2 | Core Init | 5-50ms | Protocol registry, type system, symbol table |
| 3 | Shell Init | 50-100ms | Parser, tokenizer, hints (lazy) |
| 4 | Ready | 100-150ms | Prompt displayed, waiting for input |

**Total boot time budget: < 150ms to Ready state.**

---

### Phase 0: Process Load (0-1ms)

```
- OS loads binary
- Entry point (main) called
- Signal handlers registered
- Panic hook registered
```

---

### Phase 1: Argument Decode (1-5ms)

```
- Parse argv
- Determine mode (interactive/batch/command)
- Set log level
```

---

### Phase 2: Core Init (5-50ms)

```
- Create error types
- Create protocol registry (empty)
- Create type registry (built-ins only)
- Create symbol table (empty)
- Initialize memory pools
- Load configuration
```

---

### Phase 3: Shell Init (50-100ms)

```
- Create parser
- Create tokenizer
- Create hint system (lazy)
- Load history (optional)
- Register app routes
```

---

### Phase 4: Ready (100-150ms)

```
- Enter mode
- Display prompt (interactive)
- Wait for input
```

---

## SHUTDOWN PATH

### Phase 1: Stop Accepting Input (0-5ms)

```
1. Set shutdown flag
2. Stop input handler
3. Wait for current command
```

### Phase 2: Flush Operations (5-50ms)

```
1. Complete pending tasks
2. Flush buffers
3. Save state
```

### Phase 3: Shutdown Components (50-100ms)

```
1. Shutdown scheduler
2. Shutdown storage
3. Shutdown adapters
```

### Phase 4: Cleanup (100-150ms)

```
1. Free resources
2. Close files
3. Close connections
```

### Phase 5: Exit (150-200ms total)

```
Exit with appropriate code:
  0 = Success
  1 = Error
  2 = Invalid arguments
  3 = Configuration error
  4 = Runtime error
  5 = Adapter error
```

---

## PLUGIN MODEL (Future)

### Plugin Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    HOST PROCESS                          │
│  ┌─────────────────────────────────────────────────┐    │
│  │              PLUGIN LOADER                       │    │
│  │  - Load plugin library                          │    │
│  │  - Verify ABI version                           │    │
│  │  - Register plugin                              │    │
│  └─────────────────────────────────────────────────┘    │
│                         │                                │
│                         ▼                                │
│  ┌─────────────────────────────────────────────────┐    │
│  │              PLUGIN INTERFACE                    │    │
│  │  - PluginInfo                                   │    │
│  │  - PluginInit                                   │    │
│  │  - PluginShutdown                               │    │
│  │  - HintProvider (optional)                      │    │
│  │  - AppContract (optional)                       │    │
│  └─────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────┐
│                    PLUGIN SO                             │
│  - Implements plugin interface                          │
│  - Own plugin state                                     │
│  - Own dependencies                                     │
└─────────────────────────────────────────────────────────┘
```

### Plugin Safety

- Plugins run in same process (trust required)
- Plugins must not panic
- Plugins must handle errors gracefully
- Plugins have limited API surface

### Plugin ABI

```rust
/// Plugin ABI version
pub const PLUGIN_ABI_VERSION: u32 = 1;

/// Plugin information
#[repr(C)]
pub struct PluginInfo {
    pub name: *const c_char,
    pub version: *const c_char,
    pub abi_version: u32,
}

/// Plugin entry points
#[repr(C)]
pub struct PluginEntry {
    pub info: extern "C" fn() -> PluginInfo,
    pub init: extern "C" fn() -> i32,
    pub shutdown: extern "C" fn() -> i32,
}
```

---

## MEMORY MODEL

**Canonical Source:** [LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)

### Process Memory Layout

```
┌─────────────────────────────────────────────────────────┐
│                    PROCESS MEMORY                        │
├─────────────────────────────────────────────────────────┤
│  Code Segment (read-only)                               │
│  - Executable code                                      │
│  - Constants                                            │
├─────────────────────────────────────────────────────────┤
│  Data Segment (read-write)                              │
│  - Static variables                                     │
│  - Global state                                         │
├─────────────────────────────────────────────────────────┤
│  Heap                                                   │
│  - Dynamic allocations                                  │
│  - Memory pools                                         │
│  - Arena allocators                                     │
├─────────────────────────────────────────────────────────┤
│  Stack                                                  │
│  - Call frames                                          │
│  - Local variables                                      │
└─────────────────────────────────────────────────────────┘
```

### Heap Organization

```
┌─────────────────────────────────────────────────────────┐
│                    HEAP                                  │
├─────────────────────────────────────────────────────────┤
│  DEFAULT ALLOCATOR (System)                             │
│  - General purpose allocations                          │
│  - Large allocations (> 64KB)                           │
├─────────────────────────────────────────────────────────┤
│  ARENA ALLOCATOR                                        │
│  - Command parsing                                      │
│  - AST nodes                                            │
│  - Temporary strings                                    │
├─────────────────────────────────────────────────────────┤
│  POOL ALLOCATOR                                         │
│  - Fixed-size objects                                   │
│  - Hints                                                │
│  - Commands                                             │
├─────────────────────────────────────────────────────────┤
│  STORAGE ALLOCATOR                                      │
│  - Key-value data                                       │
│  - Variable storage                                     │
└─────────────────────────────────────────────────────────┘
```

### Memory Budget (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

| Region | Budget | Usage |
|--------|--------|-------|
| Code | ~5 MB | Executable |
| Data | ~1 MB | Static data |
| Heap | < 10 MB | Runtime data |
| Stack | ~1 MB | Call frames |
| **Maximum** | **< 20 MB** | **Hard limit** |

**Budgets by Scenario:**
- Idle: < 5MB
- Normal: < 10MB
- Heavy: < 15MB
- Maximum: < 20MB

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Binary Components | 20% | Primary and tools defined |
| Process Model | 20% | Single/multi-process |
| Runtime Modes | 25% | All modes defined |
| Feature Flags | 20% | Features listed |
| Linking Model | 15% | Static default |
| Startup/Shutdown | 25% | Phases defined |
| Plugin Model | 15% | Architecture outlined |
| Memory Model | 20% | Layout defined |

**Overall: 20%** — Runtime model defined, details pending
