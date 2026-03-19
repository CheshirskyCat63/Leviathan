# LEVIATHAN_SCHEDULE

**App Name:** schedule
**Version:** 0.1.0
**Status:** Draft
**Last Updated:** 2024

---

## Purpose

Schedule and manage task execution with configurable policies.

---

## Core Responsibility

Provide reliable task scheduling:
- One-time task execution
- Recurring task execution
- Task prioritization
- Task cancellation
- Execution monitoring

---

## Inputs

| Input | Type | Source | Validation |
|-------|------|--------|------------|
| Task name | String | Command arg | Non-empty, unique |
| Schedule spec | Cron/String | Command arg | Valid schedule |
| Priority | Integer | Command arg | 0-255 |
| Handler | String | Command arg | Must exist |

---

## Outputs

| Output | Type | Destination |
|--------|------|-------------|
| Task status | Status | stdout |
| Execution log | Log | File/stdout |
| Schedule list | List | stdout |

---

## Core Commands

```
-schedule.task.<name>.run              Run task immediately
-schedule.task.<name>.schedule.<when>  Schedule task
-schedule.task.<name>.cancel           Cancel scheduled task
-schedule.task.<name>.status           Get task status
-schedule.task.list                    List all tasks
-schedule.interval.set.<ms>            Set default interval
-schedule.policy.set.<policy>          Set scheduling policy
```

---

## Command Examples

```
# Run task immediately
-schedule.task.cleanup.run

# Schedule recurring task (cron)
-schedule.task.backup.schedule."0 2 * * *"

# Schedule one-time task (delay)
-schedule.task.report.schedule."+1h"

# Cancel task
-schedule.task.backup.cancel

# List tasks
-schedule.task.list

# Set scheduling policy
-schedule.policy.set.fifo
```

---

## Fast Smoke Test

```bash
# Schedule immediate task
leviathan -schedule.task.test.run
# Expected: Task executed

# Schedule delayed task
leviathan -schedule.task.test.schedule."+1s"
# Expected: Task scheduled

# List tasks
leviathan -schedule.task.list
# Expected: List with test task

# Cancel task
leviathan -schedule.task.test.cancel
# Expected: Task cancelled
```

---

## Config Location

```
<project>/.leviathan/
├── schedule/
│   ├── config.toml
│   ├── tasks.toml
│   └── history.log
```

---

## Relation to Shell/Hints

### Shell Integration

- Registered as `schedule` app
- All commands accessible via `-schedule.*`

### Hints Provided

```
-schedule
  task              Task operations
  interval          Interval settings
  policy            Policy settings
```

```
-schedule task
  <name>            Task name
  .run              Run immediately
  .schedule<when>   Schedule execution
  .cancel           Cancel task
  .status           Get status
```

---

## Relation to Engine Adapter

**Direct Dependency:** Optional

**Indirect:** May schedule engine operations

**Adapter Usage:** Can schedule adapter-specific tasks

---

## Test Coverage Needed

| Test Type | Coverage Target | Priority |
|-----------|-----------------|----------|
| Unit | 80% | High |
| Integration | 75% | High |
| Smoke | 100% commands | Critical |
| Performance | Latency tests | High |

### Key Test Cases

- Run task immediately
- Schedule one-time task
- Schedule recurring task
- Cancel scheduled task
- Task priority ordering
- Policy switching

---

## Risk If Designed Badly

| Risk | Impact | Mitigation |
|------|--------|------------|
| Task starvation | Important tasks delayed | Priority system |
| Memory leak | Long-running degradation | Task cleanup |
| Time drift | Inaccurate scheduling | Clock synchronization |
| Task loss | Data loss | Persistence |

---

## Dependencies

```
leviathan-core
leviathan-protocol
leviathan-config
leviathan-router
```

---

## Future Considerations

- Distributed scheduling
- Task dependencies
- Retry policies
- Dead letter queue
