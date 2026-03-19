# LEVIATHAN_CROSS_APP_LAWS

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Runtime Architects

---

## Canonical Reference

This document defines cross-app laws. For related canonical specifications, see:

- **[LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)** — Canonical source for layer boundaries (apps are Layer 9)
- **[LEVIATHAN_STATE_OWNERSHIP_RULES.md](LEVIATHAN_STATE_OWNERSHIP_RULES.md)** — Canonical source for app state ownership
- **[LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md](LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md)** — Canonical source for adapter capabilities

**Layer Context:** Apps are Layer 9 in canonical layer model. Apps:
- Depend only on core crates (Layer 3), protocol (Layer 2), config (Layer 4), memory (Layer 8)
- Do NOT depend on other apps (no app-to-app dependencies)
- Do NOT import engine types (use adapters only)
- Do NOT import adapter types (use protocol only)

For detailed layer boundaries, see [LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md](LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md).

---

## RUNTIME LAW

### Statement

**No app runs unless explicitly invoked.**

### Practical Meaning

- Apps do not start background threads on load
- Apps do not initialize state on registration
- Apps do not perform I/O until invoked
- Apps do not allocate memory until needed
- Apps do not register timers unless scheduled

### Violation Examples

```
VIOLATION: App creates thread on registration
// In app registration
fn register() {
    std::thread::spawn(|| { /* background work */ });
}

VIOLATION: App allocates on load
// In app module
static STATE: Mutex<Vec<...>> = Mutex::new(Vec::new());

VIOLATION: App performs I/O on registration
fn register() {
    let config = std::fs::read_to_string("config.toml");
}
```

### Compliance

```
COMPLIANT: App does nothing until invoked
fn register() {
    // Only register metadata
    router.register("app", handler);
}

COMPLIANT: App allocates on first use
struct AppState {
    data: Option<Vec<...>>,
}

impl AppState {
    fn get_data(&mut self) -> &mut Vec<...> {
        self.data.get_or_insert_with(|| Vec::new())
    }
}
```

---

## MEMORY LAW

### Statement

**Each app has bounded memory. No unbounded growth.**

### Practical Meaning

- Each app defines its memory budget
- Each app enforces its budget
- Each app fails explicitly when budget exceeded
- No app uses unbounded collections
- No app caches without size limit

### Violation Examples

```
VIOLATION: Unbounded collection
struct Storage {
    items: HashMap<Key, Value>,  // No size limit
}

VIOLATION: Cache without limit
struct Cache {
    entries: HashMap<String, Cached>,  // No eviction
}

VIOLATION: No budget enforcement
fn store(&mut self, key: Key, value: Value) {
    self.items.insert(key, value);  // No check
}
```

### Compliance

```
COMPLIANT: Bounded collection with enforcement
struct Storage {
    items: HashMap<Key, Value>,
    max_items: usize,
}

fn store(&mut self, key: Key, value: Value) -> Result<()> {
    if self.items.len() >= self.max_items {
        return Err(Error::StorageFull);
    }
    self.items.insert(key, value);
    Ok(())
}

COMPLIANT: LRU cache with size limit
struct Cache {
    entries: LruCache<String, Cached>,
}

impl Cache {
    fn new(max_size: usize) -> Self {
        Self {
            entries: LruCache::new(max_size),
        }
    }
}
```

---

## IDLE LAW

### Statement

**Idle apps consume zero CPU.**

### Practical Meaning

- No busy-waiting
- No polling loops
- No background threads unless active
- No timer threads unless scheduled
- No periodic work unless explicitly started

### Violation Examples

```
VIOLATION: Busy-waiting
loop {
    if has_work() {
        do_work();
    }
    // No sleep, burns CPU
}

VIOLATION: Polling thread
std::thread::spawn(|| {
    loop {
        std::thread::sleep(Duration::from_millis(10));
        check_for_updates();  // Runs even when idle
    }
});

VIOLATION: Periodic timer
set_interval(|| {
    cleanup();  // Runs even when nothing to clean
}, Duration::from_secs(60));
```

### Compliance

