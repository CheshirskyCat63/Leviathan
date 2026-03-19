# LEVIATHAN_10_SECURITY_AND_SAFETY

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define security and safety requirements for Leviathan: threat model, security boundaries, safe handling of unsafe code, and security review process.

---

## What This Document Must Contain

1. Security philosophy
2. Threat model
3. Security boundaries
4. Unsafe code policy
5. Security review process
6. Incident response

---

## Why This Document Exists

Security is not optional. A control plane with access to engine internals is a high-value target. This document defines how Leviathan handles security and safety.

---

## Security Philosophy

### Core Principles

1. **Defense in depth** — Multiple layers of security
2. **Least privilege** — Components have minimum necessary access
3. **Explicit over implicit** — Security decisions are visible
4. **Fail safe** — Errors default to secure state
5. **Auditability** — All security-relevant actions are logged

---

## Threat Model

### Assets

| Asset | Value | Protection |
|-------|-------|------------|
| Engine state | High | Access control, validation |
| Configuration | Medium | File permissions, encryption |
| User data | High | Encryption, access control |
| Shell history | Low | Sanitization, optional encryption |
| Logs | Medium | Sanitization, access control |

### Threat Actors

| Actor | Capability | Motivation |
|-------|------------|------------|
| External attacker | Network access | Data theft, disruption |
| Malicious plugin | Code execution | Privilege escalation |
| Compromised dependency | Code execution | Supply chain attack |
| Malicious insider | Internal access | Data theft, sabotage |

### Attack Vectors

| Vector | Risk | Mitigation |
|--------|------|------------|
| Command injection | High | Input validation, sandboxing |
| Path traversal | High | Path canonicalization, validation |
| Memory corruption | Critical | Memory safety, unsafe audit |
| Denial of service | Medium | Resource limits, timeouts |
| Information disclosure | Medium | Output sanitization |
| Privilege escalation | Critical | Least privilege, access control |

---

## Security Boundaries

### Boundary Diagram

```
┌─────────────────────────────────────────────────────────┐
│                    UNTRUSTED                             │
│  ┌─────────────────────────────────────────────────┐    │
│  │              User Input                          │    │
│  │  Shell commands, config files, external data    │    │
│  └──────────────────────┬──────────────────────────┘    │
└─────────────────────────┼────────────────────────────────┘
                          │
                          ▼ VALIDATION BOUNDARY
┌─────────────────────────────────────────────────────────┐
│                    TRUSTED                               │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   PARSER     │  │ VALIDATOR    │  │ SANITIZER    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
│                                                          │
│  ┌─────────────────────────────────────────────────┐   │
│  │              CORE COMPONENTS                     │   │
│  └─────────────────────────────────────────────────┘   │
│                                                          │
│  ┌─────────────────────────────────────────────────┐   │
│  │              ENGINE ADAPTER                      │   │
│  └──────────────────────┬──────────────────────────┘   │
└─────────────────────────┼────────────────────────────────┘
                          │
                          ▼ ENGINE BOUNDARY
┌─────────────────────────────────────────────────────────┐
│                    ENGINE                                │
│  (Protected by engine's own security)                   │
└─────────────────────────────────────────────────────────┘
```

### Validation Requirements

**At Input Boundary:**
- All user input is untrusted
- Validate type, length, format
- Reject invalid input early
- Log suspicious patterns

**At Output Boundary:**
- Sanitize sensitive data
- Mask secrets in logs
- Validate output format

---

## Unsafe Code Policy

### LAW-07: Unsafe Is Local, Auditable, Replaceable

**Requirements:**

1. **Justification Required**
   - Every `unsafe` block must have `// SAFETY:` comment
   - Comment explains why unsafe is safe
   - Alternative approaches considered

2. **Isolation**
   - Unsafe code isolated in dedicated modules
   - Module name indicates unsafe content
   - Safe wrapper provided

3. **Auditability**
   - All unsafe code listed in `UNSAFE_AUDIT.md`
   - Audited quarterly
   - Changes require security review

4. **Replaceability**
   - Document safe alternative if available
   - Performance cost of safe alternative documented

### Unsafe Audit File

**Location:** `docs/UNSAFE_AUDIT.md`

**Format:**
```markdown
## unsafe_block_name

**Location:** `src/module.rs:123`
**Purpose:** Why unsafe is needed
**Safety:** Why this is safe
**Alternatives:** Safe alternatives considered
**Review Date:** YYYY-MM-DD
**Reviewer:** Name
```

### Unsafe Code Review

**Trigger:** Any PR adding or modifying unsafe code

**Process:**
1. Automated check for `// SAFETY:` comment
2. Security team review
3. Document in UNSAFE_AUDIT.md
4. Sign-off required

---

## Security Review Process

### When Required

| Change Type | Review Level |
|-------------|--------------|
| New unsafe code | Full security review |
| New command handler | Security review |
| New adapter | Security review |
| New dependency | Dependency audit |
| Config file handling | Security review |
| External data handling | Security review |

