# LEVIATHAN_01_STEEL_LAWS

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define immutable architectural laws that govern all Leviathan design decisions. These laws are non-negotiable and apply to every crate, app, and adapter.

---

## What This Document Must Contain

1. Complete law catalog with rationale
2. Law enforcement mechanisms
3. Violation consequences
4. Law evolution process
5. Examples of correct application

---

## Why This Document Exists

Without immutable laws, architecture drifts. Each new feature adds complexity, each optimization introduces coupling, each convenience creates hidden magic.

Steel Laws are the guardrails. They prevent entropy.

---

## Law Catalog

### LAW-01: Protocol First

**Statement:** Every interaction between components must be defined as a versioned protocol before implementation.

**Rationale:** Protocols are contracts. Contracts enable evolution without breaking consumers.

**Enforcement:**
- No PR merged without protocol definition
- Protocol version in every struct/trait
- Breaking changes require major version bump

**Violation Consequence:** PR rejected. Redesign required.

---

### LAW-02: Engine Adapter Boundary

**Statement:** Core crates must never reference engine-specific types. Engine integration happens exclusively through adapters.

**Rationale:** Core must remain portable. Engine coupling is localized.

**Enforcement:**
- `use engine_*` banned in `crates/`
- Engine types wrapped in adapter layer
- Adapter trait in `engine-binding` crate

**Violation Consequence:** Architecture violation. Immediate refactor.

---

### LAW-03: Every Policy Replaceable

**Statement:** No policy is hardcoded. Allocation strategy, scheduling algorithm, hint ranking — all replaceable via configuration or code.

**Rationale:** Policies depend on context. One-size-fits-all is an illusion.

**Enforcement:**
- Every policy behind trait or config
- Default policy documented
- Replacement path documented

**Violation Consequence:** Design review. Policy extraction required.

---

### LAW-04: Core Does Not Own World Truth

**Statement:** Core provides mechanisms, not world state. Apps and adapters own their truth. Core facilitates, does not dictate.

**Rationale:** Single source of truth creates bottlenecks and coupling.

**Enforcement:**
- No global state in core
- State passed explicitly
- Ownership clear in signatures

**Violation Consequence:** State ownership audit. Refactor required.

---

### LAW-05: No Hidden Runtime Magic

**Statement:** All runtime behavior must be explicit. No implicit callbacks, no hidden lifecycle hooks, no magic constructors.

**Rationale:** Hidden behavior is undebuggable behavior. User must always know what runs and when.

**Enforcement:**
- No `#[derive]` with hidden behavior
- No implicit trait implementations
- All hooks explicitly registered

**Violation Consequence:** Magic removal. Explicit API redesign.

---

### LAW-06: Versioned Contracts Only

**Statement:** All public APIs, protocols, and data structures must carry version information. Breaking changes require major version bump.

**Rationale:** Unversioned APIs break silently. Versioning enables safe evolution.

**Enforcement:**
- `version: SemanticVersion` in every public type
- Migration path documented
- Deprecation policy defined

**Violation Consequence:** API freeze until versioned.

---

### LAW-07: Unsafe Is Local, Auditable, Replaceable

**Statement:** `unsafe` code must be isolated, documented, auditable, and replaceable with safe alternatives.

**Rationale:** Unsafe is sometimes necessary but must be contained.

**Enforcement:**
- Every `unsafe` block has `// SAFETY:` comment
- Unsafe isolated in dedicated modules
- Safe wrapper provided

**Violation Consequence:** Unsafe audit. Justification required.

---

### LAW-08: Scale Before Canon

**Statement:** Performance and scalability are proven before something becomes canonical. No premature abstraction.

**Rationale:** Canonical APIs are hard to change. Prove value first.

**Enforcement:**
- Benchmark before stabilization
- Real-world use case documented
- Performance regression tests

**Violation Consequence:** Experimental status until proven.

---

### LAW-09: Unified CLI and Language Rhythm

**Statement:** All apps share the same command rhythm, syntax patterns, and interaction model. No app-specific syntax quirks.

**Rationale:** Cognitive load must not increase with app count.

**Enforcement:**
- Shell language spec compliance
- Unified hint protocol
- Consistent error formatting