```
COMPLIANT: Event-driven, no polling
fn run(&mut self) {
    while let Some(event) = self.event_queue.recv() {
        self.handle_event(event);
    }
}

COMPLIANT: Thread only when active
struct Scheduler {
    thread: Option<JoinHandle<()>>,
}

fn start(&mut self) {
    if self.thread.is_none() {
        self.thread = Some(std::thread::spawn(|| {
            // Only runs when started
        }));
    }
}
```

---

## DEPENDENCY LAW

### Statement

**Apps depend only on core crates. No app-to-app dependencies.**

### Practical Meaning

- Apps import from `leviathan-core`, `leviathan-protocol`, `leviathan-config`
- Apps do NOT import from other apps
- Apps do NOT import from adapters
- Apps do NOT import engine types
- Apps communicate via protocols only

### Violation Examples

```
VIOLATION: App depends on another app
// In leviathan-schedule/Cargo.toml
[dependencies]
leviathan-storage = { path = "../storage" }

VIOLATION: App imports from adapter
// In leviathan-trace/src/lib.rs
use leviathan_engene_adapter::*;

VIOLATION: App imports engine types
use engene::Entity;
```

### Compliance

```
COMPLIANT: App depends only on core
// In leviathan-schedule/Cargo.toml
[dependencies]
leviathan-core = { workspace = true }
leviathan-protocol = { workspace = true }
leviathan-config = { workspace = true }

COMPLIANT: Apps communicate via protocols
// In leviathan-schedule
pub trait ScheduleContract: Protocol {
    fn schedule(&mut self, task: Task) -> Result<TaskId>;
}

// In leviathan-storage
impl ScheduleContract for Storage {
    // Storage implements schedule contract
}
```

---

## FAST PATH LAW

### Statement

**Every app has a fast path < 5ms.**

### Practical Meaning

- Each app has at least one command that executes in < 5ms
- Fast path does no I/O (or minimal)
- Fast path allocates no memory (or minimal)
- Fast path is the default for status/query commands
- Fast path is documented

### Violation Examples

```
VIOLATION: All commands are slow
fn get_status(&self) -> Status {
    // Always reads from disk
    let data = std::fs::read("status.json")?;
    parse_status(data)
}

VIOLATION: Fast command allocates
fn get_seed(&self) -> u64 {
    let result = self.compute_seed();  // Allocates
    result
}
```

### Compliance

```
COMPLIANT: Status command is fast
fn get_status(&self) -> &Status {
    &self.status  // No allocation, no I/O
}

COMPLIANT: Query uses cache
fn get(&self, key: &str) -> Option<&Value> {
    self.cache.get(key)  // O(1) lookup
}
```

---

## SCALING LAW

### Statement

**Apps scale linearly or fail explicitly.**

### Practical Meaning

- Performance degrades linearly with input size
- No exponential algorithms
- No quadratic algorithms on large inputs
- Apps fail explicitly when limits exceeded
- Apps do not hang or become unresponsive

### Violation Examples

```
VIOLATION: Quadratic algorithm
fn find_duplicates(&self, items: &[Item]) -> Vec<Item> {
    let mut duplicates = Vec::new();
    for i in 0..items.len() {
        for j in 0..items.len() {  // O(n^2)
            if items[i] == items[j] && i != j {
                duplicates.push(items[i]);
            }
        }
    }
    duplicates
}

VIOLATION: No limit, can hang
fn process_all(&self, items: &[Item]) {
    for item in items {  // No limit, can run forever
        self.process(item);
    }
}
```

### Compliance

```
COMPLIANT: Linear algorithm
fn find_duplicates(&self, items: &[Item]) -> Vec<Item> {
    let mut seen = HashSet::new();  // O(n)
    let mut duplicates = Vec::new();
    for item in items {
        if !seen.insert(item) {
            duplicates.push(item);
        }
    }
    duplicates
}

COMPLIANT: Explicit limit with failure
fn process_batch(&self, items: &[Item]) -> Result<()> {
    const MAX_BATCH: usize = 10000;
    if items.len() > MAX_BATCH {
        return Err(Error::BatchTooLarge);
    }
    for item in items {
        self.process(item);
    }
    Ok(())
}
```

---

## REPORTING LAW

### Statement

**Every app reports status and errors consistently.**

### Practical Meaning

- All apps use same error types
- All apps report in same format
- All apps return appropriate exit codes
- All apps log errors with context
- All apps provide recovery hints

### Violation Examples

