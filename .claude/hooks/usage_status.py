"""Status line: show usage and running agents, and save usage for the guard.

What it does: reads the status-line JSON Claude Code sends on stdin, saves it
with a timestamp to C:/cw/.cartalith_usage.json (the guard's budget source),
and prints one line: 5-hour and weekly usage, running agents and the cap.
Why: the agent cap scales with the budget (owner, 2026-11-29); a hook cannot
see usage itself, the status line can.
Must never: print secrets or fail noisily -- any error prints a plain line.
"""
import json
import os
import sys
import time

USAGE = "C:/cw/.cartalith_usage.json"
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def main():
    raw = sys.stdin.read()
    try:
        data = json.loads(raw) if raw.strip() else {}
    except ValueError:
        data = {}
    rl = data.get("rate_limits") or {}
    keep = {"saved_at": time.time(), "rate_limits": rl,
            "model": (data.get("model") or {}).get("display_name")}
    try:
        os.makedirs(os.path.dirname(USAGE), exist_ok=True)
        with open(USAGE, "w", encoding="utf-8") as fh:
            json.dump(keep, fh)
    except OSError:
        pass
    import guard  # noqa: E402  (same folder)
    tier, running, opus = guard.current_tier()
    def pct(k):
        v = (rl.get(k) or {}).get("used_percentage")
        return "?" if v is None else f"{v:.0f}%"
    print(f"5h {pct('five_hour')} | week {pct('seven_day')} | agents {running}/{tier['max_total']}"
          f" (Opus {opus}/{tier['max_opus']}) | {tier['name']}")


if __name__ == "__main__":
    try:
        main()
    except Exception:
        print("Cartalith")
