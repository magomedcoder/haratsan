# Testing

Tester can **generate, run, and repair** tests (unit, integration, UI, contract) via a fixed pipeline or the agent in `--mode tests`.

Supported languages (adapters): Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

## Test kinds

| Kind          | Role                                                         |
| ------------- | ------------------------------------------------------------ |
| `unit`        | Isolated function/method checks                              |
| `integration` | IO / module boundaries                                       |
| `contract`    | API surface                                                  |
| `ui`          | E2E (usually Playwright)                                     |
| `all`         | Expand to available capabilities (default for many commands) |

```bash
tester test plan /project --kind unit
tester test run /project --kind all
```

## Pipeline (`tester test ...`)

Deterministic chain (no free-form chat):

```
discover -> plan -> generate -> apply -> validate -> repair -> report
```

| Command         | Needs LLM? | Writes?                  |
| --------------- | ---------- | ------------------------ |
| `test scan`     | no         | no                       |
| `test plan`     | no         | plan file                |
| `test generate` | yes        | only with `--write`      |
| `test run`      | yes        | yes (unless `--dry-run`) |
| `test repair`   | yes        | yes                      |
| `test eval`     | no         | mutations (eval only)    |

### Examples

```bash
# Profile
tester test scan /project

# Plan only (saved as .tester/plan.json)
tester test plan /project --kind unit --base main
tester test plan /project --bug-file ./panic.txt --max-items 10
tester test plan /project --show

# Drafts without writing
tester test generate /project --kind unit

# Full cycle + repair budget (run.repair_attempts)
tester test run /project --kind unit
tester test run /project --kind ui --dry-run

# Continue last failure
tester test repair /project

# Mutation usefulness (no LLM)
tester test eval /project --max-symbols 5
tester test eval /dir-of-projects --suite
```

Common flags: `--kind`, `--base`, `--bug`, `--bug-file`, `--append`, `--package`, `--update` (overwrite existing tests; else exit `5`).

Details: [cli.md](cli.md#test-pipeline-tester-test-).

## Debug from a traceback

```bash
tester debug /project --bug-file /tmp/panic.txt
tester debug /project --bug-file /tmp/panic.txt --reproduce-only
echo "$TRACE" | tester debug /project --stdin --reproduce-only
```

Builds a minimal reproducing test, then validate/repair.

## Agent in tests mode

```bash
tester --mode tests /project
tester agent /project "cover multiply with unit tests" --mode tests
```

In chat: `/plan unit`, `/run cover Foo`, domain tools `write_test` / `run_tests` / `repair_test`.  
Adapter write policy prefers test paths over `src/lib.rs`-style production files.

Same **write-first** loop as coding: clarify in chat if needed -> write tests to disk -> `run_tests` / repair -> short summary (see [modes.md](modes.md)).

## UI e2e

```bash
tester ui init /web-app
tester ui doctor /web-app
tester test run /web-app --kind ui
```

UI settings in toml:

```toml
[tests.ui]
framework = "playwright"
base_url = "http://127.0.0.1:3000"
# start = "npm run dev"
```

## Wiki -> UI scenarios

```bash
tester wiki sync /project --url https://wiki.example.org/
tester wiki analyze /project
tester wiki run /project --url https://wiki.example.org/ --write
```

Cache under `.tester/wiki/`.

## Doctor

```bash
tester doctor /project
```

Checks LLM, toolchain, UI, optional android/docker, security rules, then prints **host** inventory and **build** info.

## Artifacts

| Path                           | Meaning             |
| ------------------------------ | ------------------- |
| `.tester/plan.json`            | Saved coverage plan |
| `.tester/last_repair.json`     | Last repair state   |
| `.tester/traces/`              | Validation traces   |
| `.tester/repair-history.jsonl` | Repair history      |

## Next

- [Modes](modes.md) [CLI](cli.md) [Coding](coding.md) [Reference](reference.md)