```
VIOLATION: Inconsistent error types
// In app 1
enum Error { NotFound }

// In app 2
enum Error { ItemNotFound }

VIOLATION: No exit code
fn main() {
    run();
    // No return code
}

VIOLATION: No context in error
fn execute(&self) -> Result<()> {
    self.do_thing()?;  // No context added
    Ok(())
}
```

### Compliance

```
COMPLIANT: Consistent error types
// In leviathan-core
pub enum Error {
    NotFound { what: String },
    InvalidInput { field: String, reason: String },
    ...
}

// All apps use core::Error

COMPLIANT: Appropriate exit codes
fn main() -> i32 {
    match run() {
        Ok(()) => 0,
        Err(Error::NotFound { .. }) => 1,
        Err(Error::InvalidInput { .. }) => 2,
        Err(_) => 1,
    }
}

COMPLIANT: Error with context
fn execute(&self) -> Result<()> {
    self.do_thing().map_err(|e| Error::Context {
        op: "execute",
        source: e,
    })?;
    Ok(())
}
```

---

## FAILURE ISOLATION LAW

### Statement

**App failure does not crash the platform.**

### Practical Meaning

- Apps catch their own panics
- Apps convert panics to errors
- Apps release resources on failure
- Apps log failures with context
- Platform continues after app failure

### Violation Examples

```
VIOLATION: Panic propagates
fn execute(&self) {
    let value = self.compute()?;  // Can panic
    self.use_value(value);
}

VIOLATION: Resource leak on failure
fn execute(&self) -> Result<()> {
    let file = File::open("data")?;
    let data = read_all(&file)?;
    process(data)?;  // If this fails, file not closed
    Ok(())
}
```

### Compliance

```
COMPLIANT: Panic caught and converted
fn execute(&self) -> Result<()> {
    std::panic::catch_unwind(|| {
        self.do_work()
    }).map_err(|_| Error::Panic)?;
    Ok(())
}

COMPLIANT: Resources released on failure
fn execute(&self) -> Result<()> {
    let file = File::open("data")?;
    let data = read_all(&file)?;
    drop(file);  // Explicit release
    process(data)?;
    Ok(())
}
```

---

## SHELL INTEGRATION LAW

### Statement

**All apps integrate with shell via unified protocol.**

### Practical Meaning

- All apps register commands the same way
- All apps follow command syntax: `-app.object.action.value`
- All apps return results the same way
- All apps accept input the same way
- No app has special shell syntax

### Violation Examples

```
VIOLATION: Custom command syntax
// App requires special syntax
app:object:action:value

VIOLATION: Custom result format
// App returns custom format
println!("RESULT: {}", value);

VIOLATION: Special input handling
// App reads from custom source
let input = custom_input_reader::read();
```

### Compliance

```
COMPLIANT: Standard command registration
fn register(shell: &mut Shell) {
    shell.register_command("app.object.action", handler);
}

COMPLIANT: Standard result format
fn handler(cmd: Command) -> Result<String> {
    Ok(format!("{}", result))
}

COMPLIANT: Standard input handling
fn handler(cmd: Command) -> Result<String> {
    let value = cmd.args.get("value");
    // Process value
}
```

---

## HINT INTEGRATION LAW

### Statement

**All apps provide hints via unified protocol.**

### Practical Meaning

- All apps implement `HintProvider` trait
- All apps register hints the same way
- All apps respect hint budget (< 50ms)
- All apps categorize hints correctly
- No app generates unbounded hints

### Violation Examples

```
VIOLATION: No hint provider
// App does not provide hints

VIOLATION: Slow hint generation
fn provide_hints(&self) -> Vec<Hint> {
    // Takes 500ms
    self.generate_all_hints()
}

VIOLATION: Unbounded hints
fn provide_hints(&self) -> Vec<Hint> {
    // Returns 10,000 hints
    self.all_possible_hints()
}
```

### Compliance

```
COMPLIANT: Hint provider implemented
impl HintProvider for App {
    fn provide(&self, ctx: &HintContext) -> Vec<Hint> {
        // Generate hints
    }
}

COMPLIANT: Fast hint generation
fn provide(&self, ctx: &HintContext) -> Vec<Hint> {
    // Returns in < 50ms
    self.hints_for_context(ctx)
}

COMPLIANT: Bounded hints
fn provide(&self, ctx: &HintContext) -> Vec<Hint> {
    let mut hints = self.generate_hints(ctx);
    hints.truncate(100);  // Max 100 hints
    hints
}
```

