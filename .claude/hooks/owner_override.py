"""Owner-only budget override for guard.py (owner, 2026-12-12).

Run it YOURSELF from the Claude prompt with the `!` prefix, e.g.
    ! python .claude/hooks/owner_override.py 30        # 30 minutes, 1 agent
    ! python .claude/hooks/owner_override.py 60 2      # 60 minutes, up to 2 agents
    ! python .claude/hooks/owner_override.py off       # end it now
While it lasts, guard.py ignores the budget tiers (pace, weekly and 5-hour stops) and allows the given
number of agents. Hard rules, model policy and the Fable gate still apply. guard_rules.json refuses any
agent tool call that names this override, so only the owner can start one.
"""
import json, os, sys, time

STATE = os.environ.get("BUDGET_GUARD_STATE", os.path.join(os.path.expanduser("~"), ".claude", "budget-guard", "state"))
PATH = os.path.join(STATE, "owner_override.json")

arg = sys.argv[1] if len(sys.argv) > 1 else ""
if arg == "off":
    if os.path.exists(PATH):
        os.remove(PATH)
    print("override off")
    sys.exit(0)
try:
    minutes = float(arg)
except ValueError:
    sys.exit("usage: owner_override.py <minutes> [max_agents] | off")
n = int(sys.argv[2]) if len(sys.argv) > 2 else 1
os.makedirs(STATE, exist_ok=True)
until = time.time() + minutes * 60
with open(PATH, "w", encoding="utf-8") as fh:
    json.dump({"until": until, "max_total": n, "max_opus": n, "set_at": time.time()}, fh)
print(f"override on until {time.strftime('%H:%M', time.localtime(until))}, {n} agent(s)")
