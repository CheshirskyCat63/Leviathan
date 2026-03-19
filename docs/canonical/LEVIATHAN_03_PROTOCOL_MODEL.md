# LEVIATHAN_03_PROTOCOL_MODEL

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define the protocol model: how contracts are specified, versioned, validated, and evolved across the Leviathan platform.

---

## What This Document Must Contain

1. Protocol definition format
2. Versioning strategy
3. Validation rules
4. Evolution guidelines
5. Migration patterns
6. Protocol registry

---

## Why This Document Exists

Protocols are the lingua franca of Leviathan. Without a clear protocol model, components drift into ad-hoc interfaces, breaking compatibility and creating hidden coupling.

---

## Protocol Definition

### Core Structure

Every protocol must define:

```
Protocol {
    identity: ProtocolIdentity,
    version: SemanticVersion,
    inputs: InputContract,
    outputs: OutputContract,
    errors: ErrorContract,
    invariants: InvariantSet,
}
```

### Protocol Identity

```
ProtocolIdentity {
    namespace: String,    // e.g., "leviathan.storage"
    name: String,         // e.g., "KeyValueStore"
    category: Category,   // Command, Query, Event, Stream
}
```

### Semantic Versioning

```
SemanticVersion {
    major: u32,  // Breaking changes
    minor: u32,  // New features, backward compatible
    patch: u32,  // Bug fixes, backward compatible
}
```

**Rules:**
- Major bump: Any breaking change to inputs, outputs, or semantics
- Minor bump: New optional inputs, new outputs, new operations
- Patch bump: Bug fixes, documentation, performance improvements

---

## Contract Types

### Input Contract

Defines what a protocol accepts:

```rust
InputContract {
    required: Vec<Parameter>,
    optional: Vec<Parameter>,
    constraints: Vec<Constraint>,
}
```

**Example:**
```
StorageContract::store
  required: [key: Key, value: Value]
  optional: [ttl: Duration, tags: Vec<Tag>]
  constraints: [key.len <= MAX_KEY_LEN, value.len <= MAX_VALUE_LEN]
```

### Output Contract

Defines what a protocol returns:

```rust
OutputContract {
    success: OutputType,
    partial: Option<OutputType>,
    metadata: Vec<Metadata>,
}
```

**Example:**
```
StorageContract::retrieve
  success: Option<Value>
  partial: None
  metadata: [read_at: Timestamp, source: Source]
```

### Error Contract

Defines how errors are reported:

```rust
ErrorContract {
    error_type: ErrorType,
    categories: Vec<ErrorCategory>,
    recovery: RecoveryHints,
}
```

**Example:**
```
StorageContract::store errors:
  StorageError::KeyTooLong { max: usize, actual: usize }
  StorageError::ValueTooLarge { max: usize, actual: usize }
  StorageError::BackendUnavailable { reason: String }
  
  recovery:
    KeyTooLong: "Truncate key or use hash"
    ValueTooLarge: "Compress value or chunk"
    BackendUnavailable: "Retry with backoff"
```

### Invariant Set

Defines conditions that must always hold:

```rust
InvariantSet {
    preconditions: Vec<Condition>,
    postconditions: Vec<Condition>,
    invariants: Vec<Condition>,
}
```

**Example:**
```
StorageContract invariants:
  - After successful store, retrieve returns the same value
  - Key uniqueness is maintained per namespace
  - No partial writes on failure
```

---

## Protocol Categories

### Command Protocols

**Purpose:** Execute actions with side effects

**Characteristics:**
- May mutate state
- Returns success/failure
- Idempotency documented

**Example:**
```
Command: var.seed.set
  inputs: [value: u64]
  outputs: [previous: Option<u64>]
  idempotent: true
```

### Query Protocols

**Purpose:** Retrieve information without side effects

**Characteristics:**
- No state mutation
- Deterministic for same inputs
- Cacheable

**Example:**
```
Query: var.seed.get
  inputs: []
  outputs: [value: u64]
  deterministic: true
```