---

## ADAPTER LAW

### Statement

**Apps do not access engine directly. Only via adapter.**

### Practical Meaning

- No app imports engine types
- No app calls engine functions
- Apps use `EngineBinding` trait only
- Apps query engine capabilities before use
- Apps handle engine unavailability gracefully

### Violation Examples

```
VIOLATION: Direct engine import
use engene::EntityManager;

VIOLATION: Direct engine call
let entity = engene::create_entity();

VIOLATION: No capability check
fn get_entity(&self, id: EntityId) -> EntityRef {
    self.adapter.get_entity(id)  // No check
}
```

### Compliance

```
COMPLIANT: Use adapter trait
fn get_entity(&self, id: EntityId) -> Result<EntityRef> {
    self.adapter.get_entity(id)
}

COMPLIANT: Capability check
fn get_entity(&self, id: EntityId) -> Result<EntityRef> {
    if !self.adapter.capabilities().contains(ENTITIES) {
        return Err(Error::Unsupported);
    }
    self.adapter.get_entity(id)
}

COMPLIANT: Handle unavailability
fn get_entity(&self, id: EntityId) -> Result<EntityRef> {
    match self.adapter.get_entity(id) {
        Ok(entity) => Ok(entity),
        Err(EngineError::NotInitialized) => Err(Error::EngineNotReady),
        Err(e) => Err(e.into()),
    }
}
```

---

## TEST LAW

### Statement

**Every app has smoke test, unit tests, and integration tests.**

### Practical Meaning

- Each app has at least one smoke test
- Each app has unit tests for core logic
- Each app has integration tests with shell
- Tests run in < 5 seconds for smoke, < 1 minute for unit
- Tests are deterministic

### Violation Examples

```
VIOLATION: No smoke test
// App has no smoke test

VIOLATION: Slow tests
#[test]
fn test_slow() {
    // Takes 60 seconds
}

VIOLATION: Non-deterministic test
#[test]
fn test_random() {
    let value = rand::random();
    assert!(value > 0);  // May fail
}
```

### Compliance

```
COMPLIANT: Smoke test exists
#[test]
fn smoke_app_command() {
    let result = execute("-app.test.run");
    assert!(result.is_ok());
}

COMPLIANT: Fast unit test
#[test]
fn test_core_logic() {
    let result = core_function(input);
    assert_eq!(result, expected);
}

COMPLIANT: Deterministic test
#[test]
fn test_deterministic() {
    let seed = 42;
    let result1 = with_seed(seed, || compute());
    let result2 = with_seed(seed, || compute());
    assert_eq!(result1, result2);
}
```

---

## LAW SUMMARY TABLE

| Law | Statement | Violation Consequence |
|-----|-----------|----------------------|
| Runtime Law | No app runs unless invoked | PR rejected |
| Memory Law | Bounded memory, no unbounded growth | PR rejected |
| Idle Law | Idle apps consume zero CPU | PR rejected |
| Dependency Law | Apps depend only on core | PR rejected |
| Fast Path Law | Every app has < 5ms fast path | PR rejected |
| Scaling Law | Linear scaling or explicit failure | PR rejected |
| Reporting Law | Consistent status and errors | PR rejected |
| Failure Isolation Law | App failure does not crash platform | PR rejected |
| Shell Integration Law | Unified shell protocol | PR rejected |
| Hint Integration Law | Unified hint protocol | PR rejected |
| Adapter Law | No direct engine access | PR rejected |
| Test Law | Smoke, unit, and integration tests | PR rejected |

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Runtime Law | 25% | Defined |
| Memory Law | 25% | Defined |
| Idle Law | 25% | Defined |
| Dependency Law | 25% | Defined |
| Fast Path Law | 25% | Defined |
| Scaling Law | 25% | Defined |
| Reporting Law | 25% | Defined |
| Failure Isolation Law | 25% | Defined |
| Shell Integration Law | 25% | Defined |
| Hint Integration Law | 25% | Defined |
| Adapter Law | 25% | Defined |
| Test Law | 25% | Defined |

**Overall: 25%** — All cross-app laws defined
