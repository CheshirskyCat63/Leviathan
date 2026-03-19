# LEVIATHAN_DETERMINISM

**App Name:** determinism
**Version:** 0.1.0
**Status:** Draft
**Last Updated:** 2024

---

## Purpose

Verify and ensure deterministic behavior across Leviathan runs.

---

## Core Responsibility

Guarantee reproducibility:
- Seed management
- Determinism verification
- Non-determinism detection
- Recording and replay

---

## Inputs

| Input | Type | Source | Validation |
|-------|------|--------|------------|
| Seed | Integer | Command arg | Any u64 |
| Recording path | Path | Command arg | Valid path |
| Mode | String | Command arg | record/replay/verify |

---

## Outputs

| Output | Type | Destination |
|--------|------|-------------|
| Verification result | Report | stdout |
| Seed value | Integer | stdout |
| Recording | Binary | File |

---

## Core Commands

```
-determinism.seed.set.<value>      Set random seed
-determinism.seed.get              Get current seed
-determinism.seed.random           Generate random seed
-determinism.verify                Verify determinism
-determinism.record.start.<path>   Start recording
-determinism.record.stop           Stop recording
-determinism.replay.<path>         Replay recording
-determinism.compare.<path1>.<path2> Compare recordings
```

---

## Command Examples

```
# Set seed
-determinism.seed.set.42

# Get seed
-determinism.seed.get

# Verify determinism
-determinism.verify

# Start recording
-determinism.record.start./recordings/test1.rec

# Stop recording
-determinism.record.stop

# Replay
-determinism.replay./recordings/test1.rec

# Compare recordings
-determinism.compare.test1.rec.test2.rec
```

---

## Fast Smoke Test

```bash
# Set seed
leviathan -determinism.seed.set.42
# Expected: Seed set to 42

# Get seed
leviathan -determinism.seed.get
# Expected: 42

# Verify
leviathan -determinism.verify
# Expected: Deterministic behavior verified
```

---

## Config Location

```
<project>/.leviathan/
├── determinism/
│   ├── config.toml
│   └── recordings/

config.toml:
[determinism]
default_seed = 0
auto_seed = false
record_by_default = false
verify_on_run = true
```

---

## Relation to Shell/Hints

### Shell Integration

- Registered as `determinism` app
- All commands accessible via `-determinism.*`

### Hints Provided

```
-determinism
  seed              Seed operations
  verify            Verify determinism
  record            Recording operations
  replay            Replay recording
  compare           Compare recordings
```

---

## Relation to Engine Adapter

**Direct Dependency:** None

**Indirect:** Engine must support seeding

**Adapter Usage:** Adapter must expose seed controls

---

## Test Coverage Needed

| Test Type | Coverage Target | Priority |
|-----------|-----------------|----------|
| Unit | 80% | High |
| Integration | 75% | High |
| Smoke | 100% commands | Critical |
| Performance | Recording overhead | Medium |

### Key Test Cases

- Set and get seed
- Seed reproducibility
- Determinism verification
- Record and replay
- Recording comparison
- Non-determinism detection

---

## Risk If Designed Badly

| Risk | Impact | Mitigation |
|------|--------|------------|
| Hidden non-determinism | Unreproducible bugs | Comprehensive verification |
| Recording overhead | Performance impact | Efficient format |
| Large recordings | Disk space | Compression |
| Replay divergence | False positives | Checksums |

---

## Dependencies

```
leviathan-core
leviathan-protocol
leviathan-config
```

---

## Future Considerations

- Selective recording
- Compression
- Distributed determinism
- Time-travel debugging
