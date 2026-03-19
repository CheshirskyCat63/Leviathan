# PROJECT_START_RULES

**Document Type:** Process
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define the order and rules for starting the Leviathan project.

---

## Phase 1: Foundation (Week 1)

### What to Create First

**Without these, nothing else works:**

1. **Workspace structure**
   - Cargo.toml (workspace)
   - Directory structure
   - .gitignore

2. **Core documentation**
   - `docs/canonical/LEVIATHAN_00_VISION.md`
   - `docs/canonical/LEVIATHAN_01_STEEL_LAWS.md`
   - `docs/canonical/LEVIATHAN_02_PLATFORM_MAP.md`

3. **Protocol definitions**
   - `docs/canonical/LEVIATHAN_03_PROTOCOL_MODEL.md`
   - `crates/protocol/` skeleton

**Why First:**
- Vision defines direction
- Laws define boundaries
- Platform map defines structure
- Protocol model defines contracts

---

## Phase 2: Language & Shell (Week 2)

### What Blocks Architecture Chaos

1. **Language specification**
   - `docs/canonical/LEVIATHAN_05_LANGUAGE_MODEL.md`
   - `docs/specs/SHELL_LANGUAGE_SPEC.md`

2. **Shell architecture**
   - `docs/canonical/LEVIATHAN_06_SHELL_AND_HINTS.md`
   - `docs/specs/HINT_PROTOCOL_SPEC.md`

3. **Performance budget**
   - `docs/canonical/LEVIATHAN_07_PERF_BUDGET.md`

**Why Blocking:**
- Language defines how users interact
- Shell defines how commands execute
- Performance budget constrains all implementations

---

## Phase 3: Contracts & Adapters (Week 3)

### What Enables Scaling

1. **Adapter boundary**
   - `docs/canonical/LEVIATHAN_04_ADAPTER_BOUNDARY.md`
   - `docs/adapters/ENGENE_ADAPTER.md`

2. **App documentation**
   - All 10 app docs in `docs/apps/`

3. **Test strategy**
   - `docs/canonical/LEVIATHAN_08_TEST_STRATEGY.md`
   - `docs/tests/SMOKE_TEST_MATRIX.md`

**Why Enables Scaling:**
- Adapter boundary isolates engine
- App docs define responsibilities
- Test strategy ensures quality

---

## Phase 4: Safety & Process (Week 4)

### What Ensures Longevity

1. **Security & Safety**
   - `docs/canonical/LEVIATHAN_10_SECURITY_AND_SAFETY.md`

2. **Release process**
   - `docs/canonical/LEVIATHAN_09_RELEASE_LEVELS.md`
   - `docs/release/RELEASE_CHECKLIST.md`

---

## Blocking Dependencies

```
VISION → LAWS → PLATFORM_MAP
           ↓
      PROTOCOL_MODEL → LANGUAGE_MODEL
                              ↓
                         SHELL_AND_HINTS
                              ↓
                         PERF_BUDGET
                              ↓
                      ADAPTER_BOUNDARY
                              ↓
                         APP_DOCS
                              ↓
                       TEST_STRATEGY
                              ↓
                    SECURITY_AND_SAFETY
                              ↓
                      RELEASE_LEVELS
```

---

## Mandatory Files From Day 1

### Root Level

```
leviathan/
├── Cargo.toml              ✓ Required
├── README.md               ✓ Required
├── .gitignore              ✓ Required
└── docs/
    └── canonical/
        ├── LEVIATHAN_00_VISION.md      ✓ Required
        ├── LEVIATHAN_01_STEEL_LAWS.md  ✓ Required
        └── LEVIATHAN_02_PLATFORM_MAP.md ✓ Required
```

### Without These, Do Not Proceed

- No VISION = no direction
- No LAWS = no boundaries
- No PLATFORM_MAP = no structure

---

## What Prevents Architectural Chaos

### 1. Steel Laws Document

Every design decision must reference a law.

**Example:**
```
Design: "Should we add global state for caching?"
Check: LAW-04: Core Does Not Own World Truth
Decision: No. Use explicit state passing.
```

### 2. Protocol Model

Every component interaction must have a protocol.

