# RELEASE_CHECKLIST

**Document Type:** Process
**Status:** Required
**Version:** 0.1.0
**Last Updated:** 2024

---

## Purpose

Checklist for Leviathan releases.

---

## Pre-Release

### Code Quality

- [ ] All tests pass
- [ ] Coverage meets minimum (80% core, 70% apps)
- [ ] No clippy warnings
- [ ] Code formatted
- [ ] Documentation updated

### Performance

- [ ] Performance budgets met
- [ ] No performance regressions
- [ ] Benchmarks updated

### Security

- [ ] Dependency audit completed
- [ ] No known vulnerabilities
- [ ] Unsafe code reviewed

---

## Version

- [ ] Version bumped in all Cargo.toml
- [ ] CHANGELOG.md updated
- [ ] Migration guide written (if breaking)

---

## Testing

- [ ] Smoke tests pass
- [ ] Integration tests pass
- [ ] Manual testing completed

---

## Documentation

- [ ] README updated
- [ ] API docs generated
- [ ] Examples updated
- [ ] Release notes prepared

---

## Release

- [ ] Tag created
- [ ] Published to crates.io
- [ ] GitHub release created
- [ ] Announcement posted

---

## Post-Release

- [ ] Version check in CI
- [ ] Docs deployed
- [ ] Issue tracking updated
