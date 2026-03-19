# LEVIATHAN_09_RELEASE_LEVELS

**Document Type:** Canonical
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Define release levels, versioning strategy, stability guarantees, and deprecation policy for Leviathan.

---

## What This Document Must Contain

1. Versioning strategy
2. Release levels
3. Stability guarantees
4. Deprecation policy
5. Release process
6. Changelog requirements

---

## Why This Document Exists

Users need to know what they can rely on. Without clear release levels, every update is a risk. This document defines what "stable" means and what guarantees come with each release level.

---

## Versioning Strategy

### Semantic Versioning

Leviathan follows [Semantic Versioning 2.0.0](https://semver.org/):

```
MAJOR.MINOR.PATCH

MAJOR: Breaking changes
MINOR: New features, backward compatible
PATCH: Bug fixes, backward compatible
```

### Version Components

| Component | When Incremented | Example |
|-----------|------------------|---------|
| MAJOR | Breaking protocol changes | 1.0.0 → 2.0.0 |
| MINOR | New features, apps | 1.0.0 → 1.1.0 |
| PATCH | Bug fixes | 1.0.0 → 1.0.1 |

### Pre-Release Versions

```
MAJOR.MINOR.PATCH-PRERELEASE

Examples:
1.0.0-alpha.1
1.0.0-beta.2
1.0.0-rc.1
```

---

## Release Levels

### Level 0: Experimental

**Label:** `experimental`

**Version Pattern:** `0.x.y` or `x.y.z-experimental`

**Characteristics:**
- API may change without notice
- No stability guarantees
- For internal testing only
- Not published to crates.io

**Use Case:** Early development, prototypes

**Documentation:** Minimal, may be incomplete

**Support:** Best effort, no SLA

---

### Level 1: Alpha

**Label:** `alpha`

**Version Pattern:** `x.y.z-alpha.N`

**Characteristics:**
- API mostly stable, may have breaking changes
- Features may be incomplete
- May have known bugs
- Published to crates.io with `alpha` tag

**Use Case:** Early adopters, feedback collection

**Documentation:** Core features documented, may have gaps

**Support:** Best effort, response within 1 week

---

### Level 2: Beta

**Label:** `beta`

**Version Pattern:** `x.y.z-beta.N`

**Characteristics:**
- API stable, breaking changes rare
- Feature complete for release
- No critical bugs
- Published to crates.io with `beta` tag

**Use Case:** Production testing, wider adoption

**Documentation:** Complete for stable features

**Support:** Responsive, response within 3 days

---

### Level 3: Stable

**Label:** `stable`

**Version Pattern:** `x.y.z` (no suffix)

**Characteristics:**
- API stable, breaking changes require major version
- Feature complete
- No known critical bugs
- Published to crates.io

**Use Case:** Production use

**Documentation:** Complete, reviewed

**Support:** Full support, response within 24 hours

---

### Level 4: LTS (Long-Term Support)

**Label:** `lts`

**Version Pattern:** `x.y.z-lts`

**Characteristics:**
- API frozen, only bug fixes and security patches
- Extended support period (minimum 2 years)
- Backported fixes
- Published to crates.io

**Use Case:** Long-lived projects, stability-critical systems

**Documentation:** Complete, maintained

**Support:** Full support, backported fixes

---

## Stability Guarantees

### By Component Category

| Component | Experimental | Alpha | Beta | Stable | LTS |
|-----------|--------------|-------|------|--------|-----|
| Core crates | None | Weak | Medium | Strong | Strong |
| Protocol definitions | None | Weak | Strong | Strong | Strong |
| Apps | None | Weak | Medium | Strong | Strong |
| Adapters | None | Weak | Medium | Strong | Strong |
| Shell syntax | None | Medium | Strong | Strong | Strong |
| Hint protocol | None | Weak | Medium | Strong | Strong |

### Guarantee Definitions

| Level | Description |
|-------|-------------|
| None | May change at any time |
| Weak | Notice before breaking change |
| Medium | Deprecation period before breaking change |
| Strong | Only in major version |

---

## Deprecation Policy

### Deprecation Process

```
1. Mark as deprecated in current version
2. Document replacement
3. Log warning on use
4. Maintain for deprecation period
5. Remove in next major version
```

### Deprecation Periods

| Release Level | Minimum Period |
|---------------|----------------|
| Experimental | None |
| Alpha | 1 minor version |
| Beta | 2 minor versions |
| Stable | 6 months |
| LTS | 1 year |

### Deprecation Notice Format

```rust
#[deprecated(
    since = "1.2.0",
    note = "Use `new_function` instead. Will be removed in 2.0.0",
    replacement = "new_function"
)]
pub fn old_function() { /* ... */ }
```

---

## Release Process

### Pre-Release Checklist

- [ ] All tests pass
- [ ] Coverage meets minimum
- [ ] Performance budgets met
- [ ] Documentation updated
- [ ] Changelog updated
- [ ] Version bumped
- [ ] Release notes prepared

### Release Steps

```
1. Create release branch: release/vX.Y.Z
2. Update version in all Cargo.toml files
3. Update CHANGELOG.md
4. Run full test suite
5. Create PR for review
6. Merge to main
7. Tag release: vX.Y.Z
8. Publish to crates.io
9. Create GitHub release
10. Announce release
```

### Hotfix Process

```
1. Create hotfix branch from release tag
2. Fix issue
3. Update version to X.Y.Z+1
4. Update CHANGELOG.md
5. Run tests
6. Merge to main and release branch
7. Tag release: vX.Y.Z+1
8. Publish
```

---

## Changelog Requirements

### Format

Follows [Keep a Changelog](https://keepachangelog.com/):

```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added
- New feature

### Changed
- Changed behavior

### Deprecated
- Deprecated feature

### Removed
- Removed feature

### Fixed
- Bug fix

### Security
- Security fix
```

### Requirements

- Every release has a changelog entry
- Every PR has a changelog entry (or `skip-changelog` label)
- Breaking changes highlighted
- Migration guide for breaking changes

---

## Release Schedule

### Regular Releases

| Type | Frequency |
|------|-----------|
| Patch | As needed (bug fixes) |
| Minor | Monthly (new features) |
| Major | Yearly (breaking changes) |

### LTS Releases

| Schedule | Description |
|----------|-------------|
| Every 2 major versions | Designate as LTS |
| Support duration | 2 years minimum |

---

## Document Status

| Section | Completion | Notes |
|---------|------------|-------|
| Versioning Strategy | 20% | Strategy defined |
| Release Levels | 20% | Levels defined |
| Stability Guarantees | 15% | Guarantees outlined |
| Deprecation Policy | 20% | Policy defined |
| Release Process | 15% | Process outlined |
| Changelog Requirements | 20% | Format defined |

**Overall: 18%** — Levels defined, process outlined

---

## References

- [LEVIATHAN_03_PROTOCOL_MODEL.md](LEVIATHAN_03_PROTOCOL_MODEL.md) — Protocol versioning
- [LEVIATHAN_08_TEST_STRATEGY.md](LEVIATHAN_08_TEST_STRATEGY.md) — Quality gates
