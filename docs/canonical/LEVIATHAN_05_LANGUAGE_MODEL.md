# LEVIATHAN_05_LANGUAGE_MODEL

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define the Leviathan Shell Language: syntax, token model, semantics, and design rationale.

---

## What This Document Must Contain

1. Syntax specification
2. Token model
3. Command semantics
4. Variable and task model
5. Design rationale
6. Error handling
7. Extensibility

---

## Why This Document Exists

A unified language across 10 apps requires a clear specification. Without it, each app drifts into its own syntax, breaking the "unified rhythm" law.

---

## Language Philosophy

### Core Principles

1. **Minimal keystrokes** — Every character earns its place
2. **Minimal cognitive load** — Patterns are consistent and predictable
3. **No mandatory fancy symbols** — ASCII-only core syntax
4. **Dot-chain navigation** — Hierarchy through dots, not slashes
5. **Space for expansion** — Space triggers hints, not syntax

---

## Syntax Specification

### Root Trigger

**Character:** `-`

**Purpose:** Distinguish Leviathan commands from other shell commands

**Rationale:** Single character, easy to type, visually distinct

**Examples:**
```
-var.seed.set.42
-task.smoke.run
-trace.run.60
```

---

### Primary Syntax: Dot-Chain

**Pattern:** `-app.object.action.value`

**Components:**
```
-          Root trigger
app        Application name
object     Object/entity within app
action     Operation to perform
value      Parameter(s) for operation
```

**Examples:**
```
-var.seed.set.42        → Set seed to 42
-var.seed.get           → Get current seed
-task.smoke.run         → Run smoke test
-trace.run.60           → Run trace for 60 seconds
-laws.verify            → Verify law compliance
```

---

### Token Model (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

**10 Canonical Tokens:**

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

**Token Grammar:**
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

### Contextual Expansion

**Trigger:** Space character

**Purpose:** Activate hint system for current context

**Behavior:**
1. User types partial command
2. User presses space
3. Hint system activates
4. Contextual hints displayed
5. User selects or continues typing

**Examples:**
```
User types: -var seed
System shows hints:
  set<value>    Set seed value
  get            Get current seed
  reset          Reset to default
```

```
User types: -task smoke
System shows hints:
  run            Run smoke test
  status         Show smoke test status
  clear          Clear smoke test results
```

---

## Command Semantics

### Command Types

#### Set Commands

**Pattern:** `-app.object.set.value`

**Semantics:** Assign value to object

**Examples:**
```
-var.seed.set.42
-storage.path.set."/data/leviathan"
-schedule.interval.set.5000
```

#### Get Commands

**Pattern:** `-app.object.get`

**Semantics:** Retrieve current value

**Examples:**
```
-var.seed.get
-storage.path.get
-schedule.interval.get
```

#### Action Commands

**Pattern:** `-app.object.action`

**Semantics:** Execute operation

**Examples:**
```
-task.smoke.run
-trace.start
-bench.execute
-laws.verify
```

#### Query Commands

**Pattern:** `-app.query.criteria`

**Semantics:** Search or filter

**Examples:**
```
-contracts.find.broken
-storage.list.all
-trace.show.last
```

---

### Variable Model

**Namespace:** `var`

**Purpose:** Runtime variables accessible across apps

**Operations:**
```
var.<name>.set.<value>    Set variable
var.<name>.get            Get variable value
var.<name>.delete         Delete variable
var.list                  List all variables
```

**Examples:**
```
-var.seed.set.42
-var.threshold.set.0.95
-var.mode.set."production"
-var.seed.get
-var.list
```

---

### Task Model

**Namespace:** `task`

**Purpose:** Define and execute tasks

**Operations:**
```
task.<name>.run           Execute task
task.<name>.status        Get task status
task.<name>.cancel        Cancel running task
task.<name>.schedule.<when> Schedule task
task.list                 List all tasks
```

**Examples:**
```
-task.smoke.run
-task.bench.run
-task.cleanup.schedule."0 2 * * *"
-task.list
```

---

## Design Rationale

### Why Dot-Chain?

1. **Familiar pattern** — Used in OOP, config files, URLs
2. **Hierarchical clarity** — Each dot descends one level
3. **Easy to parse** — Simple tokenization
4. **Easy to type** — Dot is on home row
5. **Easy to read** — Visual separation of components

### Why Single Root Trigger?

1. **Minimal keystroke** — One character to enter Leviathan mode
2. **Clear boundary** — Unambiguous start of command
3. **Script-friendly** — Easy to embed in other scripts
4. **No collision** — Rarely conflicts with other CLI tools

