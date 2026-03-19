# LEVIATHAN_INIT

**App Name:** init
**Version:** 0.1.0
**Status:** Draft
**Last Updated:** 2024

---

## Purpose

Initialize and configure Leviathan projects, workspaces, and configurations.

---

## Core Responsibility

Provide bootstrap functionality for:
- New project creation
- Configuration generation
- Template instantiation
- Environment validation

---

## Inputs

| Input | Type | Source | Validation |
|-------|------|--------|------------|
| Project name | String | Command arg | Non-empty, valid identifier |
| Template name | String | Command arg | Must exist in templates |
| Config path | Path | Command arg / default | Valid path, writable |
| Force flag | Boolean | Command flag | - |

---

## Outputs

| Output | Type | Destination |
|--------|------|-------------|
| Project directory | Directory | Filesystem |
| Configuration files | Files | Project directory |
| Validation report | Report | stdout |

---

## Core Commands

```
-init.project.<name>              Create new project
-init.project.<name>.template.<template>  Create from template
-init.config                      Generate default config
-init.config.validate             Validate existing config
-init.env.check                   Check environment
-init.env.setup                   Setup environment
```

---

## Command Examples

```
# Create new project
-init.project.my_game

# Create from template
-init.project.my_game.template.minimal

# Generate config
-init.config

# Validate config
-init.config.validate

# Check environment
-init.env.check
```

---

## Fast Smoke Test

```bash
# Create project
leviathan -init.project.test_project

# Verify created
ls test_project/
# Expected: Cargo.toml, config/, src/

# Validate config
leviathan -init.config.validate
# Expected: "Config valid"
```

---

## Config Location

```
<project>/
├── .leviathan/
│   ├── config.toml
│   └── templates/
└── ...

~/.leviathan/
├── global.toml
└── templates/
```

---

## Relation to Shell/Hints

### Shell Integration

- Registered as `init` app
- All commands accessible via `-init.*`

### Hints Provided

```
-init 
  project<name>     Create new project
  config            Generate configuration
  env               Environment operations
```

```
-init project
  <name>            Project name (required)
  .template<name>   Use template
```

---

## Relation to Engine Adapter

**Direct Dependency:** None

**Indirect:** Config may reference adapter settings

**Adapter Usage:** Not used during init

---

## Test Coverage Needed

| Test Type | Coverage Target | Priority |
|-----------|-----------------|----------|
| Unit | 80% | High |
| Integration | 70% | High |
| Smoke | 100% commands | Critical |
| Contract | N/A | - |

### Key Test Cases

- Project creation with valid name
- Project creation with invalid name (error)
- Template instantiation
- Config generation
- Config validation (valid)
- Config validation (invalid, error)
- Environment check

---

## Risk If Designed Badly

| Risk | Impact | Mitigation |
|------|--------|------------|
| Invalid project names | Broken projects | Strict validation |
| Template injection | Security issue | Template sandboxing |
| Config corruption | Broken runtime | Validation, backup |
| Environment mismatch | Runtime errors | Comprehensive checks |
| Overwriting existing | Data loss | Force flag, confirmation |

---

## Dependencies

```
leviathan-core
leviathan-config
leviathan-protocol
```

---

## Future Considerations

- Custom templates from user directory
- Project migration between versions
- Multi-project workspaces
- Remote templates
