# LEVIATHAN_VOCABULARY_FREEZE

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Implementation Leads

---

## Purpose

This document freezes the vocabulary of Leviathan. No changes to this vocabulary are permitted without formal architecture review and version bump.

**This is a freeze. No flexibility. No "maybe later".**

---

## FROZEN APP LIST

### Canonical Apps (10)

| Index | Name | Namespace | Purpose |
|-------|------|-----------|---------|
| 1 | init | `init` | Platform and project initialization |
| 2 | contracts | `contracts` | Protocol compliance verification |
| 3 | schedule | `schedule` | Task scheduling and execution |
| 4 | storage | `storage` | Key-value storage |
| 5 | trace | `trace` | Runtime tracing and diagnostics |
| 6 | bench | `bench` | Performance benchmarking |
| 7 | alloc | `alloc` | Memory allocation management |
| 8 | laws | `laws` | Architecture law verification |
| 9 | determinism | `determinism` | Determinism verification |
| 10 | bridge | `bridge` | External system bridges |

### App Naming Rules

1. **Lowercase only** — `init`, not `Init` or `INIT`
2. **Single word** — No hyphens, underscores, or spaces
3. **No abbreviations** — Use `contracts`, not `ctr` or `contract`
4. **Noun form** — Apps are things, not actions
5. **No overlap** — Each app has unique namespace

### Forbidden App Names

These names are forbidden:

| Forbidden | Reason |
|-----------|--------|
| `core` | Reserved for crate |
| `protocol` | Reserved for crate |
| `shell` | Reserved for crate |
| `router` | Reserved for crate |
| `hints` | Reserved for crate |
| `config` | Reserved for crate |
| `cli` | Reserved for crate |
| `memory` | Reserved for crate |
| `engine` | Reserved for concept |
| `adapter` | Reserved for concept |
| `app` | Reserved for category |
| `task` | Reserved for schedule objects |
| `var` | Reserved for variable namespace |
| `all` | Reserved for queries |
| `list` | Reserved for action |
| `help` | Reserved for command |
| `version` | Reserved for command |
| `quit` | Reserved for command |
| `exit` | Reserved for command |

### App Expansion Rules

**Adding a new app requires:**

1. Architecture review
2. Justification document
3. V1.0 release block (no new apps before v1.0)
4. All 10 existing apps complete
5. This document updated with version bump

**No new apps until v2.0.**

---

## FROZEN OBJECT LIST

### Per-App Objects

#### init Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| project | `init.project` | Initialize new project |
| config | `init.config` | Initialize configuration |

**No other objects permitted.**

---

#### contracts Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| verify | `contracts.verify` | Verify all contracts |
| list | `contracts.list` | List registered contracts |
| find | `contracts.find` | Find specific contract |

**No other objects permitted.**

---

#### schedule Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| task | `schedule.task` | Task management |
| list | `schedule.list` | List scheduled tasks |

**No other objects permitted.**

---

#### storage Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| key | `storage.key` | Key operations |
| path | `storage.path` | Storage path |
| list | `storage.list` | List stored items |

**No other objects permitted.**

---

#### trace Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| run | `trace.run` | Run trace session |
| status | `trace.status` | Trace status |
| export | `trace.export` | Export trace data |

**No other objects permitted.**

---

#### bench Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| run | `bench.run` | Run benchmark |
| list | `bench.list` | List benchmarks |
| compare | `bench.compare` | Compare results |

**No other objects permitted.**

---

#### alloc Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| pool | `alloc.pool` | Pool management |
| strategy | `alloc.strategy` | Allocation strategy |
| stats | `alloc.stats` | Allocation statistics |

**No other objects permitted.**

---

#### laws Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| verify | `laws.verify` | Verify law compliance |
| list | `laws.list` | List laws |
| explain | `laws.explain` | Explain law |

**No other objects permitted.**

---

#### determinism Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| seed | `determinism.seed` | Seed management |
| verify | `determinism.verify` | Verify determinism |
| record | `determinism.record` | Record execution |

**No other objects permitted.**

---