### Review Checklist

- [ ] Threat model updated if needed
- [ ] Input validation implemented
- [ ] Output sanitization implemented
- [ ] Error handling is secure
- [ ] Secrets are not logged
- [ ] Unsafe code documented
- [ ] Security tests added

### Review Timeline

| Level | Timeline |
|-------|----------|
| Critical | 1 day |
| High | 3 days |
| Medium | 1 week |
| Low | 2 weeks |

---

## Input Validation

### Command Validation

```rust
fn validate_command(input: &str) -> Result<Command, ValidationError> {
    // Length check
    if input.len() > MAX_COMMAND_LENGTH {
        return Err(ValidationError::TooLong);
    }
    
    // Character check
    if !input.chars().all(is_allowed_char) {
        return Err(ValidationError::InvalidCharacters);
    }
    
    // Structure check
    let tokens = tokenize(input)?;
    validate_token_structure(&tokens)?;
    
    Ok(parse_command(tokens)?)
}
```

### Path Validation

```rust
fn validate_path(path: &str) -> Result<PathBuf, ValidationError> {
    // Canonicalize
    let canonical = PathBuf::from(path).canonicalize()
        .map_err(|_| ValidationError::InvalidPath)?;
    
    // Check within allowed directory
    if !canonical.starts_with(ALLOWED_BASE_PATH) {
        return Err(ValidationError::PathTraversal);
    }
    
    Ok(canonical)
}
```

### Value Validation

```rust
fn validate_value(value: &str, schema: &ValueSchema) -> Result<Value, ValidationError> {
    // Type check
    let typed = match schema.type_ {
        Type::Integer => Value::Integer(value.parse()?),
        Type::Float => Value::Float(value.parse()?),
        Type::String => Value::String(value.to_string()),
        Type::Path => Value::Path(validate_path(value)?),
    };
    
    // Range check
    if let Some(range) = &schema.range {
        if !range.contains(&typed) {
            return Err(ValidationError::OutOfRange);
        }
    }
    
    Ok(typed)
}
```

---

## Output Sanitization

### Log Sanitization

```rust
fn sanitize_for_log(value: &str) -> String {
    // Mask potential secrets
    let patterns = [
        (r"password=\S+", "password=***"),
        (r"token=\S+", "token=***"),
        (r"key=\S+", "key=***"),
    ];
    
    let mut result = value.to_string();
    for (pattern, replacement) in patterns {
        result = Regex::new(pattern).unwrap()
            .replace_all(&result, replacement)
            .to_string();
    }
    
    result
}
```

### Error Sanitization

```rust
fn sanitize_error(error: &Error) -> String {
    // Don't expose internal paths
    // Don't expose stack traces in production
    // Provide safe error message
    
    match error {
        Error::Internal(_) => "Internal error".to_string(),
        Error::User(e) => e.to_string(),
    }
}
```

---

## Incident Response

### Severity Levels

| Level | Description | Response Time |
|-------|-------------|---------------|
| Critical | Active exploitation, data breach | 1 hour |
| High | Vulnerability with exploit available | 24 hours |
| Medium | Vulnerability without known exploit | 1 week |
| Low | Minor security issue | 1 month |

### Response Process

```
1. Receive report
2. Assess severity
3. Assemble response team
4. Develop fix
5. Test fix
6. Release patch
7. Publish advisory
8. Update documentation
```

### Disclosure Policy

- **Private disclosure** preferred
- 90-day disclosure deadline
- Coordinated disclosure with reporter
- Credit given (if desired)

---

## Security Testing

### Test Categories

| Category | Purpose |
|----------|---------|
| Input fuzzing | Find parsing vulnerabilities |
| Path traversal tests | Verify path validation |
| Injection tests | Verify command sanitization |
| Boundary tests | Verify boundary enforcement |
| Unsafe audit | Verify unsafe code safety |

### Fuzzing

```rust
// In tests/fuzz/
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = parse_command(s);
    }
});
```

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Security Philosophy | 15% | Principles stated |
| Threat Model | 15% | Model outlined |
| Security Boundaries | 20% | Boundaries defined |
| Unsafe Code Policy | 20% | Policy defined |
| Security Review | 15% | Process outlined |
| Incident Response | 15% | Process defined |

**Overall: 17%** — Policy defined, process outlined

---

## References

- [LEVIATHAN_01_STEEL_LAWS.md](LEVIATHAN_01_STEEL_LAWS.md) — LAW-07: Unsafe Is Local
- [LEVIATHAN_08_TEST_STRATEGY.md](LEVIATHAN_08_TEST_STRATEGY.md) — Security testing
- [LEVIATHAN_03_PROTOCOL_MODEL.md](LEVIATHAN_03_PROTOCOL_MODEL.md) — Input contracts
