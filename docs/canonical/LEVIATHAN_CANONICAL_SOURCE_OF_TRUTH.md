# LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** All Contributors

---

## Purpose

This document is the single source of truth for Leviathan architecture decisions. All other documents must align with this document. Any conflict is resolved in favor of this document.

---

## CANONICAL STARTUP SEQUENCE

### Phase Names and Timing

| Phase | Name | Timing | Description |
|-------|------|--------|-------------|
| 0 | Process Load | 0-1ms | OS loads binary, entry point |
| 1 | Argument Decode | 1-5ms | Parse argv, determine mode |
| 2 | Core Init | 5-50ms | Protocol registry, type system, symbol table |
| 3 | Shell Init | 50-100ms | Parser, tokenizer, hints (lazy) |
| 4 | Ready | 100-150ms | Prompt displayed, waiting for input |

**Total boot time budget:< 150ms to Ready state.**

### Phase Details

**Phase 0: Process Load (0-1ms)**
```
- OS loads binary
- Entry point (main) called
- Signal handlers registered
- Panic hook registered
```

**Phase 1: Argument Decode (1-5ms)**
```
- Parse argv
- Determine mode (interactive/batch/command)
- Set log level
```

**Phase 2: Core Init (5-50ms)**
```
- Create error types
- Create protocol registry (empty)
- Create type registry (built-ins only)
- Create symbol table (empty)
```

**Phase 3: Shell Init (50-100ms)**
```
- Create parser
- Create tokenizer
- Create hint system (lazy)
- Load history (optional)
- Register app routes
```

**Phase 4: Ready (100-150ms)**
```
- Enter mode
- Display prompt (interactive)
- Wait for input
```

---

## CANONICAL MEMORY BUDGET

### Platform Memory Budgets

| Scenario | Budget | Notes |
|----------|--------|-------|
| Idle | < 5MB | Shell + hints + minimal state |
| Normal | < 10MB | Typical operation |
| Heavy | < 15MB | Tracing, benchmarking active |
| Maximum | < 20MB | Hard limit, fail beyond |

### Per-Component Memory Budgets

| Component | Budget | Notes |
|-----------|--------|-------|
| leviathan-core | 50KB | Platform metadata |
| leviathan-protocol | 0KB | Compile-time only |
| leviathan-config | 100KB | Config cache |
| leviathan-cli | 100KB | Argument parsing |
| leviathan-shell | 100KB | Parser state |
| leviathan-hints | 500KB | Hint cache |
| leviathan-router | 50KB | Routing table |
| leviathan-memory | 200KB | Allocation metadata |
| leviathan-init | 200KB | Initialization state |
| leviathan-contracts | 100KB | Contract cache |
| leviathan-schedule | 200KB | Task queue |
| leviathan-storage | 5MB | Buffer cache (bounded) |
| leviathan-trace | 10MB | Trace buffer (bounded) |
| leviathan-bench | 2MB | Benchmark data |
| leviathan-alloc | 100KB | Allocation stats |
| leviathan-laws | 100KB | Law registry |
| leviathan-determinism | 200KB | Determinism state |
| leviathan-bridge | 500KB | Bridge buffers |

### Memory Laws

1. **No unbounded allocations** — All collections have explicit limits
2. **No memory leaks** — Memory freed after command completion
3. **Bounded by budget** — Components fail explicitly when budget exceeded

---

## CANONICAL TOKEN SET

### 10 Canonical Tokens

| Token | Symbol | Example |
|-------|--------|---------|
| TRIGGER | `-` | `-var.seed.get` |
| IDENTIFIER | `[a-zA-Z_][a-zA-Z0-9_]*` | `var`, `seed`, `get` |
| DOT | `.` | Segment separator |
| INTEGER | `[0-9]+` | `42`, `123` |
| FLOAT | `[0-9]+\.[0-9]+` | `3.14`, `0.5` |
| STRING | `"[^"]*"` or `'[^']*'` | `"hello"`, `'world'` |
| BOOLEAN | `true` or `false` | `true`, `false` |
| PATH | `/[^ \t\n]+` | `/path/to/file` |
| SPACE | ` ` | Context trigger for hints |
| EOF | (end of input) | End marker |

