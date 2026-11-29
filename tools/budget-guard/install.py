"""Install budget-guard for every project (user-level Claude Code settings).

What it does: copies this folder to ~/.claude/budget-guard/, and merges into
~/.claude/settings.json a PreToolUse hook (matcher Agent plus Bash/edit tools,
which do nothing unless a project ships a guard_rules.json), SubagentStart and
SubagentStop hooks for the ledger, and the status line if you have none.
Existing settings are kept; running it twice adds nothing twice.
Must never: overwrite another status line or drop existing hooks.
Usage: python install.py            (install or update)
       python install.py --uninstall (remove the hooks it added; files stay)
"""
import json, os, shutil, sys

HOME = os.path.expanduser("~")
DEST = os.path.join(HOME, ".claude", "budget-guard")
SETTINGS = os.path.join(HOME, ".claude", "settings.json")
SRC = os.path.dirname(os.path.abspath(__file__))
TAG = "budget-guard"


def cmd(script):
    return f'python -I "{os.path.join(DEST, script)}"'


def main():
    uninstall = "--uninstall" in sys.argv
    s = {}
    if os.path.exists(SETTINGS):
        with open(SETTINGS, encoding="utf-8") as fh:
            s = json.load(fh)
        shutil.copy(SETTINGS, SETTINGS + ".bak")
    hooks = s.setdefault("hooks", {})
    for ev in list(hooks):
        hooks[ev] = [g for g in hooks[ev] if not any(TAG in h.get("command", "") for h in g.get("hooks", []))]
        if not hooks[ev]:
            del hooks[ev]
    if s.get("statusLine", {}).get("command", "").find(TAG) >= 0 and uninstall:
        del s["statusLine"]
    if not uninstall:
        os.makedirs(DEST, exist_ok=True)
        for f in os.listdir(SRC):
            if f.endswith((".py", ".json", ".md")):
                shutil.copy(os.path.join(SRC, f), os.path.join(DEST, f))
        os.makedirs(os.path.join(DEST, "state"), exist_ok=True)
        hooks.setdefault("PreToolUse", []).append({"matcher": "Agent|Bash|PowerShell|Edit|Write|NotebookEdit",
            "hooks": [{"type": "command", "command": cmd("guard.py"), "timeout": 10}]})
        for ev in ("SubagentStart", "SubagentStop"):
            hooks.setdefault(ev, []).append({"hooks": [{"type": "command", "command": cmd("ledger.py"), "timeout": 10}]})
        if "statusLine" not in s:
            s["statusLine"] = {"type": "command", "command": cmd("status.py"), "refreshInterval": 60}
    if not hooks:
        s.pop("hooks", None)
    with open(SETTINGS, "w", encoding="utf-8") as fh:
        json.dump(s, fh, indent=2)
    print(("Removed" if uninstall else "Installed") + f" budget-guard ({DEST}); settings backed up to {SETTINGS}.bak")


if __name__ == "__main__":
    main()