### Event Protocols

**Purpose:** Subscribe to state changes

**Characteristics:**
- Asynchronous delivery
- At-least-once or exactly-once semantics
- Ordered within partition

**Example:**
```
Event: storage.key.changed
  payload: [key: Key, old: Option<Value>, new: Option<Value>]
  ordering: per-key
  guarantee: at-least-once
```

### Stream Protocols

**Purpose:** Continuous data flow

**Characteristics:**
- Unbounded sequence
- Backpressure support
- Cancellation

**Example:**
```
Stream: trace.events
  item: TraceEvent
  backpressure: buffer(1000) | drop | block
  cancellation: supported
```

---

## Protocol Registry

### Structure

```
ProtocolRegistry {
    protocols: Map<ProtocolIdentity, ProtocolEntry>,
    versions: Map<ProtocolIdentity, Vec<SemanticVersion>>,
    deprecated: Set<ProtocolIdentity>,
}
```

### Registration

Protocols are registered at compile time:

```rust
leviathan_protocol::register! {
    protocol: StorageContract,
    version: "1.0.0",
    category: Command,
}
```

### Discovery

Query available protocols:

```rust
let registry = ProtocolRegistry::global();
let protocols = registry.query()
    .namespace("leviathan.storage")
    .category(Category::Command)
    .version_gte("1.0.0");
```

---

## Validation Rules

### Compile-Time Validation

- All required parameters documented
- All error variants documented
- Invariants expressed as code or comments
- Version compatibility checked

### Runtime Validation

- Input constraints checked
- Invariants verified in debug builds
- Output contracts validated
- Error contracts honored

---

## Evolution Guidelines

### Adding Features (Minor Version)

**Safe:**
- Add optional parameter
- Add new operation
- Add new output field
- Add new error variant

**Example:**
```
v1.0.0 → v1.1.0
  Added: store.batch operation
  Added: store.tags optional parameter
```

### Breaking Changes (Major Version)

**Requires:**
- Migration guide
- Deprecation notice for old version
- Support period defined

**Example:**
```
v1.x.x → v2.0.0
  Breaking: Key type changed from String to Vec<u8>
  Migration: Key::from_string(s).into_bytes()
  Support: v1.x.x supported for 6 months
```

### Deprecation Process

1. Mark as deprecated in current version
2. Document replacement
3. Log warning on use
4. Remove in next major version

---

## Migration Patterns

### Adapter Pattern

```
// v1 adapter for v2 protocol
impl StorageContractV2 for V1Adapter {
    fn store(&mut self, key: KeyV2, value: Value) -> Result {
        let key_v1 = key.into_v1()?;
        self.v1_impl.store(key_v1, value)
    }
}
```

### Version Negotiation

```
let version = client.negotiate_version(
    protocol: StorageContract::identity(),
    range: "1.0.0".."2.0.0"
)?;
```

---

## Protocol Documentation

Every protocol must have:

1. **Purpose statement** — What it does and why
2. **Usage examples** — At least 3 examples
3. **Error scenarios** — All error paths documented
4. **Performance characteristics** — Expected latency, throughput
5. **Security considerations** — Sensitive data, permissions

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Protocol Definition | 15% | Structure defined |
| Contract Types | 15% | Types enumerated |
| Protocol Categories | 15% | Categories defined |
| Protocol Registry | 10% | Structure outlined |
| Validation Rules | 10% | Rules stated |
| Evolution Guidelines | 15% | Process defined |
| Migration Patterns | 10% | Patterns outlined |

**Overall: 15%** — Model defined, details pending

---

## References

- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — LAW-01: Protocol First
- [LEVIATHAN_02_PLATFORM_MAP.md](LEVIATHAN_02_PLATFORM_MAP.md) — Platform structure
- [LEVIATHAN_04_ADAPTER_BOUNDARY.md](LEVIATHAN_04_ADAPTER_BOUNDARY.md) — Adapter protocols
