# Leviathan

**Engine-Agnostic Platform Family with Unified Shell Language**

## What Is Leviathan

Leviathan is a standalone platform family designed for minimal cognitive load and maximal control. It provides:

- **10 unified applications** under a single shell language
- **Engine-agnostic core** with adapter-specific bindings
- **Minimal keystroke syntax** with dot-chain navigation
- **Zero hidden magic** — all contracts explicit and versioned
- **Sub-1% overhead** for shell, hints, and runtime components

## Core Principles

```
Protocol First
Engine Adapter Boundary
Every Policy Replaceable
Core Does Not Own World Truth
No Hidden Runtime Magic
Versioned Contracts Only
Unsafe Is Local, Auditable, Replaceable
Scale Before Canon
Unified CLI and Language Rhythm
No Mandatory Fancy Symbols
Minimal Keystrokes, Minimal Cognitive Load
```

## Platform Structure

```
leviathan/
├── crates/              # Core platform crates
│   ├── core/           # Platform foundation
│   ├── protocol/       # Contract definitions
│   ├── config/         # Configuration system
│   ├── cli/            # Command-line interface
│   ├── macros/         # Procedural macros (#[system])
│   ├── shell/          # Shell language engine
│   ├── hints/          # Hint and popup system
│   ├── router/         # Command routing
│   ├── memory/         # Memory management
│   ├── engine-binding/ # Engine abstraction trait
│   ├── runtime-contract/ # Contract types and registry (ECR)
│   └── world/          # Toy world and view builder (B1)
├── adapters/           # Engine-specific adapters
│   └── engene/        # ENGENE adapter
├── apps/               # 10 unified applications
│   ├── init/
│   ├── contracts/
│   ├── schedule/
│   ├── storage/
│   ├── trace/
│   ├── bench/
│   ├── alloc/
│   ├── laws/
│   ├── determinism/
│   └── bridge/
├── docs/               # Canonical documentation
├── examples/           # Usage examples
├── tests/              # Test suites
├── config/             # Configuration schemas
└── tools/              # Development tools
```

## Crates

