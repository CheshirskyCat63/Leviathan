# LEVIATHAN_MINIMAL_BOOTSTRAP_PATH

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Implementation Leads

---

## Purpose

Define the absolute minimal path from empty state to first healthy state. This document describes what must exist, what must happen, and what cannot be skipped.

---

## DAY ZERO REQUIRED FILES

### Absolute Minimum

Before any implementation begins, these files must exist:

```
leviathan/
├── Cargo.toml              # Workspace definition
├── README.md               # Project overview
├── .gitignore              # VCS ignore rules
└── docs/
    └── canonical/
        ├── LEVIATHAN_00_VISION.md
        ├── LEVIATHAN_01_STEEL_LAWS.md
        └── LEVIATHAN_02_PLATFORM_MAP.md
```

### Why These Files

| File | Why Required |
|------|--------------|
| Cargo.toml | Defines workspace structure, cannot build without it |
| README.md | Documents what the project is, required for any repo |
| .gitignore | Prevents pollution of repo with generated files |
| VISION.md | Defines direction, cannot implement without knowing why |
| STEEL_LAWS.md | Defines rules, cannot implement without knowing constraints |
| PLATFORM_MAP.md | Defines structure, cannot implement without knowing what |

### Without These Files

If any of these files do not exist:
- **Cannot build** — Cargo.toml missing
- **Cannot understand** — README.md missing
- **Cannot maintain** — .gitignore missing
- **Cannot design** — Canonical docs missing

**Status:** Implementation cannot begin.

---

## MINIMAL CONFIG

### Zero Configuration Mode

Leviathan must operate with **zero configuration files**.

**Default Behavior:**
- All defaults compiled into binary
- No configuration file required
- No environment variables required
- No external resources required

### Configuration Hierarchy

If configuration exists, it is loaded in this order:

```
1. Command-line arguments    (highest priority)
2. Environment variables     (LEVIATHAN_*)
3. Project config           (.leviathan/config.toml)
4. User config              (~/.leviathan/config.toml)
5. Compiled defaults        (lowest priority)
```

### Minimal Config File

If user wants to configure, minimum valid config:

```toml
[leviathan]
version = "0.1.0"
```

**Nothing else required.**

### Configuration Loading Rules

1. **Lazy loading** — Config loaded on first access
2. **Fail-safe defaults** — Missing config uses compiled defaults
3. **No validation errors** — Invalid config logged, defaults used
4. **No required fields** — All fields have defaults

---

## MINIMAL DIRECTORY STATE

### At First Run

Before first run, directory state is:

```
project/
└── (empty or does not exist)
```

**No files required.**
**No directories required.**

### After First Command

After first command that creates state:

```
project/
└── .leviathan/
    └── config.toml    (if user ran init)
```

### After First Session

After interactive session with commands:

```
project/
└── .leviathan/
    ├── config.toml    (if created)
    └── history.log    (if history enabled)
```

### Directory Creation Rules

1. **Created on demand** — Directories created when needed
2. **Never pre-created** — No empty directory structure
3. **Graceful failure** — If cannot create, log and continue
4. **No required directories** — System works without any directories

---

## MINIMAL SHELL ENTRY

### Entry Point

The shell entry point is the binary executable:

```
leviathan [options] [command]
```

### Entry Modes

| Mode | Trigger | Behavior |
|------|---------|----------|
| Interactive | No arguments | Enter REPL |
| Command | `-c "..."` | Execute once, exit |
| Batch | `-f file` | Execute file, exit |
| Help | `--help` | Print help, exit |
| Version | `--version` | Print version, exit |

### Minimal Entry Sequence

```
1. Binary loaded by OS
2. main() called
3. Arguments parsed
4. Mode determined
5. Core initialized
6. Shell initialized
7. Mode entered
```

### Entry Without Arguments

When no arguments provided:

```
1. Interactive mode assumed
2. REPL loop entered
3. Prompt displayed
4. Waiting for input
```

