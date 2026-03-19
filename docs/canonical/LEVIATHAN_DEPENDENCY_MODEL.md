# LEVIATHAN_DEPENDENCY_MODEL

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## DEPENDENCY CATEGORIES

### Category 1: Foundation

**Purpose:** Core language and runtime support

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `std` | - | Rust standard library | Yes |
| `core` | - | Rust core library | Yes |
| `alloc` | - | Rust allocator interface | Yes |

---

### Category 2: Error Handling

**Purpose:** Structured error types and propagation

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `thiserror` | ^1.0 | Derive error types | Yes |
| `anyhow` | ^1.0 | Error context (optional) | No |

**Usage:**
- `thiserror`: All crates for error definitions
- `anyhow`: CLI binary only for error reporting

---

### Category 3: Parsing

**Purpose:** Command and config parsing

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `nom` | ^7.0 | Parser combinators | Yes |
| `combine` | ^4.0 | Alternative parser (optional) | No |
| `pest` | ^2.0 | PEG parser (optional) | No |

**Usage:**
- `nom`: Shell command parsing
- Alternative parsers for complex grammars

---

### Category 4: CLI

**Purpose:** Command-line argument parsing

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `clap` | ^4.0 | Argument parsing | Yes |

**Features:**
- `clap/derive`: Derive-based argument definition
- `clap/color`: Colored help output
- `clap/suggestions`: Command suggestions

---

### Category 5: Serialization

**Purpose:** Config and data serialization

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `serde` | ^1.0 | Serialization framework | Yes |
| `serde_json` | ^1.0 | JSON support | Yes |
| `toml` | ^0.8 | TOML support | Yes |

**Usage:**
- `serde`: All config structures
- `serde_json`: API responses, export formats
- `toml`: Configuration files

---

### Category 6: Concurrency

**Purpose:** Thread management and synchronization

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `parking_lot` | ^0.12 | Fast synchronization primitives | Yes |
| `crossbeam` | ^0.8 | Concurrent data structures | No |
| `tokio` | ^1.0 | Async runtime (optional) | No |

**Usage:**
- `parking_lot`: Mutex, RwLock, Condvar
- `crossbeam`: Channel, queue (if needed)
- `tokio`: Async mode, daemon (feature-gated)

---

### Category 7: Memory Management

**Purpose:** Custom allocators and memory tracking

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `jemalloc` | ^0.5 | Alternative allocator (optional) | No |
| `mimalloc` | ^0.1 | Alternative allocator (optional) | No |

**Usage:**
- Optional feature for better allocation performance
- Feature-gated, not default

---

### Category 8: Diagnostics

**Purpose:** Logging and tracing

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `log` | ^0.4 | Logging facade | Yes |
| `tracing` | ^0.1 | Structured tracing (optional) | No |
| `tracing-subscriber` | ^0.3 | Tracing subscriber (optional) | No |

**Usage:**
- `log`: All crates
- `tracing`: Feature-gated for detailed diagnostics

---

### Category 9: Terminal

**Purpose:** Terminal control and styling

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `crossterm` | ^0.27 | Terminal control | Yes |
| `termion` | ^3.0 | Alternative (optional) | No |

**Usage:**
- `crossterm`: Cross-platform terminal control
- Input handling, colors, cursor movement

---

### Category 10: Macros

**Purpose:** Procedural macro support

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `syn` | ^2.0 | Parsing Rust syntax | Yes |
| `quote` | ^1.0 | Code generation | Yes |
| `proc-macro2` | ^1.0 | Token stream handling | Yes |

**Usage:**
- `leviathan-macros` crate only
- Protocol derive macros
- Command registration macros

---

### Category 11: Testing

**Purpose:** Test framework and benchmarking

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `criterion` | ^0.5 | Benchmarking | No |
| `proptest` | ^1.0 | Property testing | No |
| `quickcheck` | ^1.0 | Property testing (alt) | No |

**Usage:**
- `criterion`: Performance benchmarks
- `proptest`: Property-based testing
- Dev-dependencies only

---

### Category 12: Time

**Purpose:** Time handling

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `chrono` | ^0.4 | Date and time | No |
| `time` | ^0.3 | Lightweight time | Yes |

**Usage:**
- `time`: Scheduling, timestamps
- Avoid `chrono` unless needed for compatibility

---

### Category 13: Collections

**Purpose:** Specialized data structures

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `indexmap` | ^2.0 | Ordered map | Yes |
| `hashbrown` | ^0.14 | Fast hashmap | No |
| `smallvec` | ^1.0 | Small vector optimization | Yes |

**Usage:**
- `indexmap`: Ordered config, hint registry
- `hashbrown`: Performance-critical maps
- `smallvec`: Small command vectors

---

### Category 14: FFI

**Purpose:** Foreign function interface

| Crate | Version | Purpose | Required |
|-------|---------|---------|----------|
| `libc` | ^0.2 | C library bindings | No |
| `nix` | ^0.27 | Unix APIs | No |
| `winapi` | ^0.3 | Windows APIs | No |