#### bridge Objects

| Object | Namespace | Purpose |
|--------|-----------|---------|
| connect | `bridge.connect` | Connect to external |
| status | `bridge.status` | Bridge status |
| list | `bridge.list` | List bridges |

**No other objects permitted.**

---

## FROZEN ACTION LIST

### Standard Actions (7)

These actions apply across all apps where semantically meaningful:

| Action | Meaning | Example |
|--------|---------|---------|
| `get` | Retrieve current value | `-var.seed.get` |
| `set` | Assign value | `-var.seed.set.42` |
| `run` | Execute operation | `-bench.run.shell_parse` |
| `list` | Enumerate items | `-contracts.list` |
| `delete` | Remove item | `-storage.key.delete.foo` |
| `clear` | Remove all items | `-storage.clear` |
| `status` | Query state | `-trace.status` |

### Common Actions (5)

These actions apply to multiple apps:

| Action | Meaning | Apps |
|--------|---------|------|
| `start` | Begin operation | trace, schedule |
| `stop` | End operation | trace, schedule |
| `verify` | Check validity | contracts, laws, determinism |
| `export` | Output data | trace, bench, storage |
| `reset` | Return to default | var, storage, schedule |

### App-Specific Actions

Actions unique to specific apps:

| App | Action | Meaning |
|-----|--------|---------|
| init | `create` | Create new item |
| schedule | `cancel` | Cancel task |
| schedule | `schedule` | Schedule task |
| storage | `exists` | Check existence |
| bench | `compare` | Compare baselines |
| alloc | `configure` | Configure allocator |
| bridge | `connect` | Establish connection |
| bridge | `disconnect` | Close connection |

### Forbidden Actions

These actions are forbidden:

| Forbidden | Reason |
|-----------|--------|
| `do` | Too vague |
| `execute` | Use `run` instead |
| `make` | Too vague |
| `perform` | Too vague |
| `process` | Too vague |
| `handle` | Too vague |
| `update` | Use `set` instead |
| `change` | Use `set` instead |
| `modify` | Use `set` instead |
| `remove` | Use `delete` instead |
| `destroy` | Use `delete` instead |
| `kill` | Use `stop` or `cancel` instead |
| `abort` | Use `cancel` instead |
| `init` | Conflicts with app name |
| `load` | Implies hidden state |
| `save` | Implies hidden state |
| `reload` | Implies hidden state |
| `refresh` | Too vague |
| `sync` | Implies background work |
| `flush` | Implies hidden buffers |

---

## FROZEN TOKEN SET

### Canonical Tokens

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
| SPACE | ` ` | Context trigger |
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

### Forbidden Token Forms

| Forbidden | Reason |
|-----------|--------|
| `:` | Colon separator |
| `::` | C++ style |
| `/` as separator | Use `.` instead |
| `\\` | Windows path in command |
| `|` | Pipe in command |
| `&` | Background operator |
| `;` | Command separator |
| `$` | Variable prefix (use `-var.name.get`) |
| `@` | Reference prefix |
| `#` | Comment in command |
| `!` | History expansion |
| `*` | Wildcard |
| `?` | Single char wildcard |
| `[` `]` | Array syntax |
| `{` `}` | Object syntax |
| `(` `)` | Grouping |
| `<` `>` | Redirection |
| `+` | Prefix operator |
| `=` | Assignment (use `.` and `set`) |

---

## FROZEN NAMESPACE RULES

### Namespace Hierarchy

```
<app>.<object>.<action>.<value>
  │       │        │       │
  │       │        │       └── Optional parameter
  │       │        └────────── Operation to perform
  │       └─────────────────── Entity within app
  └─────────────────────────── Application name
```

### Reserved Namespaces

| Namespace | Purpose |
|-----------|---------|
| `var` | Runtime variables |
| `sys` | System information (future) |
| `help` | Help system |
| `debug` | Debug commands (dev only) |

### Namespace Rules

