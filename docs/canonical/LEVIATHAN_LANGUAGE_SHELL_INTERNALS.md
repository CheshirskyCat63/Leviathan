# LEVIATHAN_LANGUAGE_SHELL_INTERNALS

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Architecture
**Audience:** Senior Systems Engineers, Language Designers

---

## LANGUAGE DESIGN

### Grammar Specification

```
Program         ::= CommandList
CommandList     ::= Command (Newline Command)*
Command         ::= Trigger Chain
Trigger         ::= '-'
Chain           ::= Segment ('.' Segment)*
Segment         ::= Identifier | Literal | VariableRef
Identifier      ::= [a-zA-Z_][a-zA-Z0-9_]*
Literal         ::= Integer | Float | String | Boolean | Path
Integer         ::= [0-9]+
Float           ::= [0-9]+ '.' [0-9]+
String          ::= '"' StringContent '"' | "'" StringContent "'"
StringContent   ::= ([^"\\] | EscapeSeq)*
EscapeSeq       ::= '\\' ['"\\nrt]
Boolean         ::= 'true' | 'false'
Path            ::= '/' [^ \t\n]+
VariableRef     ::= '$' Identifier
Newline         ::= '\n' | '\r\n'
Space           ::= ' '
```

---

### Token Model

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Structural
    Trigger,                    // '-'
    Dot,                        // '.'
    Space,                      // ' '
    Newline,                    // '\n' or '\r\n'
    
    // Identifiers
    Identifier(String),         // 'var', 'seed', 'set'
    
    // Literals
    Integer(i64),               // '42', '-10'
    Float(f64),                 // '3.14', '-0.5'
    String(String),             // '"hello"', "'world'"
    Boolean(bool),              // 'true', 'false'
    Path(String),               // '/path/to/file'
    
    // Variables
    VariableRef(String),        // '$var_name'
    
    // Special
    Eof,                        // End of input
    Error(String),              // Lexical error
}
```

---

### Token Location

```rust
#[derive(Debug, Clone)]
pub struct LocatedToken {
    pub token: Token,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Clone)]
pub struct Position {
    pub offset: usize,    // Byte offset in input
    pub line: usize,      // 1-indexed line number
    pub column: usize,    // 1-indexed column number
}
```

---

### AST Model

```rust
#[derive(Debug, Clone)]
pub enum AstNode {
    Program {
        commands: Vec<Command>,
    },
    
    Command {
        trigger: Span,
        chain: Vec<ChainSegment>,
    },
    
    ChainSegment {
        segment: Segment,
        dot: Option<Span>,
    },
}

#[derive(Debug, Clone)]
pub enum Segment {
    Identifier(String),
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Path(String),
    VariableRef(String),
}
```

---

## PARSER ARCHITECTURE

### Parser Pipeline

```
Input String
     │
     ▼
┌─────────────┐
│   LEXER     │ ← Character-by-character scan
└─────┬───────┘
      │ Token Stream
      ▼
┌─────────────┐
│  TOKENIZER  │ ← Group tokens into segments
└─────┬───────┘
      │ Token Groups
      ▼
┌─────────────┐
│ AST BUILDER │ ← Build abstract syntax tree
└─────┬───────┘
      │ AST
      ▼
┌─────────────┐
│ VALIDATOR   │ ← Validate structure
└─────┬───────┘
      │ Validated AST
      ▼
   Command
```

---

### Lexer Implementation

**Strategy:** Hand-written recursive descent

**Rationale:**
- No external parser generator dependency
- Better error recovery
- More control over performance
- Easier to add language extensions

**State Machine:**

```
┌─────────────────────────────────────────────────────────┐
│                    LEXER STATE                          │
├─────────────────────────────────────────────────────────┤
│                                                          │
│  ┌─────────┐   '-'   ┌─────────┐   '.'   ┌─────────┐   │
│  │  START  │────────►│TRIGGER  │────────►│  DOT    │   │
│  └─────────┘         └─────────┘         └─────────┘   │
│       │                   │                   │         │
│       │ [a-zA-Z_]         │ [a-zA-Z_]         │         │
│       ▼                   ▼                   ▼         │
│  ┌─────────┐         ┌─────────┐         ┌─────────┐   │
│  │IDENTIFIER│        │IDENTIFIER│        │IDENTIFIER│  │
│  └─────────┘         └─────────┘         └─────────┘   │
│       │                   │                   │         │
│       │ [0-9]             │ [0-9]             │         │
│       ▼                   ▼                   ▼         │
│  ┌─────────┐         ┌─────────┐         ┌─────────┐   │
│  │INTEGER  │         │INTEGER  │         │INTEGER  │   │
│  └─────────┘         └─────────┘         └─────────┘   │
│       │                   │                   │         │
│       │ '.'               │                   │         │
│       ▼                   │                   │         │
│  ┌─────────┐             │                   │         │
│  │ FLOAT   │             │                   │         │
│  └─────────┘             │                   │         │
│                          │                   │         │
│       '"' / "'"          │                   │         │
│       ▼                  │                   │         │
│  ┌─────────┐             │                   │         │
│  │ STRING  │             │                   │         │
│  └─────────┘             │                   │         │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

