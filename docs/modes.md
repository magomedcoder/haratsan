# Modes

## Agent mode: `coding` vs `tests`

| Mode                 | How to set                                                 | What it means                                                                   |
| -------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------- |
| **coding** (default) | `--mode coding`, `[agent] mode = "coding"`, `/mode coding` | Agent may edit production sources (still blocked by path escape / denylist)     |
| **tests**            | `--mode tests`, `mode = "tests"`, `/mode tests`            | Writes go through language-adapter test paths (`path_allowed` / `suggest_path`) |

```bash
haratsan --mode coding /project
haratsan --mode tests /project
```

In TUI: `/mode` shows current; `/mode coding|tests` switches. For tests pipeline use `/tests`.

Config:

```toml
[agent]
mode = "coding"
```

## Agent loop (write-first)

In both `coding` and `tests` the agent is instructed to:

1. **Clarify** unclear goals/paths/constraints with questions in chat (no tools that turn).
2. **Explore**, then **write files** via tools (`write_file` / `apply_patch` / `write_test`) - not dump full sources into chat.
3. **Verify** (`run_tests` / `run_argv`), repair on failure until green or limits.
4. **Summarize** briefly (paths + check status).

Reply to clarifying questions with the next chat message. The agent loop has **no** turn/tool-call cap (runs until done or cancel). Optional wall clock: `[run] agent_deadline_secs`. Test pipeline still uses `repair_attempts`.

## Plan mode

Temporary “explore then propose” mode for the agent:

1. `/plan_mode on` - writes blocked; read/analysis/git/web/wiki/docs/MCP/`propose_plan` only
2. Agent calls `propose_plan` (or you use `/propose_plan`)
3. Approve: `/plan_mode approve` (or overlay **a**) / reject: `/plan_mode reject`

```text
/plan_mode on|off|approve|reject
/plan_mode          # toggle
```

Not the same as `/plan` / `/tests` coverage plan (`.haratsan/plan.json`).

## Permissions

Controls confirmations for **Write** and **Shell** tools.

| Mode       | Meaning                                                                     |
| ---------- | --------------------------------------------------------------------------- |
| `auto`     | Approve writes/shell (default when `run.agent_auto_approve = true`)         |
| `prompt`   | Ask each time (CLI)                                                         |
| `readonly` | Deny writes unless confirmed (typical TUI start when auto_approve is false) |
| `dry-run`  | Simulate; no side effects                                                   |

```bash
# Launch dry-run TUI
haratsan /project --dry-run

# TUI
/permissions
/permissions auto|prompt|readonly
/permissions show
```

Also in config:

```toml
[run]
agent_auto_approve = true

[permissions]
tool_allowlist = []   # empty = all non-denylisted tools allowed
tool_denylist = []
```

Path escape outside the project root always fails (exit `5`), regardless of approve.

## Related

- [Coding](coding.md) [Testing](testing.md) [Config](config.md) [Reference](reference.md)
