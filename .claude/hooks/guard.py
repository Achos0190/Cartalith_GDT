"""budget-guard: one PreToolUse hook for hard rules, agent caps and model choice.

What it does, per tool call (JSON on stdin, decision JSON on stdout):
- Bash / PowerShell: refuses commands that break the project's rules file
  (`guard_rules.json`): git stash, force-push, pushes to other branches, bulk
  staging, forbidden staged files, destructive git, and any regex rule.
- Edit / Write / NotebookEdit: refuses edits to protected paths.
- Agent: caps the number of agents and Opus agents by the live 5-hour and
  weekly usage (paced toward a target share of each 5-hour window), picks the
  model and effort from the task kind, refuses denied models, and appends the
  project's standing rules (`agent_rules.md`) to the brief.

Config is looked up per project first (`$CLAUDE_PROJECT_DIR/.claude/hooks/`,
then `.claude/`), then beside this script. A project with no rules file gets
only the agent part. State (usage reading, agent ledger) is account-wide and
lives in `~/.claude/budget-guard/state/` unless BUDGET_GUARD_STATE is set.

Why: rules written only in briefs were missed (Cartalith MISTAKES.md,
2026-11-28/29); the owner asked for hard rules and a budget-paced agent count.

Must never: fail closed on its own bug. Any exception lets the call through,
so a guard bug cannot halt work. A project that carries its own copy of this
engine (`.claude/hooks/guard.py` with ENGINE_MARK) makes the global copy step
aside, so a call is never judged twice.
"""
import fnmatch
import json
import os
import re
import sys
import time

ENGINE_MARK = "budget-guard engine v1"
HERE = os.path.dirname(os.path.abspath(__file__))
PROJECT = os.environ.get("CLAUDE_PROJECT_DIR", os.getcwd())
STATE = os.environ.get("BUDGET_GUARD_STATE", os.path.join(os.path.expanduser("~"), ".claude", "budget-guard", "state"))
USAGE_FILE = os.path.join(STATE, "usage.json")
LEDGER_FILE = os.path.join(STATE, "agents.json")
# Owner override (owner, 2026-12-12: "Can't we build on a user mandated override"). The OWNER writes this
# file by hand (e.g. `! python .claude/hooks/owner_override.py 30`); guard_rules.json refuses any tool call that
# names it, so an agent can never grant itself budget. While its "until" is in the future, the budget tiers
# (pace, week tight, week stop, 5-hour stop) are replaced by its own max_total/max_opus. It never lifts the
# hard rules, the model policy or the Fable gate.
OVERRIDE_FILE = os.path.join(STATE, "owner_override.json")
RULES_MARK = "<!-- budget-guard standing rules -->"


def find(name):
    """Return the first config file called `name`: project hooks dir, project .claude, beside this script."""
    for d in (os.path.join(PROJECT, ".claude", "hooks"), os.path.join(PROJECT, ".claude"), HERE):
        p = os.path.join(d, name)
        if os.path.exists(p):
            return p
    return None


def load(path, default):
    try:
        with open(path, encoding="utf-8") as fh:
            return json.load(fh)
    except (OSError, ValueError, TypeError):
        return default


def deny(reason):
    """Refuse the call and tell the model which rule it broke."""
    print(json.dumps({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": "Hard rule: " + reason,
    }}))
    sys.exit(0)


def yields_to_project_copy():
    """True when this is the global copy and the project ships its own engine."""
    own = os.path.join(PROJECT, ".claude", "hooks", "guard.py")
    if os.path.abspath(own) == os.path.abspath(__file__) or not os.path.exists(own):
        return False
    try:
        with open(own, encoding="utf-8") as fh:
            return ENGINE_MARK in fh.read()
    except OSError:
        return False


# ---------------------------------------------------------------- commands