---

### Error Recovery

**Strategy:** Skip to next safe point

**Safe Points:**
- Newline
- Trigger character
- End of input

**Error Types:**

```rust
#[derive(Debug, Clone)]
pub enum ParseError {
    UnexpectedToken {
        expected: Vec<TokenKind>,
        found: Token,
        span: Span,
    },
    
    UnterminatedString {
        start: Span,
    },
    
    InvalidEscapeSequence {
        sequence: String,
        span: Span,
    },
    
    EmptySegment {
        span: Span,
    },
    
    InvalidIdentifier {
        name: String,
        span: Span,
    },
    
    NumberOverflow {
        value: String,
        span: Span,
    },
}
```

---

## RESOLVER ARCHITECTURE

### Resolution Pipeline

```
AST
 │
 ▼
┌─────────────────┐
│ SYMBOL RESOLVER │ ← Resolve identifiers to symbols
└────────┬────────┘
         │ Resolved AST
         ▼
┌─────────────────┐
│ TYPE CHECKER    │ ← Infer and check types
└────────┬────────┘
         │ Typed AST
         ▼
┌─────────────────┐
│ COMMAND BINDER  │ ← Bind to command handlers
└────────┬────────┘
         │ Command
         ▼
    Execution
```

---

### Symbol Table

```rust
pub struct SymbolTable {
    // Variables
    variables: HashMap<String, VariableInfo>,
    
    // Commands
    commands: HashMap<String, CommandInfo>,
    
    // Apps
    apps: HashMap<String, AppInfo>,
    
    // Scopes (for future extensions)
    scopes: Vec<Scope>,
}

pub struct VariableInfo {
    pub name: String,
    pub type_: Type,
    pub value: Option<Value>,
    pub mutable: bool,
    pub span: Span,
}

pub struct CommandInfo {
    pub name: String,
    pub app: String,
    pub object: String,
    pub action: String,
    pub signature: CommandSignature,
    pub handler: HandlerRef,
}

pub struct AppInfo {
    pub name: String,
    pub objects: HashMap<String, ObjectInfo>,
    pub hint_provider: HintProviderRef,
}
```

---

### Type Inference

**Types:**

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    // Primitives
    Integer,
    Float,
    String,
    Boolean,
    Path,
    
    // Compound
    List(Box<Type>),
    Map(Box<Type>, Box<Type>),
    
    // Special
    Any,          // Unknown type
    Void,         // No return value
    Command,      // Command reference
    Variable,     // Variable reference
}
```

**Inference Rules:**

```
1. Literals have known types:
   42        → Integer
   3.14      → Float
   "hello"   → String
   true      → Boolean

2. Variables have declared or inferred types:
   $var      → Type from symbol table

3. Command parameters infer from signature:
   -var.seed.set.42
     app: String = "var"
     object: String = "seed"
     action: String = "set"
     value: Integer = 42 (must match signature)

4. Type mismatches are errors:
   -var.seed.set."abc"  // Error: expected Integer, got String
```

---

### Command Binding

```rust
pub struct CommandBinder {
    router: Router,
    type_checker: TypeChecker,
}

impl CommandBinder {
    pub fn bind(&self, ast: &AstNode) -> Result<Command, BindError> {
        match ast {
            AstNode::Command { chain, .. } => {
                // Extract app, object, action, value
                let segments = self.extract_segments(chain)?;
                
                // Find route
                let route = self.router.find(&segments)?;
                
                // Type check
                self.type_checker.check(&route.signature, &segments)?;
                
                // Create command
                Ok(Command {
                    route,
                    arguments: segments.into_iter().skip(3).collect(),
                })
            }
            _ => Err(BindError::InvalidAst),
        }
    }
}
```

---

## HINT SYSTEM PROTOCOL

### Hint Request Flow

```
User Input
     │
     ▼
┌─────────────────┐
│ CONTEXT ANALYZER│ ← Determine context from partial input
└────────┬────────┘
         │ HintContext
         ▼
