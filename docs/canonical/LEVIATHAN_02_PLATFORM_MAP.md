# LEVIATHAN_02_PLATFORM_MAP

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Provide a complete map of the Leviathan platform: crates, apps, adapters, their relationships, and their responsibilities.

---

## What This Document Must Contain

1. Complete crate inventory
2. Complete app inventory
3. Complete adapter inventory
4. Dependency graph
5. Responsibility matrix
6. Boundary definitions

---

## Why This Document Exists

A platform without a map is a labyrinth. This document provides orientation for all contributors: what exists, where it lives, and how it connects.

---

## Platform Overview

```
┌─────────────────────────────────────────────────────────────┐
│                     LEVIATHAN PLATFORM                       │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │    APPS      │  │    CRATES    │  │   ADAPTERS   │      │
│  │              │  │              │  │              │      │
│  │ init         │  │ core         │  │ engene       │      │
│  │ contracts    │  │ protocol     │  │              │      │
│  │ schedule     │  │ config       │  │ (future)     │      │
│  │ storage      │  │ cli          │  │              │      │
│  │ trace        │  │ macros       │  │              │      │
│  │ bench        │  │ shell        │  │              │      │
│  │ alloc        │  │ hints        │  │              │      │
│  │ laws         │  │ router       │  │              │      │
│  │ determinism  │  │ memory       │  │              │      │
│  │ bridge       │  │ engine-bind  │  │              │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│         │                  │                  │            │
│         └──────────────────┼──────────────────┘            │
│                            │                                │
│                    ┌───────┴───────┐                       │
│                    │    PROTOCOL    │                       │
│                    │   (Contracts)  │                       │
│                    └───────────────┘                       │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

---

## Core Crates

### leviathan-core

**Location:** `crates/core/`
**Purpose:** Platform foundation and shared utilities
**Responsibility:**
- Platform initialization
- Error types and handling
- Logging and diagnostics
- Platform version info

**Dependencies:** None (foundation)
**Dependents:** All other crates

---

### leviathan-protocol

**Location:** `crates/protocol/`
**Purpose:** Contract definitions for all interactions
**Responsibility:**
- Trait definitions
- Version management
- Contract validation
- Protocol documentation

**Dependencies:** leviathan-core
**Dependents:** All crates and apps

---

### leviathan-config

**Location:** `crates/config/`
**Purpose:** Configuration system and schema
**Responsibility:**
- Config loading and validation
- Schema definitions
- Environment integration
- Config hot-reload

**Dependencies:** leviathan-core, leviathan-protocol
**Dependents:** All apps, shell, router

---

### leviathan-cli

**Location:** `crates/cli/`
**Purpose:** Command-line interface and entry point
**Responsibility:**
- Argument parsing
- Command dispatch
- Output formatting
- Exit code management

**Dependencies:** leviathan-core, leviathan-shell, leviathan-router
**Dependents:** Binary entry points

---

### leviathan-macros

**Location:** `crates/macros/`
**Purpose:** Procedural macros for Leviathan
**Responsibility:**
- Derive macros for protocols
- Attribute macros for commands
- Code generation utilities
- Compile-time validation

**Dependencies:** proc-macro dependencies
**Dependents:** All crates using macros

---

### leviathan-shell

**Location:** `crates/shell/`
**Purpose:** Shell language engine
**Responsibility:**
- Command parsing
- Token model
- Execution engine
- History management

**Dependencies:** leviathan-core, leviathan-protocol, leviathan-router
**Dependents:** leviathan-cli, apps

---

### leviathan-hints

**Location:** `crates/hints/`
**Purpose:** Hint and popup system
**Responsibility:**
- Hint generation
- Contextual expansion
- Popup rendering
- Hint protocol

**Dependencies:** leviathan-core, leviathan-protocol, leviathan-shell
**Dependents:** leviathan-cli, apps

---

### leviathan-router

**Location:** `crates/router/`
**Purpose:** Command routing and dispatch
**Responsibility:**
- Route registration
- Command dispatch
- Middleware pipeline
- Error routing

**Dependencies:** leviathan-core, leviathan-protocol
**Dependents:** leviathan-shell, leviathan-cli

---

### leviathan-memory

**Location:** `crates/memory/`
**Purpose:** Memory management and allocation
**Responsibility:**
- Allocation strategies
- Memory pools
- Arena allocators
- Memory diagnostics

**Dependencies:** leviathan-core, leviathan-protocol
**Dependents:** apps requiring custom allocation

---

### leviathan-engine-binding

**Location:** `crates/engine-binding/`
**Purpose:** Engine abstraction trait
**Responsibility:**
- Engine trait definition
- Engine-agnostic types
- Capability queries
- Engine lifecycle

**Dependencies:** leviathan-core, leviathan-protocol
**Dependents:** adapters, apps using engine

---

## Adapter Crates

### leviathan-engene-adapter

**Location:** `adapters/engene/`
**Purpose:** ENGENE engine adapter
**Responsibility:**
- Engine type mapping
- Engine API wrapping
- Engine-specific optimizations
- Engine lifecycle integration

**Dependencies:** leviathan-engine-binding, engene (external)
**Dependents:** Apps using ENGENE

---

## Application Crates

### leviathan-init

**Location:** `apps/init/`
**Purpose:** Platform and project initialization
**Core Responsibility:** Bootstrap new Leviathan projects and configurations

---

### leviathan-contracts

**Location:** `apps/contracts/`
**Purpose:** Contract verification and management
**Core Responsibility:** Validate protocol compliance across components

---

### leviathan-schedule

**Location:** `apps/schedule/`
**Purpose:** Task scheduling and execution
**Core Responsibility:** Schedule and run tasks with configurable policies

---

### leviathan-storage

**Location:** `apps/storage/`
**Purpose:** Data storage and retrieval
**Core Responsibility:** Persistent and transient storage operations

---

### leviathan-trace

**Location:** `apps/trace/`
**Purpose:** Tracing and diagnostics
**Core Responsibility:** Runtime tracing, profiling, and diagnostics

---

### leviathan-bench

**Location:** `apps/bench/`
**Purpose:** Benchmarking and performance testing
**Core Responsibility:** Run and manage performance benchmarks

---

### leviathan-alloc

**Location:** `apps/alloc/`
**Purpose:** Memory allocation management
**Core Responsibility:** Configure and monitor allocation strategies

---

### leviathan-laws

**Location:** `apps/laws/`
**Purpose:** Law compliance verification
**Core Responsibility:** Verify architectural law compliance

---

### leviathan-determinism

**Location:** `apps/determinism/`
**Purpose:** Determinism verification
**Core Responsibility:** Ensure deterministic behavior across runs

---

### leviathan-bridge

**Location:** `apps/bridge/`
**Purpose:** External system bridges
**Core Responsibility:** Interface with external systems and protocols

---

## Dependency Graph

```
                    core
                      │
                      ▼
                 protocol
                      │
           ┌──────────┼──────────┐
           ▼          ▼          ▼
        config     router    engine-binding
           │          │          │
           ▼          ▼          ▼
         shell      hints     adapters
           │          │          │
           └──────────┼──────────┘
                      ▼
                     apps
                      │
                      ▼
                    macros