def segments(cmd):
    """Split a shell line into command segments; quoted text and heredocs are blanked first,
    so a commit message or a script body that mentions a forbidden command does not trip a rule."""
    body = re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b", " ", cmd, flags=re.S)
    body = re.sub(r"'[^']*'", "''", body)
    body = re.sub(r'"[^"]*"', '""', body)
    for seg in re.split(r"&&|\|\||[;|\n]", body):
        seg = re.sub(r"^(cd\s+\S+\s*|[A-Z_]+=\S+\s+)+", "", seg.strip())
        if seg:
            yield seg


def check_command(cmd, rules):
    """Apply the rules file to one Bash or PowerShell command."""
    g = rules.get("git", {})
    for r in rules.get("command_rules", []):
        fl = re.I if r.get("ignore_case") else 0
        if r.get("scope") == "command":
            if re.search(r["regex"], cmd, fl) and (not r.get("and_regex") or re.search(r["and_regex"], cmd, fl)):
                deny(r["reason"])
    for seg in segments(cmd):
        for r in rules.get("command_rules", []):
            if r.get("scope") == "command":
                continue
            fl = re.I if r.get("ignore_case") else 0
            if re.search(r["regex"], seg, fl) and (not r.get("and_regex") or re.search(r["and_regex"], seg, fl)):
                deny(r["reason"])
        words = seg.split()
        if len(words) < 2 or words[0].lower() not in ("git", "git.exe"):
            continue
        sub, args = words[1], words[2:]
        if sub == "stash" and g.get("deny_stash"):
            deny("never git stash: stashes are shared across worktrees")
        if sub == "push":
            if g.get("deny_force_push") and any(a in ("-f", "--mirror", "--delete", "-d") or a.startswith("--force") for a in args):
                deny("never force-push or delete remote branches")
            allowed = g.get("allowed_push_branches")
            refs = [a for a in args if not a.startswith("-")][1:]
            if allowed is not None:
                if not refs:
                    deny("push with explicit refspecs only, to: " + ", ".join(allowed))
                for ref in refs:
                    if ref.startswith("+") and g.get("deny_force_push"):
                        deny("never force-push (+refspec)")
                    dst = (ref.split(":", 1)[1] if ":" in ref else ref).removeprefix("refs/heads/")
                    if dst not in allowed:
                        deny(f"push only to {', '.join(allowed)}, not '{dst}'")
        if sub == "add":
            if g.get("explicit_paths_only") and any(a in ("-A", "--all", ".", "-u", "--update", "*", ":/") for a in args):
                deny("stage explicit paths only (no -A, -u or .)")
            if g.get("deny_stage_regex") and any(re.search(g["deny_stage_regex"], a) for a in args):
                deny("never stage files matching " + g["deny_stage_regex"])
        if sub == "commit" and g.get("explicit_paths_only") and \
                any(re.fullmatch(r"-[a-zA-Z]*a[a-zA-Z]*", a) or a == "--all" for a in args):
            deny("commit staged explicit paths only (no commit -a)")
        if g.get("deny_destructive"):
            if sub == "reset" and "--hard" in args:
                deny("no git reset --hard; ask the owner")
            if sub == "clean" and any(a.startswith("-") and "f" in a for a in args):
                deny("no git clean -f; ask the owner")
            if sub == "checkout" and "--" in args and args[-1] in (".", "--"):
                deny("no git checkout -- . (discards work); restore named files only")


# ------------------------------------------------------------------- paths

def repo_rel(path):
    """Return (repo root, path relative to it) for a path inside a git checkout."""
    p = os.path.abspath(path)
    d = os.path.dirname(p)
    while True:
        if os.path.exists(os.path.join(d, ".git")):
            return d, os.path.relpath(p, d).replace("\\", "/")
        nd = os.path.dirname(d)
        if nd == d:
            return None, p.replace("\\", "/")
        d = nd