┌─────────────────┐
│ PROVIDER REGISTRY│ ← Find relevant providers
└────────┬────────┘
         │ Vec<HintProvider>
         ▼
┌─────────────────┐
│ HINT GENERATOR  │ ← Generate hints from providers
└────────┬────────┘
         │ Vec<Hint>
         ▼
┌─────────────────┐
│ PRIORITY SORTER │ ← Sort by priority
└────────┬────────┘
         │ Vec<Hint>
         ▼
┌─────────────────┐
│ POPUP RENDERER  │ ← Render for display
└─────────────────┘
```

---

### Context Analysis

```rust
#[derive(Debug, Clone)]
pub enum HintContext {
    // Typing app name
    AppName {
        partial: String,
    },
    
    // Typing object name within app
    ObjectName {
        app: String,
        partial: String,
    },
    
    // Typing action name within object
    ActionName {
        app: String,
        object: String,
        partial: String,
    },
    
    // Typing value
    Value {
        app: String,
        object: String,
        action: String,
        partial: String,
    },
    
    // After space trigger
    AfterSpace {
        partial: String,
    },
}

pub struct ContextAnalyzer {
    symbol_table: SymbolTable,
}

impl ContextAnalyzer {
    pub fn analyze(&self, input: &str, cursor: usize) -> HintContext {
        let before_cursor = &input[..cursor];
        let tokens = tokenize(before_cursor);
        
        match tokens.len() {
            0 => HintContext::AppName { partial: String::new() },
            1 => HintContext::AppName { partial: tokens[0].clone() },
            2 => HintContext::ObjectName {
                app: tokens[0].clone(),
                partial: tokens[1].clone(),
            },
            3 => HintContext::ActionName {
                app: tokens[0].clone(),
                object: tokens[1].clone(),
                partial: tokens[2].clone(),
            },
            _ => HintContext::Value {
                app: tokens[0].clone(),
                object: tokens[1].clone(),
                action: tokens[2].clone(),
                partial: tokens[3..].join("."),
            },
        }
    }
}
```

---

### Hint Provider Interface

```rust
pub trait HintProvider: Send + Sync {
    /// Generate hints for context
    fn provide(&self, context: &HintContext) -> Vec<Hint>;
    
    /// Provider priority (higher = more relevant)
    fn priority(&self) -> u8;
    
    /// Provider name for debugging
    fn name(&self) -> &str;
    
    /// Whether this provider applies to context
    fn applies(&self, context: &HintContext) -> bool;
}

#[derive(Debug, Clone)]
pub struct Hint {
    /// Display text
    pub text: String,
    
    /// Text to insert on accept
    pub completion: String,
    
    /// Short description
    pub description: String,
    
    /// Hint category
    pub category: HintCategory,
    
    /// Priority within provider
    pub priority: u8,
    
    /// Whether this is a destructive action
    pub destructive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintCategory {
    Command,
    Parameter,
    Value,
    Variable,
    History,
    Error,
}
```

---

### Hint Generation Performance

**Budget:** ≤ 50ms for hint generation

**Strategy:**
1. Cache hint results for common prefixes
2. Limit number of providers queried
3. Early termination when enough hints found
4. Parallel provider queries (optional)

**Cache Structure:**

```rust
pub struct HintCache {
    // LRU cache for prefix → hints
    cache: LruCache<String, Vec<Hint>>,
    
    // Maximum cache size
    max_size: usize,
    
    // TTL for cache entries
    ttl: Duration,
}

impl HintCache {
    pub fn get(&mut self, prefix: &str) -> Option<Vec<Hint>> {
        self.cache.get(prefix).cloned()
    }
    
