# LEVIATHAN_CONTRACTS

**App Name:** contracts
**Version:** 0.1.0
**Status:** Draft
**Last Updated:** 2024

---

## Purpose

Verify and manage protocol contracts across Leviathan components.

---

## Core Responsibility

Ensure all components honor their declared protocols:
- Contract verification at compile time
- Runtime contract validation
- Contract version management
- Breaking change detection

---

## Inputs

| Input | Type | Source | Validation |
|-------|------|--------|------------|
| Contract name | String | Command arg | Must exist in registry |
| Component name | String | Command arg | Must be loaded |
| Version range | Range | Command arg | Valid semver range |

---

## Outputs

| Output | Type | Destination |
|--------|------|-------------|
| Verification report | Report | stdout |
| Contract list | List | stdout |
| Breaking changes | Report | stdout |

---

## Core Commands

```
-contracts.verify                  Verify all contracts
-contracts.verify.<contract>       Verify specific contract
-contracts.list                    List all contracts
-contracts.list.<component>        List contracts for component
-contracts.find.broken             Find broken contracts
-contracts.diff.<v1>.<v2>          Compare contract versions
```

---

## Command Examples

```
# Verify all contracts
-contracts.verify

# Verify specific contract
-contracts.verify.StorageContract

# List all contracts
-contracts.list

# Find broken contracts
-contracts.find.broken

# Compare versions
-contracts.diff.1.0.0.1.1.0
```

---

## Fast Smoke Test

```bash
# List contracts
leviathan -contracts.list
# Expected: List of registered contracts

# Verify all
leviathan -contracts.verify
# Expected: "All contracts verified" or list of violations

# Find broken
leviathan -contracts.find.broken
# Expected: Empty list (if all valid)
```

---

## Config Location

```
<project>/.leviathan/
├── contracts/
│   ├── registry.toml
│   └── violations.log
```

---

## Relation to Shell/Hints

### Shell Integration

- Registered as `contracts` app
- All commands accessible via `-contracts.*`

### Hints Provided

```
-contracts
  verify            Verify all contracts
  list              List all contracts
  find              Find broken contracts
  diff              Compare versions
```

```
-contracts verify
  <name>            Specific contract name
  (empty)           All contracts
```

---

## Relation to Engine Adapter

**Direct Dependency:** None

**Indirect:** Adapters must implement contracts

**Adapter Usage:** Verifies adapter contract compliance

---

## Test Coverage Needed

| Test Type | Coverage Target | Priority |
|-----------|-----------------|----------|
| Unit | 85% | High |
| Integration | 80% | High |
| Smoke | 100% commands | Critical |
| Contract | 100% | Critical |

### Key Test Cases

- Verify valid contract
- Verify invalid contract (detects violation)
- List all contracts
- Find broken contracts
- Version comparison
- Contract registration

---

## Risk If Designed Badly

| Risk | Impact | Mitigation |
|------|--------|------------|
| False positives | Developer frustration | Precise error messages |
| False negatives | Bugs in production | Comprehensive checks |
| Performance overhead | Slow builds | Incremental verification |
| Version confusion | Incompatible components | Clear versioning |

---

## Dependencies

```
leviathan-core
leviathan-protocol
leviathan-config
```

---

## Future Considerations

- Auto-fix for simple contract violations
- Contract visualization
- Breaking change impact analysis
- Contract migration generators