### Token Grammar

```
Command     ::= Trigger Chain EOF
Trigger     ::= '-'
Chain       ::= Segment ('.' Segment)*
Segment     ::= Identifier | Value
Value       ::= Integer | Float | String | Boolean | Path
Identifier  ::= [a-zA-Z_][a-zA-Z0-9_]*
Integer     ::= [0-9]+
Float       ::= [0-9]+ '.' [0-9]+
String      ::= '"' [^"]* '"' | "'" [^']* "'"
Boolean     ::= 'true' | 'false'
Path        ::= '/' [^ \t\n]*
```

---

## CANONICAL HINT LATENCY BUDGET

### Hint Timing Budgets

| Metric | Target | Pass Ceiling | Violation |
|--------|--------|--------------|-----------|
| Context Analysis | 5ms | 10ms | > 10ms |
| Hint Generation | 10ms | 20ms | > 20ms |
| Popup Render | 5ms | 10ms | > 10ms |
| **Total** | **20ms** | **50ms** | **> 90ms** |

### Definitions

- **Target** — Performance goal, expected under normal conditions
- **Pass Ceiling** — Maximum acceptable latency in CI tests
- **Violation** — Latency that fails the test

### Measurement

- Measure from space trigger to popup display
- 1000 iterations, report P50, P95, P99
- CI fails if P95 > Pass Ceiling

---

## CANONICAL VERB NAMING

### Standard Verbs (7)

| Verb | Meaning | Example |
|------|---------|---------|
| `get` | Retrieve value | `-var.seed.get` |
| `set` | Assign value | `-var.seed.set.42` |
| `run` | Execute operation | `-bench.run.shell_parse` |
| `list` | Enumerate items | `-contracts.list` |
| `delete` | Remove item | `-storage.key.delete.foo` |
| `clear` | Remove all items | `-storage.clear` |
| `status` | Query state | `-trace.status` |

### Common Verbs (5)

| Verb | Meaning | Apps |
|------|---------|------|
| `start` | Begin operation | trace, schedule |
| `stop` | End operation | trace, schedule |
| `verify` | Check validity | contracts, laws, determinism |
| `export` | Output data | trace, bench, storage |
| `reset` | Return to default | var, storage, schedule |

### Shell Aliases (Not Verbs)

Shell aliases are shortcuts, not canonical verbs:

| Alias | Expands To | Notes |
|-------|------------|-------|
| `-v` | `-var` | Shorthand for variable namespace |
| `-t` | `-task` | Shorthand for task namespace |
| `-h` | `--help` | Help flag |
| `-V` | `--version` | Version flag |

**Aliases are UI conveniences, not part of canonical verb set.**

---

## CANONICAL APP LIST

### 10 Apps

| Index | Name | Namespace |
|-------|------|-----------|
| 1 | init | `init` |
| 2 | contracts | `contracts` |
| 3 | schedule | `schedule` |
| 4 | storage | `storage` |
| 5 | trace | `trace` |
| 6 | bench | `bench` |
| 7 | alloc | `alloc` |
| 8 | laws | `laws` |
| 9 | determinism | `determinism` |
| 10 | bridge | `bridge` |

**No new apps until v2.0.**

---

## CANONICAL LIFECYCLE MODEL

### App State Lifecycle

```
Registration → Initialization → Active → Shutdown → Cleanup
```

| State | Description |
|-------|-------------|
| Registration | App registers routes and hint providers |
| Initialization | App initializes internal state (lazy) |
| Active | App handles commands |
| Shutdown | App stops accepting commands |
| Cleanup | App releases resources |

### Command Execution Lifecycle

