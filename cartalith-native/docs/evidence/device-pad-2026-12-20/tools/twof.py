# Two-finger paced gesture through AOSP uinput (adapted from the 6T pass's twof.py, itself from 2026-12-13's pinch2.py).
# usage: twof.py ax0 ay0 bx0 by0 ax1 ay1 bx1 by1 steps delay_ms   (landscape device px; both fingers move linearly)
# The virtual touchscreen is declared 3392 x 2400 (the Pad's landscape screencap size).
import json, sys
ax0, ay0, bx0, by0, ax1, ay1, bx1, by1, N, D = map(int, sys.argv[1:11])
def ai(mx): return {"value": 0, "minimum": 0, "maximum": mx, "fuzz": 0, "flat": 0, "resolution": 0}
reg = {"id": 1, "command": "register", "name": "padtwof", "vid": 6, "pid": 1, "bus": "usb",
       "configuration": [{"type": 100, "data": [1, 3]}, {"type": 101, "data": [330]},
                         {"type": 103, "data": [47, 53, 54, 57]}, {"type": 110, "data": [1]}],
       "abs_info": [{"code": 47, "info": ai(9)}, {"code": 53, "info": ai(3391)},
                    {"code": 54, "info": ai(2399)}, {"code": 57, "info": ai(65535)}]}
out = [reg, {"id": 1, "command": "delay", "duration": 2000}]
def inj(e): out.append({"id": 1, "command": "inject", "events": e + [0, 0, 0]})
inj([3, 47, 0, 3, 57, 100, 3, 53, ax0, 3, 54, ay0, 3, 47, 1, 3, 57, 101, 3, 53, bx0, 3, 54, by0, 1, 330, 1])
for i in range(1, N + 1):
    out.append({"id": 1, "command": "delay", "duration": D})
    f = i / N
    L = lambda a, b: round(a + (b - a) * f)
    inj([3, 47, 0, 3, 53, L(ax0, ax1), 3, 54, L(ay0, ay1), 3, 47, 1, 3, 53, L(bx0, bx1), 3, 54, L(by0, by1)])
out.append({"id": 1, "command": "delay", "duration": D})
inj([3, 47, 0, 3, 57, -1, 3, 47, 1, 3, 57, -1, 1, 330, 0])
out.append({"id": 1, "command": "delay", "duration": 300})
print("\n".join(json.dumps(o) for o in out))
