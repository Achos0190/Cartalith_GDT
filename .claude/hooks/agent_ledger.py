"""SubagentStart / SubagentStop hook: keep the list of running agents.

What it does: on SubagentStart, records the agent id and takes the model from
the oldest pending launch the guard logged; on SubagentStop, removes the id.
The list lives in C:/cw/.cartalith_agents.json and the guard reads it to
enforce the cap.
Why: the cap must count what is really running, not what the coordinator
remembers (owner, 2026-11-29).
Must never: block a start or a stop -- it only records, and exits 0 on error.
Known limit: an agent that stops while its own background shells still run
counts as finished.
"""
import json
import sys
import time

LEDGER = "C:/cw/.cartalith_agents.json"


def load():
    try:
        with open(LEDGER, encoding="utf-8") as fh:
            return json.load(fh)
    except (OSError, ValueError):
        return {"running": {}, "pending": []}


def save(d):
    with open(LEDGER, "w", encoding="utf-8") as fh:
        json.dump(d, fh)


def main():
    data = json.load(sys.stdin)
    ev = data.get("hook_event_name", "")
    aid = data.get("agent_id") or data.get("subagent_id") or data.get("session_id", "?")
    d = load()
    d.setdefault("running", {})
    d.setdefault("pending", [])
    if ev == "SubagentStart":
        model = d["pending"].pop(0)["model"] if d["pending"] else "?"
        d["running"][aid] = {"model": model, "type": data.get("agent_type", ""), "since": time.time()}
    elif ev == "SubagentStop":
        d["running"].pop(aid, None)
    save(d)


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
    sys.exit(0)