| Crate | Purpose | Status |
|-------|---------|--------|
| `leviathan-core` | Core types and utilities | Active |
| `leviathan-protocol` | Protocol definitions | Active |
| `leviathan-config` | Configuration management | Active |
| `leviathan-cli` | CLI interface | Active |
| `leviathan-macros` | Procedural macros (#[system]) | Active |
| `leviathan-shell` | Shell language interpreter | Active |
| `leviathan-hints` | Hint system | Active |
| `leviathan-router` | Request routing | Active |
| `leviathan-memory` | Memory management | Active |
| `leviathan-engine-binding` | Engine bindings | Active |
| `engene-runtime-contract` | Contract types and registry (ECR A1-A2) | Active |
| `engene-world` | Toy world and view builder (ECR B1) | Active |
| `engene-scheduler` | Schedule builder and batches (ECR C1) | Active |
| `engene-telemetry` | Timing and telemetry prototype (ECR D1) | Active |
| `ecr-host-adapter` | Host adapter interface (ECR Wave 2B) | Active |

## Shell Language

**Root Trigger:** `-`

**Primary Syntax:** `app.object.action.value`

**Examples:**
```
-var.seed.set.42
-task.smoke.run
-trace.run.60
-laws.verify
```

**Contextual Expansion:** Space triggers hints
```
-var seed    → hints: set, get, reset
-task smoke  → hints: run, status, clear
```

## Quick Start

```bash
# Build workspace
cargo build --workspace

# Run tests
cargo test --workspace

# Run specific app
cargo run -p leviathan-init
```

## Documentation

- [Vision](docs/canonical/LEVIATHAN_00_VISION.md)
- [Steel Laws](docs/canonical/LEVIATHAN_01_STEEL_LAWS.md)
- [Platform Map](docs/canonical/LEVIATHAN_02_PLATFORM_MAP.md)
- [Language Model](docs/canonical/LEVIATHAN_05_LANGUAGE_MODEL.md)

## Status

**Current Phase:** Documentation & Architecture Skeleton (15-20%)

### Documentation Status

| Document | Status | Completion |
|----------|--------|------------|
| Vision | ✓ Created | 15% |
| Steel Laws | ✓ Created | 15% |
| Platform Map | ✓ Created | 15% |
| Protocol Model | ✓ Created | 15% |
| Adapter Boundary | ✓ Created | 15% |
| Language Model | ✓ Created | 15% |
| Shell & Hints | ✓ Created | 17% |
| Performance Budget | ✓ Created | 17% |
| Test Strategy | ✓ Created | 17% |
| Release Levels | ✓ Created | 18% |
| Security & Safety | ✓ Created | 17% |
| Architecture Deep | ✓ Created | 20% |
| Binary & Runtime Model | ✓ Created | 20% |
| Dependency Model | ✓ Created | 20% |
| Language & Shell Internals | ✓ Created | 22% |
| Performance, Testing, Safety | ✓ Created | 24% |
| Critical Analysis | ✓ Created | 25% |
| **App Execution Design** | ✓ Created | 25% |
| **Platform Startup** | ✓ Created | 24% |
| **Cross-App Laws** | ✓ Created | 25% |
| **Documentation Expansion Plan** | ✓ Created | 25% |
| **Implementation Red Lines** | ✓ Created | 25% |
| **Minimal Bootstrap Path** | ✓ Created | 27% |
| **Golden Path Var Set** | ✓ Created | 28% |
| **Doc Consistency Audit** | ✓ Created | 30% |
| **Vocabulary Freeze** | ✓ Created | 100% |
| **First Perf Verification** | ✓ Created | 30% |
| **Canonical Source of Truth** | ✓ Created | 100% |
| **Layer Responsibility Matrix** | ✓ Created | 30% |
| **State Ownership Rules** | ✓ Created | 30% |
| **Command Dispatch Spec** | ✓ Created | 31% |
| **Adapter Capability Model** | ✓ Created | 29% |
| **Variable Model Spec** | ✓ Created | 29% |
| **Report Format Spec** | ✓ Created | 29% |
| **Runtime Modes Spec** | ✓ Created | 31% |
| **Canonical Change Control** | ✓ Created | 30% |

### ECR Status

**ENGENE Contract Runtime (ECR)** — Contract-based orchestration layer.

| Document | Status | Completion |
|----------|--------|------------|
| ECR_00_MASTER_MODEL | ✓ Created | 100% |
| ECR_01_SYSTEM_CONTRACT_DSL | ✓ Created | 100% |
| ECR_02_WORLD_ACCESS_VIEWS | ✓ Created | 100% |
| ECR_03_QUERY_PLANNER | ✓ Created | 100% |
| ECR_04_PARALLEL_SCHEDULE_BUILDER | ✓ Created | 100% |
| ECR_05_HOT_PATH_ALLOCATION_GUARD | ✓ Created | 100% |
| ECR_06_DATA_LAYOUT_POLICY | ✓ Created | 100% |
| ECR_07_DETERMINISTIC_EXECUTION_MODE | ✓ Created | 100% |
| ECR_08_ENGINE_TELEMETRY_SPINE | ✓ Created | 100% |
| ECR_09_UNSAFE_QUARANTINE_CORE | ✓ Created | 100% |
| ECR_10_ARCHITECTURE_LAW_CHECKER | ✓ Created | 100% |
| ECR_MVP_BOUNDARY | ✓ Created | 100% |
| ECR_PHASED_ROADMAP | ✓ Created | 100% |
| ECR_RISK_MATRIX | ✓ Created | 100% |
| ECR_FIRST_SLICE_IMPLEMENTATION_PLAN | ✓ Created | 100% |
| ECR_FIRST_SLICE_COMPONENT_MAP | ✓ Created | 100% |
| ECR_FIRST_SLICE_BASELINE_CHECKLIST | ✓ Created | 100% |
| ECR_FIRST_SLICE_ACCEPTANCE_GATE | ✓ Created | 100% |

---

## Documentation Structure

```
docs/
├── canonical/           # Leviathan canonical specs (36 docs)
├── ecr/                 # ENGENE Contract Runtime (11 docs)
├── specs/               # Detailed specifications (2 docs)
└── tests/               # Test specifications (1 doc)
```

---

## Quick Links

### Leviathan Platform

- [CANONICAL_SOURCE_OF_TRUTH](docs/canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)
- [VOCABULARY_FREEZE](docs/canonical/LEVIATHAN_VOCABULARY_FREEZE.md)
- [LAYER_RESPONSIBILITY_MATRIX](docs/canonical/LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md)
- [ECR_INTEGRATION_MODEL](docs/canonical/LEVIATHAN_ECR_INTEGRATION_MODEL.md)

### Governance

- [DOC_CHANGE_GATE](docs/canonical/LEVIATHAN_DOC_CHANGE_GATE.md)
- [TOPIC_INDEX](docs/canonical/LEVIATHAN_TOPIC_INDEX.md)
- [DOC_REVIEW_CHECKLIST](docs/canonical/LEVIATHAN_DOC_REVIEW_CHECKLIST.md)

### First Vertical Slice

- [SLICE_LOCK](docs/canonical/FIRST_VERTICAL_SLICE_LOCK.md)
- [SUCCESS_CRITERIA](docs/canonical/FIRST_SLICE_SUCCESS_CRITERIA.md)
- [FAILURE_MODES](docs/canonical/FIRST_SLICE_FAILURE_MODES.md)
- [METRICS](docs/canonical/FIRST_SLICE_METRICS.md)
- [OUT_OF_SCOPE](docs/canonical/FIRST_SLICE_OUT_OF_SCOPE.md)

### ENGENE Contract Runtime

- [ECR_MASTER_MODEL](docs/ecr/ECR_00_MASTER_MODEL.md)
- [ECR_MVP_BOUNDARY](docs/ecr/ECR_MVP_BOUNDARY.md)
- [ECR_PHASED_ROADMAP](docs/ecr/ECR_PHASED_ROADMAP.md)
- [ECR_RISK_MATRIX](docs/ecr/ECR_RISK_MATRIX.md)

### Acceptance & Governance

- [ECR_ACCEPTANCE_REPORT](docs/ecr/ECR_FIRST_SLICE_ACCEPTANCE_REPORT.md)
- [ECR_CLEANUP_CHECKLIST](docs/ecr/ECR_FIRST_SLICE_CLEANUP_CHECKLIST.md)
- [ECR_SURFACE_FREEZE](docs/ecr/ECR_FIRST_SLICE_SURFACE_FREEZE.md)
- [ECR_DOC_SYNC_REPORT](docs/ecr/ECR_FIRST_SLICE_DOC_SYNC_REPORT.md)

### Wave 2

- [ECR_09_UNSAFE_QUARANTINE_CORE](docs/ecr/ECR_09_UNSAFE_QUARANTINE_CORE.md)
- [ECR_09_IMPLEMENTATION_REPORT](docs/ecr/ECR_09_IMPLEMENTATION_REPORT.md)
- [ADAPTER_IMPLEMENTATION_REPORT](docs/ecr/ADAPTER_IMPLEMENTATION_REPORT.md)
- [TEST_RECONCILIATION_REPORT](docs/ecr/TEST_RECONCILIATION_REPORT.md)
- [ECR_HOST_AGNOSTIC_AUDIT](docs/ecr/ECR_HOST_AGNOSTIC_AUDIT.md)
- [ECR_HOST_BOUNDARY_MODEL](docs/ecr/ECR_HOST_BOUNDARY_MODEL.md)
- [ECR_NAMING_AND_IDENTITY_POLICY](docs/ecr/ECR_NAMING_AND_IDENTITY_POLICY.md)
- [ECR_BOUNDARY_REFACTOR_PLAN](docs/ecr/ECR_BOUNDARY_REFACTOR_PLAN.md)
- [ECR_HOST_BOUNDARY_ACCEPTANCE_REPORT](docs/ecr/ECR_HOST_BOUNDARY_ACCEPTANCE_REPORT.md)
- [ECR_INTERPOSITION_MODEL](docs/ecr/ECR_INTERPOSITION_MODEL.md)
- [ECR_EXECUTION_PACKET_MODEL](docs/ecr/ECR_EXECUTION_PACKET_MODEL.md)
- [ECR_05_IMPLEMENTATION_PLAN](docs/ecr/ECR_05_IMPLEMENTATION_PLAN.md)

---

## Total Documentation Status

| Category | Count | Avg Completion |
|----------|-------|----------------|
| Canonical documents | 20 | ~45% |
| ECR documents | 18 | 100% |
| Specs documents | 2 | ~28% |
| Tests documents | 1 | ~29% |
| **Total** | **41** | **~52%** |

### App Documentation Status

| App | Status | Completion |
|-----|--------|------------|
| init | ✓ Created | 15% |
| contracts | ✓ Created | 15% |
| schedule | ✓ Created | 15% |
| storage | ✓ Created | 15% |
| trace | ✓ Created | 15% |
| bench | ✓ Created | 15% |
| alloc | ✓ Created | 15% |
| laws | ✓ Created | 15% |
| determinism | ✓ Created | 15% |
| bridge | ✓ Created | 15% |

**License:** MIT OR Apache-2.0