**This is the minimal entry state.**

---

## MINIMAL RESOLVER AVAILABILITY

### Resolver State at Boot

At boot, resolver has:

- **Empty symbol table** — No variables defined
- **Empty route table** — Routes registered but not resolved
- **Empty type registry** — Only built-in types
- **No loaded modules** — All modules lazy

### Resolver Initialization

Resolver initializes on first use:

```
First command → Resolver needed → Resolver initialized
```

**Not before.**

### Minimal Resolver State

After first command:

```
Symbol Table:
  (empty)

Route Table:
  var.* → var_handler
  task.* → task_handler
  ...

Type Registry:
  Integer → built-in
  String → built-in
  Boolean → built-in
  ...
```

### Resolver Readiness

Resolver is ready when:

1. Route table has at least one route
2. Type registry has built-in types
3. Symbol table is created (can be empty)

**Minimum:** 1 route, 3 built-in types, empty symbol table.

---

## MINIMAL VARIABLE FLOW

### Variable Flow Definition

The variable flow is the path from user input to variable storage:

```
Input → Parse → Resolve → Execute → Store → Report
```

### Minimal Variable Command

The minimal variable command:

```
-var.seed.get
```

### Variable Flow Steps

```
Step 1: Input
  User types: -var.seed.get
  Shell receives: "-var.seed.get"

Step 2: Parse
  Lexer: ['-', 'var', '.', 'seed', '.', 'get']
  Tokens: [Trigger, Identifier("var"), Dot, Identifier("seed"), Dot, Identifier("get")]
  AST: Command { app: "var", object: "seed", action: "get" }

Step 3: Resolve
  Lookup: "var" → app registered
  Lookup: "var.seed" → object exists
  Lookup: "var.seed.get" → route exists
  Bind: route → handler

Step 4: Execute
  Handler called
  Seed value retrieved
  Result: 0 (default)

Step 5: Store
  No state change (get operation)
  Execution logged (optional)

Step 6: Report
  Output: "0"
  Exit code: 0
```

### Variable Flow Requirements

For variable flow to work:

1. **Parser** must recognize `-var.seed.get`
2. **Resolver** must find `var.seed.get` route
3. **Handler** must exist for var app
4. **Storage** must have default seed value
5. **Reporter** must format output

### Variable Flow Failure Points

| Step | Failure | Symptom |
|------|---------|---------|
| Input | No input | Shell waiting |
| Parse | Invalid syntax | Parse error |
| Resolve | Route not found | Unknown command error |
| Execute | Handler fails | Execution error |
| Store | Storage unavailable | State error |
| Report | Output fails | Silent failure |

---

## MINIMAL SMOKE FLOW

### Smoke Flow Definition

The smoke flow is the shortest verifiable path that proves the system works.

### Minimal Smoke Sequence

```
1. Start shell
   leviathan
   Expected: Prompt appears in < 200ms

2. Execute minimal command
   -var.seed.get
   Expected: "0" returned in < 5ms

3. Modify state
   -var.seed.set.42
   Expected: "OK" returned in < 5ms

4. Verify modification
   -var.seed.get
   Expected: "42" returned in < 5ms

5. Exit shell
   exit
   Expected: Process terminates in < 50ms
```

### Smoke Flow Metrics

| Metric | Threshold | Measurement |
|--------|-----------|-------------|
| Start time | < 200ms | Time to prompt |
| Command latency | < 5ms | Time to output |
| State modification | < 5ms | Time to completion |
| State verification | < 5ms | Time to output |
| Exit time | < 50ms | Time to termination |

### Smoke Flow Success Criteria

Smoke flow succeeds when:

1. Shell starts without error
2. Commands execute without error
3. State changes persist
4. Output is correct
5. Shell exits cleanly

**Any failure = system not functional.**

---

## FIRST HEALTHY STATE

### Definition