**Violation Consequence:** UX audit. Alignment required.

---

### LAW-10: No Mandatory Fancy Symbols

**Statement:** Core syntax uses ASCII characters only. Unicode symbols are optional decorations, not requirements.

**Rationale:** Accessibility. Keyboard independence. Scriptability.

**Enforcement:**
- All commands typeable on standard keyboard
- Unicode is output-only, not input-required
- ASCII fallback always available

**Violation Consequence:** Syntax redesign.

---

### LAW-11: Minimal Keystrokes, Minimal Cognitive Load

**Statement:** Every character and concept must earn its place. Shorter is better. Simpler is better.

**Rationale:** User time is the scarcest resource.

**Enforcement:**
- Command length audit
- Alias system for common operations
- Abbreviation expansion

**Violation Consequence:** UX review. Simplification required.

---

### LAW-12: Shell and Hints Must Remain Lightweight

**Statement:** Shell and hint systems must maintain ≤ 1% overhead during active use. Idle overhead must be ~0%.

**Rationale:** Control plane must not impact runtime performance.

**Enforcement:**
- Continuous benchmarking
- Memory allocation audit
- CPU cycle budget

**Violation Consequence:** Performance fix before feature work.

---

## Law Enforcement

### Static Analysis

- Custom lints for law violations
- CI checks for unsafe audit
- Dependency boundary scanner

### Code Review

- Law compliance checklist
- Architecture sign-off for new crates
- Performance review for shell/hints

### Testing

- Performance regression tests
- Memory leak detection
- Overhead benchmarks

---

## Law Evolution

### Addition Process

1. Proposal in RFC format
2. Team review and vote
3. Trial period in experimental crates
4. Final adoption or rejection

### Modification Process

1. Modification proposal with rationale
2. Impact analysis on existing code
3. Migration plan
4. Team approval

### Removal Process

Laws are rarely removed. Removal requires:
1. Proven irrelevance or harm
2. Unanimous team approval
3. Migration documentation

---

## Examples of Correct Application

### LAW-01: Protocol First

```rust
// CORRECT: Protocol defined first
#[protocol(version = "1.0.0")]
pub trait StorageContract {
    fn store(&mut self, key: Key, value: Value) -> Result<(), StorageError>;
    fn retrieve(&self, key: &Key) -> Result<Option<Value>, StorageError>;
}

// Implementation follows
struct FileStorage { /* ... */ }
impl StorageContract for FileStorage { /* ... */ }
```

```rust
// WRONG: Implementation without protocol
struct FileStorage {
    fn store(&mut self, key: Key, value: Value) { /* ... */ }
}
```

### LAW-02: Engine Adapter Boundary

```rust
// CORRECT: Engine types in adapter only
// In crates/core
pub trait EngineBinding {
    fn get_entity(&self, id: EntityId) -> Option<EntityRef>;
}

// In adapters/engene
pub struct EngeneBinding { /* ... */ }
impl EngineBinding for EngeneBinding { /* ... */ }
```

```rust
// WRONG: Engine types in core
// In crates/core
use engene::Entity; // VIOLATION
```

### LAW-05: No Hidden Runtime Magic

```rust
// CORRECT: Explicit registration
let shell = Shell::new()
    .register_command("var", var_handler)
    .register_command("task", task_handler);

shell.run("-var.seed.set.42");
```

```rust
// WRONG: Implicit registration via macro
#[shell_command] // Hidden registration
fn var_handler() { /* ... */ }
```

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Law Catalog | 20% | 12 laws defined |
| Enforcement | 10% | Mechanisms outlined |
| Evolution | 10% | Process sketched |
| Examples | 15% | Key laws illustrated |

**Overall: 15%** — Laws enumerated, enforcement mechanisms outlined

---

## References

- [LEVIATHAN_00_VISION.md](LEVIATHAN_00_VISION.md) — Platform vision
- [LEVIATHAN_03_PROTOCOL_MODEL.md](LEVIATHAN_03_PROTOCOL_MODEL.md) — Protocol design
- [LEVIATHAN_04_ADAPTER_BOUNDARY.md](LEVIATHAN_04_ADAPTER_BOUNDARY.md) — Adapter architecture
