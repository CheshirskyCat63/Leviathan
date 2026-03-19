# HINT_PROTOCOL_SPEC

**Document Type:** Specification
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Complete specification of the Hint Protocol.

---

## Protocol Version

```
VERSION: 1.0.0
```

---

## Request Format

```rust
struct HintRequest {
    /// Partial command typed by user
    partial_command: String,
    
    /// Current cursor position
    cursor_position: usize,
    
    /// Current app context (if determined)
    app_context: Option<String>,
    
    /// Maximum hints to return
    limit: usize,
}
```

---

## Response Format

```rust
struct HintResponse {
    /// List of hints
    hints: Vec<Hint>,
    
    /// Response metadata
    metadata: HintMetadata,
}

struct Hint {
    /// Display text
    text: String,
    
    /// Text to insert on accept
    completion: String,
    
    /// Short description
    description: String,
    
    /// Hint category
    category: HintCategory,
    
    /// Priority (0-255, higher = more relevant)
    priority: u8,
}

enum HintCategory {
    Command,
    Parameter,
    Value,
    History,
    Error,
}

struct HintMetadata {
    /// Time to generate hints (ms)
    generation_time_ms: f64,
    
    /// Total hints available
    total_available: usize,
    
    /// Hints returned
    returned: usize,
}
```

---

## Provider Interface

```rust
trait HintProvider: Send + Sync {
    /// Generate hints for context
    fn provide(&self, context: &HintContext) -> Vec<Hint>;
    
    /// Provider priority
    fn priority(&self) -> u8;
    
    /// Provider name
    fn name(&self) -> &str;
}
```

---

## Context Types

```rust
enum HintContext {
    /// Typing app name
    AppName,
    
    /// Typing object name within app
    ObjectName { app: String },
    
    /// Typing action name within object
    ActionName { app: String, object: String },
    
    /// Typing value
    Value { app: String, object: String, action: String },
    
    /// After space trigger
    AfterSpace { partial: String },
}
```

---

## Performance Requirements

| Metric | Target | Maximum |
|--------|--------|---------|
| Hint generation | 10ms | 50ms |
| Hint sorting | 1ms | 5ms |
| Total response | 20ms | 90ms |

---

## Document Status

**Overall: 15%** — Protocol defined, types enumerated
