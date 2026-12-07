# Testing

Haratsan can **generate, run, and repair** tests (unit, integration, UI, contract) from the **TUI** in `--mode tests` (slash `/tests`, `/plan`, agent tools).

Supported languages (adapters): Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

## Test kinds

| Kind          | Role                                                         |
| ------------- | ------------------------------------------------------------ |
| `unit`        | Isolated function/method checks                              |
| `integration` | IO / module boundaries                                       |
| `contract`    | API surface                                                  |
| `ui`          | E2E (usually Playwright)                                     |
| `all`         | Expand to available capabilities (default for many commands) |

## TUI pipeline

```bash
haratsan /project --mode tests
```

In the TUI:

| Slash / key     | Role                                                                   |
| --------------- | ---------------------------------------------------------------------- |
| `/tests` [kind] | Overlay: scan -> plan; `g` generate, `t` run, `f` fix failed, `a` full |
| `/scan`         | Project profile                                                        |
| `/plan` [kind]  | Build/save coverage plan (`.haratsan/plan.json`)                       |
| `/test`         | Run project test command                                               |
| prompt / `/run` | Agent with `write_test` / `run_tests` / `repair_test`                  |

Chain under the hood:

```
discover -> plan -> generate -> apply -> validate -> repair
```

Adapter write policy prefers test paths over `src/lib.rs`-style production files.  
Same **write-first** loop as coding: clarify -> write tests -> run/repair -> short summary ([modes.md](modes.md)).

Full slash list: [ui.md](ui.md).

## UI e2e

```bash
haratsan ui init /web-app
haratsan ui doctor /web-app
haratsan /web-app --mode tests
# then /tests ui  or ask the agent for Playwright coverage
```

UI target comes from `playwright.config` `use.baseURL` (required). If the app is down, Haratsan may start `dev` / `start` from `package.json`.

## Wiki -> UI scenarios

In TUI: `/wiki` overlay (`status` / `sync` / `analyze` / `run`).  
Cache under `.haratsan/wiki/`. See [ui.md](ui.md).

## Doctor

```bash
haratsan doctor /project
```

Checks LLM, toolchain, UI, optional android/docker, security rules, documents, then host/build info.

## Artifacts

| Path                             | Meaning             |
| -------------------------------- | ------------------- |
| `.haratsan/plan.json`            | Saved coverage plan |
| `.haratsan/last_repair.json`     | Last repair state   |
| `.haratsan/traces/`              | Validation traces   |
| `.haratsan/repair-history.jsonl` | Repair history      |

## Next

- [Modes](modes.md) [TUI](ui.md) [CLI utils](cli.md) [Coding](coding.md) [Reference](reference.md)
