# Two-finger paced drag through AOSP uinput (adapted from the 2026-12-13 pass's pinch2.py).
# usage: twof.py xa xb y0 y1 steps delay_ms : both fingers move vertically from y0 to y1 (a 3D tilt).
import json, sys
xa, xb, y0, y1, N, D = map(int, sys.argv[1:7])
def ai(mx): return {"value": 0, "minimum": 0, "maximum": mx, "fuzz": 0, "flat": 0, "resolution": 0}
reg = {"id": 1, "command": "register", "name": "tilttest", "vid": 6, "pid": 1, "bus": "usb",
       "configuration": [{"type": 100, "data": [1, 3]}, {"type": 101, "data": [330]},
                         {"type": 103, "data": [47, 53, 54, 57]}, {"type": 110, "data": [1]}],
       "abs_info": [{"code": 47, "info": ai(9)}, {"code": 53, "info": ai(1079)},
                    {"code": 54, "info": ai(2339)}, {"code": 57, "info": ai(65535)}]}
out = [reg, {"id": 1, "command": "delay", "duration": 2000}]
def inj(e): out.append({"id": 1, "command": "inject", "events": e + [0, 0, 0]})
inj([3, 47, 0, 3, 57, 100, 3, 53, xa, 3, 54, y0, 3, 47, 1, 3, 57, 101, 3, 53, xb, 3, 54, y0, 1, 330, 1])
for i in range(1, N + 1):
    out.append({"id": 1, "command": "delay", "duration": D})
    y = round(y0 + (y1 - y0) * i / N)
    inj([3, 47, 0, 3, 54, y, 3, 47, 1, 3, 54, y])
out.append({"id": 1, "command": "delay", "duration": D})
inj([3, 47, 0, 3, 57, -1, 3, 47, 1, 3, 57, -1, 1, 330, 0])
out.append({"id": 1, "command": "delay", "duration": 300})
print("\n".join(json.dumps(o) for o in out))
