# LEVIATHAN_LAWS

**App Name:** laws
**Version:** 0.1.0
**Status:** Draft
**Last Updated:** 2024

---

## Purpose

Verify architectural law compliance across Leviathan components.

---

## Core Responsibility

Enforce steel laws:
- Law verification
- Violation detection
- Compliance reporting
- Law documentation

---

## Inputs

| Input | Type | Source | Validation |
|-------|------|--------|------------|
| Law ID | String | Command arg | Valid law ID |
| Component | String | Command arg | Loaded component |
| Strictness | Level | Command arg | warn/error/fatal |

---

## Outputs

| Output | Type | Destination |
|--------|------|-------------|
| Compliance report | Report | stdout |
| Violation list | List | stdout |
| Law documentation | Doc | stdout |

---

## Core Commands

```
-laws.verify                       Verify all laws
-laws.verify.<law_id>              Verify specific law
-laws.list                         List all laws
-laws.explain.<law_id>             Explain law
-laws.report.generate              Generate compliance report
-laws.strictness.set.<level>       Set strictness level
```

---

## Command Examples

```
# Verify all laws
-laws.verify

# Verify specific law
-laws.verify.LAW-01

# List all laws
-laws.list

# Explain law
-laws.explain.LAW-01

# Generate report
-laws.report.generate

# Set strictness
-laws.strictness.set.error
```

---

## Fast Smoke Test

```bash
# List laws
leviathan -laws.list
# Expected: List of 12 laws

# Verify all
leviathan -laws.verify
# Expected: Compliance status

# Explain law
leviathan -laws.explain.LAW-01
# Expected: Law explanation
```

---

## Config Location

```
<project>/.leviathan/
├── laws/
│   ├── config.toml
│   └── violations.log

config.toml:
[laws]
strictness = "error"
auto_verify = true
verify_on_build = false
```

---

## Relation to Shell/Hints

### Shell Integration

- Registered as `laws` app
- All commands accessible via `-laws.*`

### Hints Provided

```
-laws
  verify            Verify compliance
  list              List all laws
  explain           Explain law
  report            Generate report
```

---

## Relation to Engine Adapter

**Direct Dependency:** None

**Indirect:** Verifies adapter boundary compliance

**Adapter Usage:** Adapter must comply with LAW-02

---

## Test Coverage Needed

| Test Type | Coverage Target | Priority |
|-----------|-----------------|----------|
| Unit | 85% | High |
| Integration | 80% | High |
| Smoke | 100% commands | Critical |
| Contract | N/A | - |

### Key Test Cases

- Verify all laws
- Verify specific law
- List laws
- Explain law
- Violation detection
- Strictness levels

---

## Risk If Designed Badly

| Risk | Impact | Mitigation |
|------|--------|------------|
| False violations | Developer frustration | Precise detection |
| Missed violations | Architecture drift | Comprehensive checks |
| Slow verification | Long builds | Incremental checks |
| Unclear errors | Confusion | Clear messages |

---

## Dependencies

```
leviathan-core
leviathan-protocol
leviathan-config
```

---

## Future Considerations

- Custom law definitions
- Law severity levels
- Auto-fix suggestions
- Historical compliance tracking
