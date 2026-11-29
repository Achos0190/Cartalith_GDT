"""Cartalith hard rules, enforced before every tool call (PreToolUse hook).

What it does: reads the hook's JSON from stdin and refuses a Bash/PowerShell
command, a file edit or an agent launch that breaks a standing project rule.
Agent launches are not refused: the standard rules block
(`.claude/hooks/agent_rules.md`) is appended to every agent prompt, so a rule
can never be left out of a brief.

Why: these rules lived only as text copied into briefs, and slips happened
(MISTAKES.md, 2026-11-28/29; owner: "set it up so the slips can't happen").

Must never: block a command the rules allow, or fail closed on its own bug --
any exception lets the call through (exit 0) so a guard bug cannot halt work.
Sources for each rule: CLAUDE.md, MISTAKES.md and the owner's memory rules
(no git stash; never force-push; push only to the two branches; explicit
paths only; never stage .import/.uid/project.godot; never edit reference/,
html/ or the retired CHANGELOG; never touch owner saves; never uninstall or
clear app data on a device; never kill every Godot; never `timeout`;
searches stay inside the Cartalith folder or C:/cw).
"""
import json
import os
import re
import sys

ALLOWED_PUSH = {"main", "claude/cartalith-rust-godot-setup-lhgtgh"}
OWNER_SAVES = re.compile(r"Persoonlijk[/\\]+Writing[/\\]+CARTALITH", re.I)
RULES_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "agent_rules.md")
RULES_MARK = "<!-- cartalith-hard-rules -->"


def deny(reason):
    """Refuse the call and tell the model which rule it broke."""
    print(json.dumps({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": "Cartalith hard rule: " + reason,
    }}))
    sys.exit(0)


def segments(cmd):
    """Split a shell line into command segments at ; && || | and newlines.

    Quoted text is blanked first so a commit message or a heredoc body that
    mentions a forbidden command does not trip the guard.
    """
    body = re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b", " ", cmd, flags=re.S)
    body = re.sub(r"'[^']*'", "''", body)
    body = re.sub(r'"[^"]*"', '""', body)
    for seg in re.split(r"&&|\|\||[;|\n]", body):
        seg = seg.strip()
        seg = re.sub(r"^(cd\s+\S+\s*|[A-Z_]+=\S+\s+)+", "", seg)
        if seg:
            yield seg