```

---

## Responsibility Matrix

| Component | Protocol | Config | Shell | Hints | Engine |
|-----------|----------|--------|-------|-------|--------|
| core      | uses     | uses   | -     | -     | -      |
| protocol  | defines  | -      | -     | -     | -      |
| config    | uses     | manages| -     | -     | -      |
| shell     | uses     | uses   | manages| uses | -      |
| hints     | uses     | uses   | uses  | manages| -     |
| router    | uses     | uses   | uses  | -     | -      |
| engine-binding | defines | - | - | - | abstracts |
| adapters  | uses     | uses   | -     | -     | implements |
| apps      | uses     | uses   | uses  | uses  | uses    |

---

## Boundary Definitions

### Core Boundary

**What can cross:** Protocols, config, errors
**What cannot cross:** Engine types, app-specific logic, runtime state

### Adapter Boundary

**What can cross:** Engine-binding trait, protocols
**What cannot cross:** Core internals, app internals

### App Boundary

**What can cross:** Protocols, shell commands, hints
**What cannot cross:** Other app internals, adapter internals

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Platform Overview | 15% | Diagram created |
| Core Crates | 15% | Inventory complete |
| Adapter Crates | 10% | ENGENE defined |
| App Crates | 10% | Names listed |
| Dependency Graph | 15% | Core relationships mapped |
| Responsibility Matrix | 10% | Structure defined |
| Boundary Definitions | 15% | Rules outlined |

**Overall: 15%** — Structure mapped, details pending

---

## References

- [LEVIATHAN_00_VISION.md](LEVIATHAN_00_VISION.md) — Platform vision
- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — Architectural laws
- [LEVIATHAN_04_ADAPTER_BOUNDARY.md](LEVIATHAN_04_ADAPTER_BOUNDARY.md) — Adapter details
