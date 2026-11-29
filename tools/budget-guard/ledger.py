"""budget-guard: SubagentStart / SubagentStop hook that keeps the running-agent ledger.

What it does: on SubagentStart, records the agent id with the model of the
oldest pending launch the guard logged; on SubagentStop, removes it. The guard
reads the ledger to enforce the agent cap.
Why: the cap must count what is really running, not what the coordinator remembers.
Must never: block a start or a stop; it only records and exits 0 on any error.
Known limit: an agent that stops while its own background shells run counts as finished.
A project carrying its own engine copy makes the global copy step aside.
"""
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import guard  # noqa: E402


def main():
    own = os.path.join(guard.PROJECT, ".claude", "hooks", "ledger.py")
    if os.path.exists(own) and os.path.abspath(own) != os.path.abspath(__file__):
        return
    data = json.load(sys.stdin)
    ev = data.get("hook_event_name", "")
    aid = data.get("agent_id") or data.get("subagent_id") or data.get("session_id", "?")
    d = guard.load(guard.LEDGER_FILE, {"running": {}, "pending": []})
    d.setdefault("running", {})
    d.setdefault("pending", [])
    if ev == "SubagentStart":
        model = d["pending"].pop(0)["model"] if d["pending"] else "?"
        d["running"][aid] = {"model": model, "type": data.get("agent_type", ""), "since": time.time()}
    elif ev == "SubagentStop":
        d["running"].pop(aid, None)
    os.makedirs(guard.STATE, exist_ok=True)
    with open(guard.LEDGER_FILE, "w", encoding="utf-8") as fh:
        json.dump(d, fh)


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
    sys.exit(0)