### Why Space for Expansion?

1. **Natural pause** — User naturally pauses to think
2. **No syntax overhead** — Space doesn't add characters to command
3. **Context awareness** — System can provide relevant hints
4. **Progressive disclosure** — Beginners get help, experts skip

### Why No Heavy Punctuation?

1. **Keyboard independence** — Works on any keyboard layout
2. **Accessibility** — No need for special characters
3. **Script-friendly** — Easy to generate and parse
4. **Readability** — Less visual noise

---

## Error Handling

### Syntax Errors

**Detection:** At parse time

**Message Format:**
```
Syntax error at position <pos>: <description>
Expected: <expected>
Got: <actual>
```

**Example:**
```
> -var..set.42
Syntax error at position 5: Empty segment
Expected: identifier
Got: '.'
```

### Semantic Errors

**Detection:** At execution time

**Message Format:**
```
Error: <error_type>
Message: <message>
Context: <context>
Suggestion: <suggestion>
```

**Example:**
```
> -var.seed.set.abc
Error: TypeMismatch
Message: Expected integer, got string
Context: var.seed.set
Suggestion: Use integer value, e.g., -var.seed.set.42
```

---

## Extensibility

### App-Specific Commands

Each app defines its own command namespace:

```
-app.<object>.<action>.<value>
```

**Requirements:**
1. Follow dot-chain pattern
2. Use consistent verb set (set, get, run, etc.)
3. Document all commands
4. Provide hints for all commands

### Standard Verbs (Canonical)

**Source:** [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md)

**7 Standard Verbs:**

| Verb | Meaning | Example |
|------|---------|---------|
| `get` | Retrieve value | `-var.seed.get` |
| `set` | Assign value | `-var.seed.set.42` |
| `run` | Execute operation | `-bench.run.shell_parse` |
| `list` | Enumerate items | `-contracts.list` |
| `delete` | Remove item | `-storage.key.delete.foo` |
| `clear` | Remove all items | `-storage.clear` |
| `status` | Query state | `-trace.status` |

**5 Common Verbs:**

| Verb | Meaning | Apps |
|------|---------|------|
| `start` | Begin operation | trace, schedule |
| `stop` | End operation | trace, schedule |
| `verify` | Check validity | contracts, laws, determinism |
| `export` | Output data | trace, bench, storage |
| `reset` | Return to default | var, storage, schedule |

**Custom Verbs:** Must be documented, must follow naming conventions.

**Example:**
```
-contracts.validate.all    // 'validate' is custom verb
-trace.export.json         // 'export' is common verb
```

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

## Arrow Navigation Model

### Navigation Keys

| Key | Action |
|-----|--------|
| ↑ | Previous command in history |
| ↓ | Next command in history |
| ← | Move cursor left |
| → | Move cursor right |
| Tab | Accept current hint |
| Enter | Execute command |

### Hint Navigation

| Key | Action |
|-----|--------|
| ↑ | Previous hint |
| ↓ | Next hint |
| Tab | Accept selected hint |
| Esc | Dismiss hints |
| Enter | Accept hint and execute |

---

## Destructive Action Safety

### Confirmation Required

Actions that modify or delete data require confirmation:

```
> -storage.clear.all
⚠ This will delete all data. Confirm? (y/n): _
```

### Dry-Run Mode

Preview changes before execution:

```
> -storage.clear.all --dry-run
Would delete 42 files, 3 directories
Run without --dry-run to execute
```

### Undo Support

Some actions support undo:

```
> -var.seed.set.42
Previous value: 123
> -undo
var.seed restored to 123
```

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Syntax Specification | 20% | Core syntax defined |
| Token Model | 15% | Tokens enumerated |
| Command Semantics | 15% | Types defined |
| Variable Model | 15% | Operations defined |
| Task Model | 15% | Operations defined |
| Design Rationale | 20% | Rationale documented |
| Error Handling | 15% | Format defined |
| Extensibility | 10% | Mechanism outlined |

**Overall: 15%** — Language model defined, details pending

---

## References

- [LEVIATHAN_06_SHELL_AND_HINTS.md](LEVIATHAN_06_SHELL_AND_HINTS.md) — Shell implementation
- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — LAW-09: Unified CLI Rhythm
- [LEVIATHAN_07_PERF_BUDGET.md](LEVIATHAN_07_PERF_BUDGET.md) — Overhead requirements
