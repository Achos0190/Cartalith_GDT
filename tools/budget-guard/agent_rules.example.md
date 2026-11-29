## Standing rules (appended to every agent brief by budget-guard)

Copy this file to `<project>/.claude/hooks/agent_rules.md` and write your project's rules here. They are appended to every agent brief, so none can be left out.

- Re-check every task at its code before believing it is still open.
- The simplest change that works; no speculative abstractions.
- Every fix gets a test that fails without it.
- Green means the full test suite passes on the final tree.
- Stage explicit paths only; never force-push.