```
Invoke → Parse → Resolve → Execute → Report → Release
```

| Phase | Description |
|-------|-------------|
| Invoke | User executes command |
| Parse | Lexer and parser process input |
| Resolve | Resolver binds command to handler |
| Execute | Handler executes operation |
| Report | Result formatted and displayed |
| Release | Resources released |

---

## CANONICAL PERFORMANCE BUDGETS

### CPU Budgets

| Scenario | Budget |
|----------|--------|
| Idle (no interaction) | 0% |
| Light use (1 cmd/sec) |< 0.5% |
| Normal use (5 cmd/sec) | < 1% |
| Heavy use (20 cmd/sec) | < 2% |
| Stress (100 cmd/sec) | < 5% |

### Latency Budgets

| Operation | Target | Maximum |
|-----------|--------|---------|
| Parse command | 100μs | 500μs |
| Route command | 50μs | 200μs |
| Fast path execute | 1ms | 5ms |
| Normal execute | 10ms | 50ms |
| Slow execute | 100ms | 500ms |

---

## CANONICAL EXIT CODES

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 3 | Configuration error |
| 4 | Runtime error |
| 5 | Adapter error |
| 6 | Not found |
| 7 | Permission denied |
| 8 | Resource exhausted |
| 9 | Timeout |
| 10 | Cancelled |

---

## CONFLICT RESOLUTION

### Resolution Rule

When any document conflicts with this document:

1. **This document wins**
2. Other document must be updated
3. Update requires architecture review

### Conflict Categories

| Category | Resolution |
|----------|------------|
| Startup phases | Use canonical 5-phase model |
| Memory budgets | Use canonical budget table |
| Token set | Use canonical 10 tokens |
| Hint latency | Use canonical 20/50/90ms |
| Verb naming | Use canonical verbs, aliases separate |
| App list | Use canonical 10 apps |

---

## DOCUMENT HIERARCHY

### Level 1: Source of Truth

- `LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md` (this document)

### Level 2: Canonical Specifications

- `LEVIATHAN_VOCABULARY_FREEZE.md`
- `LEVIATHAN_IMPLEMENTATION_RED_LINES.md`
- `LEVIATHAN_CROSS_APP_LAWS.md`
- `LEVIATHAN_FIRST_PERF_VERIFICATION.md`

### Level 3: Architecture Documents

- `LEVIATHAN_00_VISION.md` through `LEVIATHAN_10_SECURITY_AND_SAFETY.md`
- `LEVIATHAN_ARCHITECTURE_DEEP.md`
- `LEVIATHAN_BINARY_RUNTIME_MODEL.md`
- `LEVIATHAN_DEPENDENCY_MODEL.md`

### Level 4: Detailed Specifications

- `docs/specs/*.md`
- `docs/apps/*.md`
- `docs/tests/*.md`

### Hierarchy Rule

**Level N documents must not conflict with Level N-1 documents.**

---

## VERSIONING

### Document Version

This document follows semantic versioning:

- **Major** — Breaking change to canonical values
- **Minor** — Addition of new canonical values
- **Patch** — Clarification, no value changes

### Current Version

**Version: 1.0.0**

### Change Log

| Version | Date | Change |
|---------|------|--------|
| 1.0.0 | 2024 | Initial canonical source of truth |

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Startup Sequence | 100% | 5 phases canonical |
| Memory Budget | 100% | Platform + components |
| Token Set | 100% | 10 tokens canonical |
| Hint Latency | 100% | 20/50/90ms canonical |
| Verb Naming | 100% | 7 standard + 5 common |
| App List | 100% | 10 apps canonical |
| Lifecycle Model | 100% | State + execution |
| Performance Budgets | 100% | CPU + latency |
| Exit Codes | 100% | 11 codes |
| Conflict Resolution | 100% | Rules defined |
| Document Hierarchy | 100% | 4 levels |

**Overall: 100%** — Source of truth established