First healthy state is achieved when:

1. Shell has started successfully
2. At least one command has executed successfully
3. No errors have occurred
4. Memory usage is within budget
5. CPU usage is at idle

### Healthy State Indicators

| Indicator | Expected Value | Verification |
|-----------|----------------|--------------|
| Process running | Yes | `ps aux | grep leviathan` |
| Shell responsive | Yes | Prompt displayed |
| Memory usage | < 10MB | `ps -o rss` |
| CPU usage | 0% | `top` or `ps` |
| File descriptors | < 10 | `lsof -p` |
| Threads | 1 | `ps -o nlwp` |
| Network connections | 0 | `netstat` or `ss` |

### Healthy State Timeline

```
T+0ms:     Process started
T+100ms:   Core initialized
T+150ms:   Shell initialized
T+200ms:   Prompt displayed (healthy state achieved)
T+205ms:   First command executed
T+210ms:   Result displayed
T+250ms:   Exit
```

**Total time to healthy state: < 200ms**

### Healthy State Verification Commands

```bash
# Verify healthy state
leviathan -c "-var.seed.get"
# Expected: Output "0", exit 0

# Verify state modification
leviathan -c "-var.seed.set.42"
# Expected: Output "OK", exit 0

# Verify state persistence
leviathan -c "-var.seed.get"
# Expected: Output "42", exit 0
```

---

## FIRST INVALID STATE

### Definition

First invalid state occurs when:

1. Shell fails to start
2. Commands fail to execute
3. Errors occur
4. Memory budget exceeded
5. CPU usage at idle > 0%

### Invalid State Indicators

| Indicator | Invalid Value | Meaning |
|-----------|---------------|---------|
| Process | Not running | Crash or failed start |
| Shell | Not responsive | Hang or deadlock |
| Memory | > 20MB | Memory leak or bloat |
| CPU at idle | > 1% | Background work |
| Errors | > 0 | Functional failure |

### Invalid State Examples

**Example 1: Startup Failure**
```
$ leviathan
Error: Failed to initialize core
Exit code: 1
```
**Status:** Invalid. Core initialization failed.

**Example 2: Command Failure**
```
$ leviathan
leviathan> -var.seed.get
Error: Unknown command
leviathan>
```
**Status:** Invalid. Route not registered.

**Example 3: Memory Exceeded**
```
$ leviathan
leviathan> -var.seed.get
0
leviathan> (memory usage: 50MB)
```
**Status:** Invalid. Memory budget exceeded.

### Invalid State Recovery

| Invalid State | Recovery |
|---------------|----------|
| Startup failure | Fix error, restart |
| Command failure | Fix route registration |
| Memory exceeded | Fix leak, restart |
| CPU at idle | Stop background work |

---

## BOOTSTRAP FAILURE MODES

### Mode 1: Binary Load Failure

**Symptoms:**
- Binary not found
- Permission denied
- Missing library

**Detection:**
- OS error on exec

**Recovery:**
- Check binary exists
- Check permissions
- Check dependencies

**Prevention:**
- Static linking
- Single binary distribution

---

### Mode 2: Argument Parse Failure

**Symptoms:**
- Unknown option
- Invalid argument
- Missing required argument

**Detection:**
- During argument parsing

**Recovery:**
- Print usage
- Exit with code 2

**Prevention:**
- Clear argument validation
- Helpful error messages

---

### Mode 3: Core Init Failure

**Symptoms:**
- Protocol registry fails
- Type registry fails
- Memory allocation fails

**Detection:**
- During core initialization

**Recovery:**
- Log error
- Exit with code 3

**Prevention:**
- Minimal core initialization
- No external dependencies in core

---

### Mode 4: Shell Init Failure

**Symptoms:**
- Terminal setup fails
- History load fails
- Parser init fails

**Detection:**
- During shell initialization

**Recovery:**
- Log error
- Fall back to basic mode
- Or exit with code 4

