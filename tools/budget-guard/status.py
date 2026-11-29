"""budget-guard: status line that shows usage and agents, and saves usage for the guard.

What it does: saves the rate_limits Claude Code sends the status line to the
shared state folder (the guard's only usage source), then prints one line:
5-hour and weekly usage, running agents and the cap's tier.
Why: a hook cannot see usage; the status line can.
Must never: print secrets or fail noisily; any error prints a plain word.
"""
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import guard  # noqa: E402


def main():
    raw = sys.stdin.read()
    try:
        data = json.loads(raw) if raw.strip() else {}
    except ValueError:
        data = {}
    rl = data.get("rate_limits") or {}
    os.makedirs(guard.STATE, exist_ok=True)
    with open(guard.USAGE_FILE, "w", encoding="utf-8") as fh:
        json.dump({"saved_at": time.time(), "rate_limits": rl,
                   "model": (data.get("model") or {}).get("display_name")}, fh)
    tier, running, opus = guard.current_tier(guard.load(guard.find("budget_policy.json"), {}))

    def pct(k):
        v = (rl.get(k) or {}).get("used_percentage")
        return "?" if v is None else f"{v:.0f}%"
    print(f"5h {pct('five_hour')} | week {pct('seven_day')} | agents {running}/{tier['max_total']}"
          f" (Opus {opus}/{tier['max_opus']}) | {tier['name']}")


if __name__ == "__main__":
    try:
        main()
    except Exception:
        print("budget-guard")