**Usage:**
- Platform-specific features only
- Feature-gated

---

## DEPENDENCY DIRECTION LAW

### Law: Dependencies Flow Downward

```
ALLOWED:
  App → Core
  App → Protocol
  Shell → Core
  Shell → Protocol
  Adapter → Engine-Binding
  Adapter → Protocol

FORBIDDEN:
  Core → App
  Core → Shell
  Core → Adapter
  Protocol → App
  Protocol → Shell
  Engine-Binding → Adapter
```

### Dependency Graph

```
                    ┌──────────┐
                    │  EXTERNAL │
                    │  ENGINE   │
                    └─────┬─────┘
                          │
                          ▼
                    ┌──────────┐
                    │  ADAPTER  │
                    └─────┬─────┘
                          │
                          ▼
┌─────────────────────────────────────────────────┐
│                    APPS                          │
│  init  contracts  schedule  storage  ...        │
└───────────────────────┬─────────────────────────┘
                        │
                        ▼
┌─────────────────────────────────────────────────┐
│                 RUNTIME                          │
│  shell  hints  router  memory  scheduler        │
└───────────────────────┬─────────────────────────┘
                        │
                        ▼
┌─────────────────────────────────────────────────┐
│                  PROTOCOL                        │
│  contracts  types  versioning                    │
└───────────────────────┬─────────────────────────┘
                        │
                        ▼
┌─────────────────────────────────────────────────┐
│                   CORE                           │
│  error  log  init  meta                          │
└─────────────────────────────────────────────────┘
```

---

## FORBIDDEN DEPENDENCIES

### Category: Heavy UI Frameworks

**Forbidden:**
- `winit`, `wgpu`, `gtk`, `qt`
- `iced`, `druid`, `egui`
- Any GUI framework

**Rationale:**
- Leviathan is terminal-first
- UI would violate lightweight principle
- Engine handles rendering

### Category: Heavy Runtimes

**Forbidden (by default):**
- `tokio` (unless feature-gated)
- `async-std` (unless feature-gated)
- `actix` (never)

**Rationale:**
- Async runtime is heavy dependency
- Only needed for daemon mode
- Feature-gate required

### Category: Scripting Languages

**Forbidden:**
- `lua`, `rhai`, `deno_core`
- Any embedded scripting runtime

**Rationale:**
- Leviathan IS the language layer
- No embedded scripting needed
- Would create circular abstraction

### Category: Database Systems

**Forbidden:**
- `sqlx`, `diesel`, `rusqlite`
- `sled`, `rocksdb`

**Rationale:**
- Storage is app-level concern
- Core must not depend on specific storage
- Apps can use these, not core

---

## ANTI-PATTERNS

### Anti-Pattern 1: Dependency Inversion Violation

```rust
// WRONG: Core depends on app
// In leviathan-core/Cargo.toml
[dependencies]
leviathan-storage = { path = "../apps/storage" }
```

**Why Wrong:**
- Violates dependency direction
- Creates circular dependency
- Couples core to app implementation

---

### Anti-Pattern 2: Transitive Heavy Dependency

```rust
// WRONG: Light crate pulls heavy dependency
// In leviathan-protocol/Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

**Why Wrong:**
- Protocol is foundational crate
- All crates would inherit tokio
- Violates minimal dependency principle

---

### Anti-Pattern 3: Feature Creep via Dependencies

```rust
// WRONG: Adding unnecessary dependencies
// In leviathan-core/Cargo.toml
[dependencies]
serde_json = "1"  // Only used in one function
chrono = "0.4"     // Only used for timestamp
regex = "1"        // Only used for validation
```

**Why Wrong:**
- Each dependency adds compile time
- Each dependency adds binary size
- Each dependency adds attack surface

---

### Anti-Pattern 4: Unpinned Versions

```rust
// WRONG: Unpinned versions in production
[dependencies]
some-crate = "*"  // Unbounded version
```

**Why Wrong:**
- Breaks reproducibility
- Security risk
- Breaks on major version bump

---

## VERSION PINNING POLICY

### Development

```toml
[dependencies]
clap = "4"  # Minor version flexibility
```

### Production

```toml
[dependencies]
clap = "4.4.0"  # Pinned minor
```

### Security-Critical

```toml
[dependencies]
openssl = "=0.10.57"  # Pinned exact
```

---

## DEPENDENCY AUDIT

### Regular Audits

**Frequency:** Weekly in CI

**Tool:** `cargo audit`

**Checks:**
- Known vulnerabilities (CVEs)
- Unmaintained crates
- Yanked versions

### Audit Pipeline

```yaml
audit:
  script:
    - cargo audit
  allow_failure: false
```

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Categories | 25% | All categories defined |
| Direction Law | 20% | Rules defined |
| Forbidden | 20% | Categories listed |
| Anti-Patterns | 20% | Examples given |
| Version Policy | 15% | Policy defined |

**Overall: 20%** — Dependency model defined
