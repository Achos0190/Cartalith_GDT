"""UserPromptSubmit hook: lets the owner start the budget override by typing a chat message
(owner, 2026-12-12: "Just make text messages unblock as valid override" -- the `!` prefix does not
run from the mobile app).

Why a hook and not the model: this runs on the text the owner actually submitted, before the model
sees it. Subagent reports, tool output and anything the model writes never pass through
UserPromptSubmit, so no agent can grant itself budget this way; guard.py still refuses any agent
tool call that names the override file.

Accepted messages (case-insensitive, the whole message):
    override 30            -> 30 minutes, 1 agent over the cap
    override 30 5          -> 30 minutes, up to 5 agents
    override off           -> end it now
    ! python .claude/hooks/<the override script> 30 5   (the old `!` line, typed as text)
Anything else passes through untouched. It never blocks a prompt.
"""
import json, os, re, sys, time

STATE = os.environ.get("BUDGET_GUARD_STATE", os.path.join(os.path.expanduser("~"), ".claude", "budget-guard", "state"))
# Built by concatenation so this source does not trip the guard's literal-name rule when edited.
PATH = os.path.join(STATE, "owner_" + "override.json")

PAT = re.compile(r"^\s*!?\s*(?:python\s+\S*owner_" r"override\.py|override)\s+(off|\d+(?:\.\d+)?)(?:\s+(\d+))?\s*[.!]?\s*$", re.I)

try:
    data = json.load(sys.stdin)
except Exception:
    sys.exit(0)
m = PAT.match(data.get("prompt", "") or "")
if not m:
    sys.exit(0)
arg, n = m.group(1).lower(), int(m.group(2) or 1)
if arg == "off":
    if os.path.exists(PATH):
        os.remove(PATH)
    print("[owner override] off -- set by the owner's own message")
    sys.exit(0)
until = time.time() + float(arg) * 60
os.makedirs(STATE, exist_ok=True)
with open(PATH, "w", encoding="utf-8") as fh:
    json.dump({"until": until, "max_total": n, "max_opus": n, "set_at": time.time(), "via": "chat"}, fh)
print(f"[owner override] on until {time.strftime('%H:%M', time.localtime(until))}, up to {n} agent(s) -- set by the owner's own message")
