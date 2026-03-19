# LEVIATHAN_SMOKE_TEST_SPEC

**Document Type:** Test Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / QA
**Audience:** QA Engineers, Developers

---

## Purpose

Define smoke tests for Leviathan platform. Smoke tests verify that the system is functional at a basic level. They are the shortest tests that prove the system works.

---

## CANONICAL REFERENCE

This document aligns with [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md).

**Canonical Budgets:**
- Startup time: < 150ms
- Fast path latency: < 5ms
- Memory idle: < 5MB
- CPU idle: 0%

---

## SMOKE TEST DEFINITION

### What Is a Smoke Test

A smoke test is the minimum verification that:
1. The system starts
2. Basic commands execute
3. State changes persist
4. The system stops cleanly

### Smoke Test Requirements

| Requirement | Value |
|-------------|-------|
| Duration | < 5 seconds total |
| Coverage | Critical paths only |
| Dependencies | None external |
| Determinism | Same result every time |
| Isolation | No side effects on system |

### Pass/Fail Criteria

**Pass:** All smoke tests complete successfully
**Fail:** Any smoke test fails

---

## SMOKE TEST SUITE

### Test 1: Platform Startup

**ID:** SMOKE-01

**Purpose:** Verify platform starts and reaches ready state

**Command:**
```bash
leviathan --version
```

**Expected Output:**
```
leviathan 0.1.0
```

**Expected Exit Code:** 0

**Time Budget:** < 150ms

**Pass Criteria:**
- Exit code is 0
- Version printed
- Duration < 150ms

---

### Test 2: Help Display

**ID:** SMOKE-02

**Purpose:** Verify help system works

**Command:**
```bash
leviathan --help
```

**Expected Output:**
```
Leviathan - Engine-Agnostic Platform Family

USAGE:
    leviathan [OPTIONS] [COMMAND]

OPTIONS:
    -c, --command <cmd>    Execute single command
    -f, --file <path>      Execute script file
    --help                 Print help
    --version              Print version
    --log-level <level>    Set log level
    --config <path>        Set config path

COMMANDS:
    -<app>.<object>.<action>.<value>
```

**Expected Exit Code:** 0

**Time Budget:** < 100ms

**Pass Criteria:**
- Exit code is 0
- Help text printed
- Contains USAGE section

---

### Test 3: Single Command Execution

**ID:** SMOKE-03

**Purpose:** Verify single command mode works

**Command:**
```bash
leviathan -c "-var.seed.get"
```

**Expected Output:**
```
0
```

**Expected Exit Code:** 0

**Time Budget:** < 150ms

**Pass Criteria:**
- Exit code is 0
- Output is "0" (default seed value)
- Duration < 150ms

---

### Test 4: State Modification

**ID:** SMOKE-04

**Purpose:** Verify state can be modified

**Command:**
```bash
leviathan -c "-var.seed.set.42"
```

**Expected Output:**
```
OK
```

**Expected Exit Code:** 0

**Time Budget:** < 150ms

**Pass Criteria:**
- Exit code is 0
- Output is "OK"
- Duration < 150ms

---

### Test 5: State Persistence

**ID:** SMOKE-05

**Purpose:** Verify state changes persist

**Commands:**
```bash
# Set value
leviathan -c "-var.seed.set.42"

# Get value
leviathan -c "-var.seed.get"
```

**Expected Output (second command):**
```
42
```

**Expected Exit Code:** 0

**Time Budget:** < 300ms (both commands)

**Pass Criteria:**
- First command returns "OK"
- Second command returns "42"
- State persists between invocations

**Note:** This test requires persistent storage or shared state.

---

### Test 6: Interactive Mode Entry

**ID:** SMOKE-06

**Purpose:** Verify interactive mode starts

**Command:**
```bash
timeout 1 leviathan <<< "exit"
```

**Expected Output:**
```
leviathan> exit
```

**Expected Exit Code:** 0

**Time Budget:** < 200ms

**Pass Criteria:**
- Prompt displayed
- Exit command accepted
- Process terminates cleanly

---

### Test 7: Batch Mode

**ID:** SMOKE-07

**Purpose:** Verify batch mode works

**Setup:**
```bash
echo "-var.seed.get" > /tmp/smoke_test.lv
```

**Command:**
```bash
leviathan -f /tmp/smoke_test.lv
```

**Expected Output:**
```
0
```

**Expected Exit Code:** 0

**Time Budget:** < 200ms

**Cleanup:**
```bash
rm /tmp/smoke_test.lv
```

**Pass Criteria:**
- Exit code is 0
- Output is "0"
- Script executed

---

### Test 8: Error Handling

**ID:** SMOKE-08

**Purpose:** Verify errors are handled gracefully

**Command:**
```bash
leviathan -c "-unknown.app.action"
```

**Expected Output:**
```
Error: Unknown app 'unknown'
```

**Expected Exit Code:** 1 (or 6 for not found)

**Time Budget:** < 150ms

**Pass Criteria:**
- Exit code is non-zero
- Error message printed
- No crash
- No panic

---

### Test 9: Invalid Syntax

**ID:** SMOKE-09

**Purpose:** Verify syntax errors are caught

**Command:**
```bash
leviathan -c "-var..seed.get"
```

**Expected Output:**
```
Error: Syntax error at position 5: Empty segment
```

**Expected Exit Code:** 1

**Time Budget:** < 100ms