def check_path(path, rules):
    """Apply the protected-path rules to one edit target."""
    for r in rules.get("protected_path_regex", []):
        if re.search(r["regex"], path, re.I):
            deny(r["reason"])
    root, rel = repo_rel(path)
    if root is None:
        return
    for r in rules.get("protected_paths", []):
        # "except" lists exact repo-relative paths the owner allowed inside a protected glob
        # (owner, 2026-12-08: the done log under archive/).
        if fnmatch.fnmatch(rel, r["glob"]) and rel not in r.get("except", []):
            deny(r["reason"])


# ------------------------------------------------------------------ agents

def current_tier(pol):
    """Return (tier, running agents, running Opus agents) from the policy, the usage reading and the ledger.

    Pacing: the target for now is target_pct x the elapsed share of the
    5-hour window; behind it the cap rises, ahead of it the cap falls; near
    the target only one last cheap agent, at the hard stop none. The weekly
    figure tightens and stops. A reading older than 30 minutes counts as
    missing, so a stale reading never keeps the cap high.
    """
    led = load(LEDGER_FILE, {"running": {}})
    now = time.time()
    stale = pol.get("stale_agent_hours", 8) * 3600
    run = [a for a in led.get("running", {}).values() if now - a.get("since", now) < stale]
    running = len(run)
    opus = sum(1 for a in run if a.get("model") in ("opus", "?"))
    use = load(USAGE_FILE, {})
    rl = use.get("rate_limits") or {}
    h5 = (rl.get("five_hour") or {}).get("used_percentage")
    wk = (rl.get("seven_day") or {}).get("used_percentage")
    if h5 is None or wk is None or now - use.get("saved_at", 0) > 1800:
        # The owner's override also counts when the usage reading is missing (the desktop app supplies none).
        ov = load(OVERRIDE_FILE, {})
        if ov.get("until", 0) > now:
            name = f"owner override until {time.strftime('%H:%M', time.localtime(ov['until']))} (no usage data)"
            return {"name": name, "max_total": int(ov.get("max_total", 1)), "max_opus": int(ov.get("max_opus", 1))}, running, opus
        return dict(pol.get("no_usage_data", {"name": "no usage data", "max_total": 3, "max_opus": 2})), running, opus
    ov = load(OVERRIDE_FILE, {})
    if ov.get("until", 0) > now:
        name = f"owner override until {time.strftime('%H:%M', time.localtime(ov['until']))} (5h {h5:.0f}%, week {wk:.0f}%)"
        return {"name": name, "max_total": int(ov.get("max_total", 1)), "max_opus": int(ov.get("max_opus", 1))}, running, opus
    w = pol.get("week", {})
    if wk >= w.get("stop_from_pct", 97) or h5 >= pol.get("five_hour_hard_stop_pct", 95):
        return {"name": f"stop (5h {h5:.0f}%, week {wk:.0f}%)", "max_total": 0, "max_opus": 0}, running, opus
    nt = pol.get("near_target", {})
    target = pol.get("five_hour_target_pct", 92)
    if h5 >= nt.get("from_pct", 90):
        t = dict(nt)
    else:
        win = pol.get("five_hour_window_hours", 5) * 3600
        try:
            elapsed = min(1.0, max(0.05, 1 - (float((rl.get("five_hour") or {}).get("resets_at")) - now) / win))
        except (TypeError, ValueError):
            elapsed = 0.5
        ratio = h5 / (target * elapsed)
        t = next(dict(p) for p in pol.get("pace", []) if ratio < p["below_ratio"])
        t["name"] += f" ({h5:.0f}% of 5h, target now {target * elapsed:.0f}%)"
    if wk >= w.get("tight_from_pct", 90):
        t["max_total"] = min(t["max_total"], w.get("tight_max_total", 2))
        t["max_opus"] = min(t["max_opus"], w.get("tight_max_opus", 1))
        t["name"] += f", week {wk:.0f}% tight"
    return t, running, opus