    pub fn insert(&mut self, prefix: String, hints: Vec<Hint>) {
        self.cache.put(prefix, hints);
    }
}
```

---

## POPUP MODEL

### Popup State Machine

```
┌─────────────────────────────────────────────────────────┐
│                    POPUP STATES                          │
├─────────────────────────────────────────────────────────┤
│                                                          │
│  ┌─────────┐   space   ┌─────────┐                      │
│  │ HIDDEN  │──────────►│ VISIBLE │                      │
│  └─────────┘           └────┬────┘                      │
│       ▲                     │                            │
│       │                     │ keystroke                  │
│       │                     ▼                            │
│       │               ┌─────────┐                        │
│       │               │ UPDATED │                        │
│       │               └────┬────┘                        │
│       │                     │                            │
│       │    esc / accept     │                            │
│       └─────────────────────┘                            │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

---

### Popup Layout

```
┌─────────────────────────────────────────────────────────┐
│                    TERMINAL                              │
│  ┌─────────────────────────────────────────────────┐    │
│  │  -var seed                                       │    │
│  └─────────────────────────────────────────────────┘    │
│  ┌─────────────────────────────────────────────────┐    │
│  │  POPUP                                          │    │
│  │  ┌─────────────────────────────────────────┐    │    │
│  │  │ set<value>    Set seed value            │ ◄── Selected    │
│  │  │ get           Get current seed          │    │    │
│  │  │ reset         Reset to default          │    │    │
│  │  └─────────────────────────────────────────┘    │    │
│  │                                                  │    │
│  │  ↑↓ Navigate  Tab Accept  Esc Dismiss          │    │
│  └─────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────┘
```

---

### Popup Renderer

```rust
pub struct PopupRenderer {
    // Popup position
    position: Position,
    
    // Visible items
    items: Vec<Hint>,
    
    // Selected index
    selected: usize,
    
    // Scroll offset
    scroll_offset: usize,
    
    // Maximum visible items
    max_visible: usize,
}

impl PopupRenderer {
    pub fn render(&self, output: &mut impl Write) -> Result<()> {
        // Move cursor to popup position
        write!(output, "\x1B[{};{}H", self.position.row, self.position.col)?;
        
        // Render items
        for (i, hint) in self.items.iter()
            .skip(self.scroll_offset)
            .take(self.max_visible)
            .enumerate()
        {
            let selected = i + self.scroll_offset == self.selected;
            let prefix = if selected { "► " } else { "  " };
            
            write!(
                output,
                "{}{:20} {}",
                prefix,
                hint.completion,
                hint.description
            )?;
        }
        
        Ok(())
    }
}
```

---

## ARROW NAVIGATION MODEL

### Navigation Keys

| Key | Action | State Change |
|-----|--------|--------------|
| ↑ | Previous hint | `selected = max(0, selected - 1)` |
| ↓ | Next hint | `selected = min(items.len() - 1, selected + 1)` |
| ← | Move cursor left | `cursor = max(0, cursor - 1)` |
| → | Move cursor right | `cursor = min(input.len(), cursor + 1)` |
| Home | Move to start | `cursor = 0` |
| End | Move to end | `cursor = input.len()` |
| Tab | Accept hint | Insert completion, dismiss popup |
| Shift+Tab | Accept hint, keep popup | Insert completion, keep popup |
| Enter | Execute command | Accept hint (if popup) or execute |
| Esc | Dismiss popup | Hide popup |

---

### Navigation State

```rust
pub struct NavigationState {
    // Input buffer
    input: String,
    
    // Cursor position
    cursor: usize,
    
    // History
    history: Vec<String>,
    history_index: Option<usize>,
    
    // Popup
    popup_visible: bool,
    popup_selected: usize,
}

impl NavigationState {
    pub fn handle_key(&mut self, key: KeyEvent) -> Result<Action> {
        match key {
            KeyEvent::Up => {
                if self.popup_visible {
                    self.popup_selected = self.popup_selected.saturating_sub(1);
                    Ok(Action::UpdatePopup)
                } else {
                    self.history_up();
                    Ok(Action::UpdateInput)
                }
            }
            
            KeyEvent::Down => {
                if self.popup_visible {
                    self.popup_selected = (self.popup_selected + 1)
                        .min(self.popup_items.len() - 1);
                    Ok(Action::UpdatePopup)
                } else {
                    self.history_down();
                    Ok(Action::UpdateInput)
                }
            }
            
            KeyEvent::Tab => {
                if self.popup_visible {
                    self.accept_hint();
                    Ok(Action::AcceptHint)
                } else {
                    Ok(Action::None)
                }
            }
            
            KeyEvent::Enter => {
                if self.popup_visible {
                    self.accept_hint();
                    Ok(Action::AcceptHint)
                } else {
                    Ok(Action::Execute)
                }
            }
            
            KeyEvent::Esc => {
                if self.popup_visible {
                    self.popup_visible = false;
                    Ok(Action::DismissPopup)
                } else {
                    Ok(Action::None)
                }
            }
            
            _ => Ok(Action::None),
        }
    }
}
```

---

## VARIABLE MODEL

### Variable Storage

```rust
pub struct VariableStore {
    // Variable data
    variables: HashMap<String, Variable>,
    
    // Variable metadata
    metadata: HashMap<String, VariableMetadata>,
}

pub struct Variable {
    pub name: String,
    pub value: Value,
    pub type_: Type,
    pub mutable: bool,
}

pub struct VariableMetadata {
    pub created_at: Instant,
    pub modified_at: Instant,
    pub access_count: u64,
}

impl VariableStore {
    pub fn set(&mut self, name: &str, value: Value) -> Result<()> {
        let var = self.variables.entry(name.to_string())
            .or_insert(Variable {
                name: name.to_string(),
                value: value.clone(),
                type_: value.type_(),
                mutable: true,
            });
        
        if !var.mutable {
            return Err(Error::ImmutableVariable(name.to_string()));
        }
        
        var.value = value;
        self.metadata.get_mut(name).map(|m| m.modified_at = Instant::now());
        
        Ok(())
    }
    
    pub fn get(&self, name: &str) -> Result<&Value> {
        self.variables.get(name)
            .map(|v| &v.value)
            .ok_or_else(|| Error::UndefinedVariable(name.to_string()))
    }
}
```

---

### Variable Namespacing

```
Variable Naming:
  - Simple:    seed
  - Namespaced: storage.cache_size
  - App-owned:  __app_internal_name (double underscore prefix reserved)

Reserved Namespaces:
  - __leviathan_*  (system variables)
  - __app_*        (app internal)
  - __adapter_*    (adapter internal)
```

---

## TASK MODEL

### Task Definition

```rust
pub struct Task {
    pub id: TaskId,
    pub name: String,
    pub status: TaskStatus,
    pub schedule: Schedule,
    pub handler: TaskHandler,
    pub created_at: Instant,
    pub last_run: Option<Instant>,
    pub next_run: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

pub enum Schedule {
    Immediate,
    Once(Instant),
    Interval(Duration),
    Cron(CronExpression),
}

pub type TaskHandler = Box<dyn FnMut() -> Result<()> + Send + Sync>;
```

---

### Task Scheduler

```rust
pub struct TaskScheduler {
    // Task queue
    queue: BinaryHeap<ScheduledTask>,
    
    // Task registry
    tasks: HashMap<TaskId, Task>,
    
    // Timer wheel for efficient scheduling
    timer_wheel: TimerWheel,
    
    // Worker thread
    worker: Option<JoinHandle<()>>,
}

impl TaskScheduler {
    pub fn schedule(&mut self, task: Task) -> Result<TaskId> {
        let id = task.id;
        let scheduled = ScheduledTask {
            run_at: task.next_run,
            id,
        };
        
        self.tasks.insert(id, task);
        self.queue.push(scheduled);
        
        Ok(id)
    }
    
    pub fn cancel(&mut self, id: TaskId) -> Result<()> {
        self.tasks.remove(&id);
        Ok(())
    }
    
    pub fn run(&mut self) {
        while let Some(scheduled) = self.queue.peek() {
            if scheduled.run_at <= Instant::now() {
                let task = self.queue.pop().unwrap();
                self.execute_task(task.id);
            } else {
                break;
            }
        }
    }
}
```

---

## LANGUAGE-RUNTIME BINDING

### Command Execution Flow

```
User Types Command
        │
        ▼
┌─────────────────┐
│    PARSER       │
│  Parse string   │
└────────┬────────┘
         │ AST
         ▼
┌─────────────────┐
│    RESOLVER     │
│  Resolve symbols│
└────────┬────────┘
         │ Resolved AST
         ▼
┌─────────────────┐
│  TYPE CHECKER   │
│  Verify types   │
└────────┬────────┘
         │ Typed Command
         ▼
┌─────────────────┐
│    ROUTER       │
│  Find handler   │
└────────┬────────┘
         │ Route
         ▼
┌─────────────────┐
│    EXECUTOR     │
│  Execute handler│
└────────┬────────┘
         │ Result
         ▼
┌─────────────────┐
│    OUTPUT       │
│  Format result  │
└─────────────────┘
```

---

### Performance Constraints

| Operation | Budget | Maximum |
|-----------|--------|---------|
| Parse command | 100μs | 500μs |
| Resolve symbols | 50μs | 200μs |
| Type check | 20μs | 100μs |
| Route | 10μs | 50μs |
| Execute (fast) | 1ms | 5ms |
| Total (fast command) | 1.2ms | 6ms |

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Grammar | 20% | Specification defined |
| Token Model | 25% | All tokens defined |
| Parser Architecture | 20% | Pipeline defined |
| Resolver Architecture | 20% | Pipeline defined |
| Hint Protocol | 25% | Protocol defined |
| Popup Model | 20% | State machine defined |
| Navigation Model | 25% | Keys mapped |
| Variable Model | 20% | Storage defined |
| Task Model | 20% | Scheduler defined |
| Language-Runtime Binding | 20% | Flow defined |

**Overall: 22%** — Internals defined, details pending
