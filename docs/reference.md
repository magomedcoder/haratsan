# Reference

## Exit codes

| Code | Meaning                                                                                                                   |
| ---- | ------------------------------------------------------------------------------------------------------------------------- |
| `0`  | Success                                                                                                                   |
| `1`  | Generic error                                                                                                             |
| `2`  | No goals in plan (`NO_GOALS`); security fail-on is a CI-gate helper / TUI display, not a typical `/security` process exit |
| `3`  | Model / LLM unavailable                                                                                                   |
| `5`  | Path / write policy                                                                                                       |

## Threats and mitigations

| Threat                        | Mitigation                                                  |
| ----------------------------- | ----------------------------------------------------------- |
| Writes outside allowed paths  | Adapter `path_allowed` + exit `5`                           |
| Path with `..` / outside root | `path_escapes_root`                                         |
| Infinite repair               | Built-in repair attempt limit                               |
| Arbitrary shell               | Whitelisted tool argv (+ optional detected UI start script) |
| Docker                        | Off unless `run.allow_docker`                               |
| Security auto-apply           | Explicit apply in `/security` only                          |

## Locale

Order: `--locale` -> `LC_*`/`LANG` -> default `en` -> else `locale` in toml if not forced.

## Important paths

### Home (`~/.haratsan/`)

| Path                          | Role                            |
| ----------------------------- | ------------------------------- |
| `haratsan.toml`               | Config                          |
| `model` / `provider`          | Active ids                      |
| `sessions/<id>/`              | Named chats                     |
| `daemon.json` / `daemon.sock` | Background daemon endpoint      |
| `workflows/`                  | Workflow files                  |
| `logs/tui.log`                | TUI errors                      |
| `logs/daemon.log`             | Daemon log                      |
| `lib/`                        | `libvosk` for STT               |
| `projects/<hash>/`            | Per-project cache and run state |

STT models live in `~/.cache/vosk/`.

### Project cache (`~/.haratsan/projects/<hash>/`)

| Path                  | Role                                                                       |
| --------------------- | -------------------------------------------------------------------------- |
| `session_id`          | Pointer to active session (UI focus; parallel tabs keep their own ids)     |
| `plan.json`           | Test plan                                                                  |
| `audit.jsonl`         | Tool / security audit                                                      |
| `checkpoints/`        | Rewind                                                                     |
| `wiki/`, `docs/`      | Wiki / document caches                                                     |
| `traces/`, `*repair*` | Pipeline artifacts                                                         |
| `workspace/`          | Analysis caches: `merkle/`, `chunks/`, `lexical/`, `graph/`, `embeddings/` |
| `workspace/chunks/`   | AST chunk store (`chunks.jsonl` + `meta.json`)                             |
| `workspace/merkle/`   | Merkle leaf map + root for incremental sync                                |
| `workspace/lexical/`  | Sparse n-gram posting index                                                |
| `summaries.json`      | Template module architecture cards                                         |

### Workspace (`.haratsan/`)

| Path                                                                | Role                                        |
| ------------------------------------------------------------------- | ------------------------------------------- |
| `MEMORY.md`, `skills/`, `knowledge/`, `agents/`, `tasks/`, `hooks/` | Project files from `/init` and local skills |

## Analysis: index stack

`IndexService` (`ensure` / `status` / `rebuild` / `touch` / `search`):

1. **AST chunking** - tree-sitter defs; boundary overlap; `fallback` windows
2. **Merkle** - file content hashes; diff -> stale paths only
3. **Lexical / sparse n-grams** - anchors + selective grams; `lexical_search`
4. **Semantic** - embeddings on AST chunks (opt-in); hybrid = lexical ∪ semantic
5. **Retrieval** - `prepare_edit_context` (outline + graph neighborhood + tests, budgeted)
6. **Summaries** - template module cards; `explore_project` for task maps

`/index status|rebuild` and post-write `touch` go through this service.

## Local CI checks

From a source checkout, before push/PR:

```bash
./scripts/check.sh
```

Same test gate as `.github/workflows/check.yml` (`fmt`, `clippy -D warnings`, `test`). On Linux the build needs `pkg-config` and `libasound2-dev`. On `main`, `check.yml` then calls `.github/workflows/build.yml`: `cargo build --release` for every release target, with a check that each binary is under `target/<triple>/release/`. Tag `v*` runs `.github/workflows/release.yml`, which calls the same `build.yml` and publishes GitHub Release assets. Details: [Contributing](../CONTRIBUTING.md).

## Related guides

[README](../README.md) [Agent](agent.md) [Config](config.md)