def log_pending(model):
    """Note a launch's model so the ledger can label the agent when it starts."""
    led = load(LEDGER_FILE, {"running": {}, "pending": []})
    led.setdefault("pending", []).append({"model": model, "at": time.time()})
    led["pending"] = [p for p in led["pending"] if time.time() - p["at"] < 600]
    os.makedirs(STATE, exist_ok=True)
    with open(LEDGER_FILE, "w", encoding="utf-8") as fh:
        json.dump(led, fh)


def check_agent(ti):
    """Cap, model, effort and standing rules for one agent launch."""
    pol = load(find("budget_policy.json"), {})
    mp = pol.get("models", {})
    new = dict(ti)
    prompt = ti.get("prompt", "")
    if (ti.get("model") or "").lower() in mp.get("deny_models", []) and             mp.get("deny_models_override_marker", "MODEL-ALLOWED") not in prompt:
        deny(f"no new {ti.get('model')} agents ({pol.get('deny_reason', 'policy')})")
    # Task kind from the short description (every brief says "verify" somewhere).
    desc = ti.get("description", "").lower()
    rule = next((r for r in mp.get("rules", []) if not r["words"] or any(w in desc for w in r["words"])),
                {"model": "opus", "effort": "medium"})
    rule = mp.get("subagent_types", {}).get(ti.get("subagent_type", ""), rule)
    model = (ti.get("model") or rule["model"]).lower()
    effort = (ti.get("effort") or rule.get("effort") or "medium").lower()
    if ti.get("model") and ti["model"].lower() != rule["model"] and not ti.get("effort"):
        effort = mp.get("default_effort_by_model", {}).get(model, effort)  # e.g. Sonnet asked for: its measured best is high
    fork = ti.get("subagent_type") == "fork"
    if fork:
        model = "opus"  # a fork always runs on the session's model
    tier, running, opus = current_tier(pol)
    if running >= tier["max_total"]:
        deny(f"agent cap reached: {running} running, '{tier['name']}' allows {tier['max_total']}. Wait for an agent to report.")
    required = mp.get("opus_required_marker", "OPUS-REQUIRED") in prompt
    if model == "opus" and opus >= tier["max_opus"]:
        if required or fork:
            deny(f"Opus cap reached: {opus} Opus running, '{tier['name']}' allows {tier['max_opus']}; wait for an Opus agent to report.")
        fb = mp.get("opus_full_fallback", {"model": "sonnet", "effort": "high"})
        model, effort = fb["model"], fb["effort"]
    order = ["low", "medium", "high", "xhigh", "max"]
    cap = mp.get("max_effort_by_model", {}).get(model)
    if cap and effort in order and order.index(effort) > order.index(cap):
        effort = cap
    if not fork:
        new["model"], new["effort"] = model, effort
    rules_md = find("agent_rules.md")
    if rules_md and RULES_MARK not in prompt:
        with open(rules_md, encoding="utf-8") as fh:
            new["prompt"] = prompt.rstrip() + "\n\n" + RULES_MARK + "\n" + fh.read()
    log_pending(model)
    print(json.dumps({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "allow",
        "permissionDecisionReason": f"{tier['name']}: {running + 1}/{tier['max_total']} agents, {model} at {effort}",
        "updatedInput": new,
    }}))


def main():
    if yields_to_project_copy():
        return
    data = json.load(sys.stdin)
    tool = data.get("tool_name", "")
    ti = data.get("tool_input", {}) or {}
    rules = load(find("guard_rules.json"), {})
    if tool in ("Bash", "PowerShell"):
        check_command(ti.get("command", ""), rules)
    elif tool in ("Edit", "Write", "NotebookEdit"):
        check_path(ti.get("file_path") or ti.get("notebook_path") or "", rules)
    elif tool == "Agent":
        check_agent(ti)


if __name__ == "__main__":
    try:
        main()
    except SystemExit:
        raise
    except Exception:
        pass
    sys.exit(0)