1. **No nested namespaces** — Maximum depth: `app.object.action.value`
2. **No namespace aliasing** — Each namespace has one path
3. **No dynamic namespaces** — All namespaces known at compile time
4. **No namespace collision** — Each path resolves to one handler

---

## FROZEN VALUE TYPES

### Built-in Types

| Type | Syntax | Examples |
|------|--------|----------|
| Integer | `[0-9]+` | `0`, `42`, `-17` |
| Float | `[0-9]+\.[0-9]+` | `3.14`, `0.5`, `-2.7` |
| String | `"..."` or `'...'` | `"hello"`, `'world'` |
| Boolean | `true` or `false` | `true`, `false` |
| Path | `/[^ ]*` | `/path/to/file` |

### Type Coercion Rules

| From | To | Rule |
|------|-----|------|
| Integer | Float | Automatic |
| String | Integer | Parse, error if invalid |
| String | Float | Parse, error if invalid |
| String | Boolean | "true"/"false" only |
| Integer | String | Not automatic, use format |
| Float | Integer | Truncate, warn on loss |

### Forbidden Types

| Forbidden | Reason |
|-----------|--------|
| Null | Use Option<T> internally, no null literal |
| Undefined | Not applicable |
| NaN | Not applicable |
| Infinity | Not applicable |
| Complex | Not needed |
| BigInt | Not needed (i64 sufficient) |
| Decimal | Not needed (f64 sufficient) |
| Date | Use string with format |
| Time | Use string with format |
| DateTime | Use string with format |
| UUID | Use string with format |
| Binary | Use base64 string |
| Array | Use multiple values |
| Object | Use multiple commands |

---

## FROZEN ERROR CODES

### Exit Codes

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

### Error Categories

| Category | Prefix | Examples |
|----------|--------|----------|
| Parse | `E_PARSE_` | Invalid syntax, unexpected token |
| Resolve | `E_RESOLVE_` | Unknown app, object, action |
| Type | `E_TYPE_` | Type mismatch, invalid value |
| Runtime | `E_RUNTIME_` | Execution failed, timeout |
| Resource | `E_RESOURCE_` | Out of memory, disk full |
| Permission | `E_PERM_` | Access denied, readonly |
| State | `E_STATE_` | Invalid state, conflict |
| External | `E_EXTERNAL_` | Network error, engine error |

---

## FROZEN CONFIGURATION KEYS

### Global Config Keys

| Key | Type | Default |
|-----|------|---------|
| `leviathan.version` | String | Current version |
| `leviathan.log_level` | String | `info` |
| `leviathan.history_size` | Integer | `1000` |
| `leviathan.hint_enabled` | Boolean | `true` |
| `leviathan.hint_timeout_ms` | Integer | `50` |

### Per-App Config Keys

| App | Key | Type | Default |
|-----|-----|------|---------|
| storage | `storage.backend` | String | `memory` |
| storage | `storage.path` | Path | `.leviathan/storage` |
| storage | `storage.cache_size` | Integer | `1000` |
| trace | `trace.buffer_size` | Integer | `10000` |
| schedule | `schedule.max_tasks` | Integer | `10000` |

---

## EXPANSION RULES

### Adding New Vocabulary

**Before v1.0:** Not permitted.

**After v1.0:**

1. Document justification
2. Architecture review
3. This document updated
4. Minor version bump for new action
5. Major version bump for new app

### Deprecation Rules

1. Mark as deprecated in docs
2. Support for 2 major versions
3. Remove in 3rd major version
4. Update this document

---

## VIOLATION CONSEQUENCES

Any violation of this freeze:

1. PR rejected
2. Architecture review required
3. Redesign if necessary
4. No exceptions

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| App List | 100% | Frozen |
| Object List | 100% | Frozen |
| Action List | 100% | Frozen |
| Token Set | 100% | Frozen |
| Namespace Rules | 100% | Frozen |
| Value Types | 100% | Frozen |
| Error Codes | 100% | Frozen |
| Config Keys | 100% | Frozen |
| Expansion Rules | 100% | Frozen |

**Overall: 100%** — Vocabulary frozen, no changes permitted without version bump