def check_command(cmd):
    """Apply the shell-command rules to one Bash or PowerShell command."""
    if OWNER_SAVES.search(cmd) and re.search(r"\b(rm|mv|del|Remove-Item|Move-Item)\b|>", cmd):
        deny("owner saves in D:\\...\\Writing\\CARTALITH are read-only; copy them out first")
    for seg in segments(cmd):
        words = seg.split()
        head = words[0].lower() if words else ""
        if head == "timeout":
            deny("never use `timeout` (MISTAKES #26); use run_in_background or a bounded loop")
        if head in ("git", "git.exe") and len(words) > 1:
            sub = words[1]
            args = words[2:]
            if sub == "stash":
                deny("never git stash: stashes are shared across worktrees")
            if sub == "push":
                if any(a in ("-f", "--force", "--force-with-lease", "--mirror", "--delete", "-d")
                       or a.startswith("--force") for a in args):
                    deny("never force-push or delete remote branches")
                refs = [a for a in args if not a.startswith("-")][1:]
                if not refs:
                    deny("push with explicit refspecs only: git push origin HEAD:main HEAD:claude/cartalith-rust-godot-setup-lhgtgh")
                for r in refs:
                    if r.startswith("+"):
                        deny("never force-push (+refspec)")
                    dst = r.split(":", 1)[1] if ":" in r else r
                    dst = dst.removeprefix("refs/heads/")
                    if dst not in ALLOWED_PUSH:
                        deny(f"push only to main and claude/cartalith-rust-godot-setup-lhgtgh, not '{dst}'")
            if sub == "add":
                if any(a in ("-A", "--all", ".", "-u", "--update", "*", ":/") for a in args):
                    deny("stage explicit paths only (no -A, -u or .)")
                if any(re.search(r"\.(import|uid)$|project\.godot$", a) for a in args):
                    deny("never stage .import, .uid or project.godot")
            if sub == "commit" and any(re.fullmatch(r"-[a-zA-Z]*a[a-zA-Z]*", a) or a == "--all" for a in args):
                deny("commit staged explicit paths only (no commit -a)")
            if sub == "reset" and "--hard" in args:
                deny("no git reset --hard; ask the owner")
            if sub == "clean" and any(a.startswith("-") and "f" in a for a in args):
                deny("no git clean -f; ask the owner")
            if sub == "checkout" and "--" in args and args[-1] in (".", "--"):
                deny("no git checkout -- . (discards work); restore named files only")
        if head == "adb" and re.search(r"\b(uninstall|pm\s+clear|pm\s+uninstall)\b", seg):
            deny("never uninstall the app or clear its data on a device; adb install -r only")
        if re.match(r"(taskkill|stop-process)\b", head, re.I) and re.search(r"godot", seg, re.I) and \
                re.search(r"/im\b|-name\b|-processname\b", seg, re.I):
            deny("never kill Godot by name; stop only processes whose command line names your own worktree")
        if head in ("find", "grep", "rg", "get-childitem", "gci", "ls", "dir") and \
                re.search(r"(^|\s)(/|/c/?|/d/?|[cCdD]:[/\\]?|~/?|\$HOME/?|/c/Users/?|/c/Users/Vincent/?|C:[/\\]Users([/\\]Vincent)?[/\\]?)(\s|$)", seg) and \
                re.search(r"(^|\s)(-r|-R|-rn|-Rn|--recursive|-Recurse)\b|^find\b|^rg\b", seg, re.I):
            deny("searches stay inside the Cartalith folder or C:/cw, never a drive or the home folder")


def repo_rel(path):
    """Return (repo_root, path relative to it) for a path inside a git checkout."""
    p = os.path.abspath(path)
    d = os.path.dirname(p)
    while True:
        if os.path.exists(os.path.join(d, ".git")):
            return d, os.path.relpath(p, d).replace("\\", "/")
        nd = os.path.dirname(d)
        if nd == d:
            return None, p.replace("\\", "/")
        d = nd


def check_path(path):
    """Apply the file-editing rules to one target path."""
    if OWNER_SAVES.search(path):
        deny("owner saves are read-only; work on a copy in C:/cw/owner_repro")
    root, rel = repo_rel(path)
    if root is None:
        return
    if rel.startswith("reference/"):
        deny("reference/ holds frozen snapshots; never edit them")
    if rel.startswith("html/"):
        deny("no HTML work (owner, 2026-11-08); html/ is on hold")
    if rel == "cartalith-native/docs/CHANGELOG.md":
        deny("the port's CHANGELOG.md is retired; record progress in STATUS.md")


def main():
    data = json.load(sys.stdin)
    tool = data.get("tool_name", "")
    ti = data.get("tool_input", {}) or {}
    if tool in ("Bash", "PowerShell"):
        check_command(ti.get("command", ""))
    elif tool in ("Edit", "Write", "NotebookEdit"):
        check_path(ti.get("file_path") or ti.get("notebook_path") or "")
    elif tool == "Agent":
        prompt = ti.get("prompt", "")
        if RULES_MARK not in prompt and os.path.exists(RULES_FILE):
            with open(RULES_FILE, encoding="utf-8") as fh:
                rules = fh.read()
            new = dict(ti)
            new["prompt"] = prompt.rstrip() + "\n\n" + RULES_MARK + "\n" + rules
            print(json.dumps({"hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "allow",
                "updatedInput": new,
            }}))
    sys.exit(0)


if __name__ == "__main__":
    try:
        main()
    except SystemExit:
        raise
    except Exception:
        sys.exit(0)