**Pass Criteria:**
- Exit code is non-zero
- Syntax error detected
- Position indicated

---

### Test 10: Memory Budget

**ID:** SMOKE-10

**Purpose:** Verify memory usage is within budget

**Command:**
```bash
/usr/bin/time -v leviathan -c "-var.seed.get" 2>&1 | grep "Maximum resident set size"
```

**Expected Output:**
```
Maximum resident set size (kbytes): 5120
```
(or less)

**Time Budget:** < 500ms

**Pass Criteria:**
- Memory usage < 5MB (5120 KB)
- No memory growth during execution

---

### Test 11: CPU Idle

**ID:** SMOKE-11

**Purpose:** Verify CPU usage at idle

**Command:**
```bash
# Start shell, wait 2 seconds, check CPU
timeout 2 leviathan &
PID=$!
sleep 1
ps -p $PID -o %cpu --no-headers
kill $PID 2>/dev/null
```

**Expected Output:**
```
0.0
```
(or close to 0)

**Time Budget:** < 3 seconds

**Pass Criteria:**
- CPU usage < 0.1% at idle
- No background threads consuming CPU

---

### Test 12: Clean Shutdown

**ID:** SMOKE-12

**Purpose:** Verify clean shutdown

**Command:**
```bash
leviathan -c "-var.seed.set.42"
echo $?
```

**Expected Output:**
```
OK
0
```

**Time Budget:** < 200ms

**Pass Criteria:**
- Exit code is 0
- No error messages
- Process terminates cleanly
- No orphan processes

---

## SMOKE TEST EXECUTION

### Execution Order

Tests must be executed in order:

| Order | Test ID | Name |
|-------|---------|------|
| 1 | SMOKE-01 | Platform Startup |
| 2 | SMOKE-02 | Help Display |
| 3 | SMOKE-03 | Single Command Execution |
| 4 | SMOKE-04 | State Modification |
| 5 | SMOKE-05 | State Persistence |
| 6 | SMOKE-06 | Interactive Mode Entry |
| 7 | SMOKE-07 | Batch Mode |
| 8 | SMOKE-08 | Error Handling |
| 9 | SMOKE-09 | Invalid Syntax |
| 10 | SMOKE-10 | Memory Budget |
| 11 | SMOKE-11 | CPU Idle |
| 12 | SMOKE-12 | Clean Shutdown |

### Execution Script

```bash
#!/bin/bash
# smoke_test.sh

PASS=0
FAIL=0

run_test() {
    local id=$1
    local name=$2
    local cmd=$3
    local expected=$4
    
    echo -n "Running $id: $name... "
    
    result=$(eval "$cmd" 2>&1)
    exit_code=$?
    
    if [[ $result == *"$expected"* ]] && [[ $exit_code -eq 0 ]]; then
        echo "PASS"
        ((PASS++))
    else
        echo "FAIL"
        echo "  Expected: $expected"
        echo "  Got: $result"
        echo "  Exit code: $exit_code"
        ((FAIL++))
    fi
}

# SMOKE-01
run_test "SMOKE-01" "Platform Startup" \
    "leviathan --version" \
    "leviathan"

# SMOKE-02
run_test "SMOKE-02" "Help Display" \
    "leviathan --help" \
    "USAGE"

# ... continue for all tests

echo ""
echo "Smoke Tests Complete"
echo "PASS: $PASS"
echo "FAIL: $FAIL"

if [[ $FAIL -eq 0 ]]; then
    exit 0
else
    exit 1
fi
```

### CI Integration

```yaml
smoke_test:
  stage: test
  script:
    - ./scripts/smoke_test.sh
  artifacts:
    reports:
      junit: smoke_test_results.xml
  allow_failure: false
```

---

## SMOKE TEST METRICS

### Required Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Total duration | < 5s | End-to-end time |
| Pass rate | 100% | All tests pass |
| Memory peak | < 5MB | Max RSS during tests |
| CPU idle | < 0.1% | CPU during idle test |
| Exit codes | Correct | All exit codes match |

### Reporting Format

```
SMOKE TEST REPORT
==================

Date: 2024-01-15T10:30:00Z
Platform: Linux x86_64
Version: 0.1.0

Results:
  PASS: 12
  FAIL: 0
  TOTAL: 12

Duration: 3.2s

Memory Peak: 4.2MB

Status: PASS
```

---

## SMOKE TEST MAINTENANCE

### When to Add Tests

Add new smoke test when:
- New critical path added
- New app added
- New mode added
- Regression found in basic functionality

### When to Modify Tests

Modify smoke test when:
- Command syntax changes
- Output format changes
- Exit codes change
- Budgets change

### When to Remove Tests

Remove smoke test when:
- Feature removed
- Test no longer relevant
- Test redundant

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Smoke Test Definition | 30% | Requirements defined |
| Test Suite | 35% | 12 tests defined |
| Execution | 30% | Script and CI defined |
| Metrics | 25% | Metrics defined |
| Maintenance | 25% | Rules defined |

**Overall: 29%** — Smoke test suite fully specified

---

## REFERENCES

- [LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md](../canonical/LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md) — Canonical budgets
- [LEVIATHAN_FIRST_PERF_VERIFICATION.md](../canonical/LEVIATHAN_FIRST_PERF_VERIFICATION.md) — Performance verification
- [LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md](../canonical/LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md) — Bootstrap path
