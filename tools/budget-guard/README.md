# budget-guard

One set of Claude Code hooks that turns written rules into enforced ones and paces agents to your usage budget.

## What it does

- **Agent count follows the budget.** The status line reads your live 5-hour and weekly usage. On every agent launch the guard paces toward 92 % of each 5-hour window:
  - behind pace: up to 6 agents (3 Opus);
  - on pace: 4 (2 Opus);
  - ahead of pace: 2 (1 Opus);
  - from 90 %: one last Sonnet; from 95 %: none.

  The weekly figure tightens from 90 % and stops at 97 %. A ledger counts running agents from SubagentStart and SubagentStop.
- **Model and effort per task kind**, from Anthropic's published coding data. The kind is read from the agent's short description:

  | Kind | Model and effort |
  |---|---|
  | build work | Opus medium |
  | verify or re-run | Opus high |
  | small, docs or read-only rows | Sonnet high |
  | Explore searches | Haiku medium |

  Sonnet is capped at high, because xhigh and max bought nothing measured. Write `OPUS-REQUIRED` in a brief to keep Opus. Fable is refused. Source figures are in `budget_policy.json` → `models._source`.
- **Standing rules in every brief.** A project's `agent_rules.md` is appended to every agent prompt.
- **Hard rules per project.** A project's `guard_rules.json` makes the guard refuse git stash, force-push, pushes to other branches, bulk or forbidden staging, destructive git, edits to protected paths, and any command regex you list.

## Install for all projects

    python install.py

This copies the folder to `~/.claude/budget-guard/` and adds the hooks to `~/.claude/settings.json`. A backup is written first. Your own status line is kept if you have one. Undo it with `python install.py --uninstall`.

With no project files, a project gets only the agent cap and the model mix.

## Per project (optional)

Put any of these in `<project>/.claude/hooks/`:

| File | What it sets |
|---|---|
| `budget_policy.json` | the budget, cap and model policy (default: the copy here) |
| `guard_rules.json` | hard rules (start from `guard_rules.example.json`) |
| `agent_rules.md` | rules appended to every brief (start from `agent_rules.example.md`) |

A project that ships its own copy of `guard.py` (as Cartalith does, in `.claude/hooks/`) makes the global copy step aside, so no call is judged twice.

## Limits

- The usage reading comes from the status line. If no status line runs, the guard uses the `no_usage_data` tier (3 agents, 2 Opus).
- An agent that stops while its own background shells still run counts as finished.
- A hook cannot judge whether an agent's work is good. Review stays yours.
