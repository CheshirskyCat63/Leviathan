# SHELL_LANGUAGE_SPEC

**Document Type:** Specification
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Complete specification of the Leviathan Shell Language.

---

## Grammar

```
program         ::= command_list
command_list    ::= command (newline command)*
command         ::= trigger chain
trigger         ::= '-'
chain           ::= segment ('.' segment)*
segment         ::= identifier | literal
identifier      ::= [a-zA-Z_][a-zA-Z0-9_]*
literal         ::= integer | float | string | boolean
integer         ::= [0-9]+
float           ::= [0-9]+ '.' [0-9]+
string          ::= '"' [^"]* '"' | "'" [^']* "'"
boolean         ::= 'true' | 'false'
newline         ::= '\n' | '\r\n'
```

---

## Token Types

| Token | Pattern | Example |
|-------|---------|---------|
| TRIGGER | `-` | `-` |
| DOT | `.` | `.` |
| IDENT | `[a-zA-Z_][a-zA-Z0-9_]*` | `var`, `seed` |
| INT | `[0-9]+` | `42`, `100` |
| FLOAT | `[0-9]+\.[0-9]+` | `3.14`, `0.5` |
| STRING | `"[^"]*"` or `'[^']*'` | `"hello"`, `'world'` |
| BOOL | `true` or `false` | `true`, `false` |
| SPACE | ` ` | ` ` |

---

## Semantic Rules

### 1. Command Structure

```
-app.object.action.value
│   │      │      │
│   │      │      └─ Parameter (optional)
│   │      └──────── Action verb
│   └─────────────── Target object
└─────────────────── Application namespace
```

### 2. Verb Conventions

| Verb | Semantics | Example |
|------|-----------|---------|
| set | Assign value | `-var.seed.set.42` |
| get | Retrieve value | `-var.seed.get` |
| run | Execute operation | `-task.smoke.run` |
| list | Enumerate items | `-storage.list` |
| delete | Remove item | `-storage.delete.key` |
| clear | Remove all | `-storage.clear` |
| create | Create new | `-alloc.pool.create.main.1024` |
| export | Export data | `-trace.export.json` |

### 3. Space Semantics

- Space is NOT part of command syntax
- Space triggers contextual hint expansion
- Space after command allows raw value input

---

## Error Codes

| Code | Description | Example |
|------|-------------|---------|
| E001 | Empty segment | `-var..set.42` |
| E002 | Invalid identifier | `-var.123.set` |
| E003 | Unterminated string | `-var.set."hello` |
| E004 | Unknown app | `-unknown.app.run` |
| E005 | Unknown object | `-var.unknown.run` |
| E006 | Unknown action | `-var.seed.unknown` |
| E007 | Invalid value type | `-var.seed.set.abc` |
| E008 | Missing required value | `-var.seed.set` |

---

## Document Status

**Overall: 15%** — Grammar defined, tokens enumerated
