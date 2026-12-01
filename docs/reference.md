# Reference

## Exit codes

| Code | Meaning                                                 |
| ---- | ------------------------------------------------------- |
| `0`  | Success                                                 |
| `1`  | Generic error                                           |
| `2`  | No goals in plan **or** security findings ≥ `--fail-on` |
| `3`  | Model / LLM unavailable                                 |
| `4`  | Test not fixed within repair budget                     |
| `5`  | Path / write policy / `--update` required               |

## Threats and mitigations

| Threat                        | Mitigation                                          |
| ----------------------------- | --------------------------------------------------- |
| Writes outside allowed paths  | Adapter `path_allowed` + exit `5`                   |
| Path with `..` / outside root | `path_escapes_root`                                 |
| Infinite repair               | `run.repair_attempts`                               |
| Arbitrary shell               | Whitelisted tool argv (+ optional `tests.ui.start`) |
| Docker                        | Off unless `run.allow_docker`                       |
| Security auto-apply           | Explicit `--apply` only                             |

## Locale

Order: `--locale` -> `TESTER_LOCALE` -> `LC_*`/`LANG` -> default `en` -> else `locale` in toml if not forced.

## Important paths

### Home (`~/.tester/` or `$TESTER_HOME`)

| Path                 | Role           |
| -------------------- | -------------- |
| `tester.toml`        | Config         |
| `model` / `provider` | Active ids     |
| `sessions/<id>/`     | Named chats    |
| `workflows/`         | Workflow files |
| `logs/tui.log`       | TUI log        |

### Workspace (`.tester/`)

| Path                  | Role                      |
| --------------------- | ------------------------- |
| `session_id`          | Pointer to active session |
| `plan.json`           | Test plan                 |
| `audit.jsonl`         | Tool / security audit     |
| `checkpoints/`        | Rewind                    |
| `wiki/`, `docs/`      | Wiki / document caches    |
| `traces/`, `*repair*` | Pipeline artifacts        |

## Local CI checks

From a source checkout, before push/PR:

```bash
./scripts/check.sh
```

Same steps as `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `test`). Details: [Contributing](../CONTRIBUTING.md).

## Related guides

[Getting started](getting-started.md) [Modes](modes.md) [Coding](coding.md) [Testing](testing.md) [Config](config.md)
