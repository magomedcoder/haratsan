# Reference

## Exit codes

| Code | Meaning                                                                                                                   |
| ---- | ------------------------------------------------------------------------------------------------------------------------- |
| `0`  | Success                                                                                                                   |
| `1`  | Generic error                                                                                                             |
| `2`  | No goals in plan (`NO_GOALS`); security fail-on is a CI-gate helper / TUI display, not a typical `/security` process exit |
| `3`  | Model / LLM unavailable                                                                                                   |
| `5`  | Path / write policy / update confirmation required                                                                        |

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

Order: `--locale` -> `HARATSAN_LOCALE` -> `LC_*`/`LANG` -> default `en` -> else `locale` in toml if not forced.

## Important paths

### Home (`~/.haratsan/` or `$HARATSAN_HOME`)

| Path                 | Role           |
| -------------------- | -------------- |
| `haratsan.toml`      | Config         |
| `model` / `provider` | Active ids     |
| `sessions/<id>/`     | Named chats    |
| `workflows/`         | Workflow files |
| `logs/tui.log`       | TUI log        |

### Workspace (`.haratsan/`)

| Path                       | Role                                                                                                   |
| -------------------------- | ------------------------------------------------------------------------------------------------------ |
| `session_id`               | Pointer to active session (UI focus; parallel tabs keep their own ids)                                 |
| `plan.json`                | Test plan                                                                                              |
| `audit.jsonl`              | Tool / security audit                                                                                  |
| `checkpoints/`             | Rewind                                                                                                 |
| `wiki/`, `docs/`           | Wiki / document caches                                                                                 |
| `traces/`, `*repair*`      | Pipeline artifacts                                                                                     |
| `workspace/<hash>/`        | Analysis caches (graph / chunks / embeddings), not a legacy `graph.json`                               |
| `workspace/<hash>/chunks/` | AST chunk store (`chunks.jsonl` + `meta.json`) - shared input for embeddings / later lexical+retrieval |

## Analysis: AST chunking

Source is split once for index layers (not fixed-size windows, not whole-file dumps):

- **Boundaries:** tree-sitter defs - function / method / class / module / block
- **Chunk fields:** `chunk_id`, file, line/byte range, `kind`, symbol/qualname, `parent_chunk_id`, `text_hash`, indexed `text`
- **Overlap:** docs/attrs + a few context lines at boundaries only (neighbor bodies are not merged)
- **Fallback:** non-code or parse miss -> lexical windows with `kind=fallback`
- **API:** `haratsan-analysis::chunking` (`AstChunker`, `ChunkStore`, `ensure_chunk_store`)

Embeddings reuse the same AST slices. Lexical/trigram and retrieval packages build on this store next.

## Local CI checks

From a source checkout, before push/PR:

```bash
./scripts/check.sh
```

Same steps as `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `test`). Details: [Contributing](../CONTRIBUTING.md).

## Related guides

[Getting started](getting-started.md) [Modes](modes.md) [Coding](coding.md) [Testing](testing.md) [Config](config.md)