**Example:**
```
Feature: "Add storage backend"
Check: LAW-01: Protocol First
Decision: Define StorageContract protocol first.
```

### 3. Adapter Boundary

No engine types in core.

**Example:**
```
Feature: "Add entity lookup"
Check: LAW-02: Engine Adapter Boundary
Decision: Add to EngineBinding trait, implement in adapter.
```

### 4. Performance Budget

Every feature must meet budget.

**Example:**
```
Feature: "Add fancy hint animations"
Check: LAW-12: Shell Must Remain Lightweight
Decision: Measure overhead. If > 1%, simplify or remove.
```

---

## Recommended First Commit Layout

```
commit: "Initial project structure and documentation"

leviathan/
├── Cargo.toml
├── README.md
├── .gitignore
├── docs/
│   └── canonical/
│       ├── LEVIATHAN_00_VISION.md
│       ├── LEVIATHAN_01_STEEL_LAWS.md
│       └── LEVIATHAN_02_PLATFORM_MAP.md
├── crates/
│   ├── core/
│   │   └── Cargo.toml
│   ├── protocol/
│   │   └── Cargo.toml
│   └── ... (empty skeletons)
├── apps/
│   └── ... (empty skeletons)
├── adapters/
│   └── ... (empty skeletons)
├── tests/
│   └── .gitkeep
├── examples/
│   └── .gitkeep
├── config/
│   └── .gitkeep
└── tools/
    └── .gitkeep
```

---

## Recommended First Doc Creation Order

1. `LEVIATHAN_00_VISION.md` — Why we exist
2. `LEVIATHAN_01_STEEL_LAWS.md` — What rules we follow
3. `LEVIATHAN_02_PLATFORM_MAP.md` — What we're building
4. `LEVIATHAN_03_PROTOCOL_MODEL.md` — How we communicate
5. `LEVIATHAN_05_LANGUAGE_MODEL.md` — How users interact
6. `LEVIATHAN_06_SHELL_AND_HINTS.md` — How shell works
7. `LEVIATHAN_07_PERF_BUDGET.md` — How fast we must be
8. `LEVIATHAN_04_ADAPTER_BOUNDARY.md` — How we isolate engine
9. App docs (10 files) — What each app does
10. `LEVIATHAN_08_TEST_STRATEGY.md` — How we test
11. `LEVIATHAN_10_SECURITY_AND_SAFETY.md` — How we stay safe
12. `LEVIATHAN_09_RELEASE_LEVELS.md` — How we release

---

## Recommended First Smoke-Doc Checklist

- [ ] Can I build the workspace? `cargo build --workspace`
- [ ] Can I see the docs? `ls docs/canonical/`
- [ ] Do I understand the vision? `cat docs/canonical/LEVIATHAN_00_VISION.md`
- [ ] Do I know the laws? `cat docs/canonical/LEVIATHAN_01_STEEL_LAWS.md`
- [ ] Do I know the structure? `cat docs/canonical/LEVIATHAN_02_PLATFORM_MAP.md`
- [ ] Can I find app docs? `ls docs/apps/`
- [ ] Can I find specs? `ls docs/specs/`
- [ ] Is .gitignore correct? `cat .gitignore`
- [ ] Is README useful? `cat README.md`

---

## Naming Conventions

### Crates

```
leviathan-<name>

Examples:
- leviathan-core
- leviathan-protocol
- leviathan-shell
```

### Apps

```
leviathan-<name>

Examples:
- leviathan-init
- leviathan-contracts
- leviathan-storage
```

### Adapters

```
leviathan-<engine>-adapter

Examples:
- leviathan-engene-adapter
```

### Documents

```
LEVIATHAN_<NUMBER>_<NAME>.md

Examples:
- LEVIATHAN_00_VISION.md
- LEVIATHAN_01_STEEL_LAWS.md
```

### Tests

```
<category>_<component>_<scenario>_<expected>.rs

Examples:
- unit_parser_command_simple_parses.rs
- integration_shell_command_executes.rs
- smoke_storage_set_get_works.rs
```

### Commands

```
-app.object.action.value

Examples:
- var.seed.set.42
- task.smoke.run
- storage.list
```

---

## Document Status

**Overall: 20%** — Process defined, order established