**Prevention:**
- Graceful degradation
- Terminal independence

---

### Mode 5: Route Registration Failure

**Symptoms:**
- No routes registered
- Route conflict
- Handler missing

**Detection:**
- After app registration

**Recovery:**
- Log warning
- Continue with partial functionality
- Or exit with code 5

**Prevention:**
- Mandatory route registration
- Conflict detection at build time

---

### Mode 6: Memory Exhaustion

**Symptoms:**
- Allocation fails
- OOM killer triggered
- System unresponsive

**Detection:**
- During any allocation

**Recovery:**
- Log error
- Release non-essential memory
- Exit gracefully

**Prevention:**
- Memory budgets
- Early allocation
- Graceful degradation

---

### Mode 7: First Command Failure

**Symptoms:**
- Command not found
- Parse error
- Execution error

**Detection:**
- During first command execution

**Recovery:**
- Print error
- Return to prompt
- Log for debugging

**Prevention:**
- Comprehensive command registration
- Input validation
- Error handling

---

## BOOTSTRAP SEQUENCE (Canonical)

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
OS loads binary
  ↓
Entry point (main)
  ↓
Signal handlers registered
  ↓
Panic hook registered
```

**State:** Process exists, no Leviathan code running yet.

---

### Phase 1: Argument Decode (1-5ms)

```
Parse argv
  ↓
Determine mode
  ↓
Set log level
```

**State:** Arguments parsed, mode known.

---

### Phase 2: Core Init (5-50ms)

```
Create error types
  ↓
Create protocol registry (empty)
  ↓
Create type registry (built-ins only)
  ↓
Create symbol table (empty)
  ↓
Initialize memory pools
  ↓
Load configuration
```

**State:** Core structures exist, ready for shell.

---

### Phase 3: Shell Init (50-100ms)

```
Create parser
  ↓
Create tokenizer
  ↓
Create hint system (lazy)
  ↓
Load history (optional)
  ↓
Register app routes
```

**State:** Shell structures exist, ready for input.

---

### Phase 4: Ready (100-150ms)

```
Enter mode
  ↓
Display prompt (interactive)
  ↓
Wait for input
```

**State:** Healthy state achieved.

---

## MINIMAL IMPLEMENTATION PREREQUISITES

### Before Any Code

1. **Documentation exists**
   - Vision defined
   - Laws defined
   - Platform map defined

2. **Structure exists**
   - Workspace Cargo.toml
   - Directory structure
   - .gitignore

3. **Tests defined**
   - Smoke tests defined
   - Success criteria defined
   - Failure modes defined

### Before First Feature

1. **Core can boot**
   - Process starts
   - Core initializes
   - Shell initializes

2. **Minimal command works**
   - Parse works
   - Resolve works
   - Execute works

3. **Tests pass**
   - Smoke test passes
   - Memory budget met
   - Performance budget met

### Before Adding Apps

1. **Shell is stable**
   - REPL works
   - Commands execute
   - Errors handled

2. **Variable flow works**
   - Get works
   - Set works
   - State persists

3. **Performance verified**
   - Boot time < 200ms
   - Command latency < 5ms
   - Memory < 10MB

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Day Zero Required Files | 25% | Files listed |
| Minimal Config | 25% | Hierarchy defined |
| Minimal Directory State | 25% | States defined |
| Minimal Shell Entry | 25% | Entry defined |
| Minimal Resolver Availability | 25% | State defined |
| Minimal Variable Flow | 30% | Steps detailed |
| Minimal Smoke Flow | 30% | Sequence detailed |
| First Healthy State | 30% | Criteria defined |
| First Invalid State | 25% | Examples given |
| Bootstrap Failure Modes | 30% | 7 modes detailed |
| Bootstrap Sequence | 30% | Phases detailed |
| Minimal Implementation Prerequisites | 25% | Checklist provided |

**Overall: 27%** — Bootstrap path fully defined
