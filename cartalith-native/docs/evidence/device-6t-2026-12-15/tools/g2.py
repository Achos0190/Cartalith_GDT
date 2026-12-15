# Two-finger paced gesture through AOSP uinput (adapted from the 2026-12-14 pass's twof.py).
# usage: g2.py xa0 ya0 xa1 ya1 xb0 yb0 xb1 yb1 steps delay_ms
import json, sys
xa0, ya0, xa1, ya1, xb0, yb0, xb1, yb1, N, D = map(int, sys.argv[1:11])
def ai(mx): return {"value": 0, "minimum": 0, "maximum": mx, "fuzz": 0, "flat": 0, "resolution": 0}
reg = {"id": 1, "command": "register", "name": "g2test", "vid": 6, "pid": 1, "bus": "usb",
       "configuration": [{"type": 100, "data": [1, 3]}, {"type": 101, "data": [330]},
                         {"type": 103, "data": [47, 53, 54, 57]}, {"type": 110, "data": [1]}],
       "abs_info": [{"code": 47, "info": ai(9)}, {"code": 53, "info": ai(1079)},
                    {"code": 54, "info": ai(2339)}, {"code": 57, "info": ai(65535)}]}
out = [reg, {"id": 1, "command": "delay", "duration": 2000}]
def inj(e): out.append({"id": 1, "command": "inject", "events": e + [0, 0, 0]})
inj([3, 47, 0, 3, 57, 100, 3, 53, xa0, 3, 54, ya0, 3, 47, 1, 3, 57, 101, 3, 53, xb0, 3, 54, yb0, 1, 330, 1])
for i in range(1, N + 1):
    out.append({"id": 1, "command": "delay", "duration": D})
    f = i / N
    inj([3, 47, 0, 3, 53, round(xa0 + (xa1 - xa0) * f), 3, 54, round(ya0 + (ya1 - ya0) * f),
         3, 47, 1, 3, 53, round(xb0 + (xb1 - xb0) * f), 3, 54, round(yb0 + (yb1 - yb0) * f)])
out.append({"id": 1, "command": "delay", "duration": D})
inj([3, 47, 0, 3, 57, -1, 3, 47, 1, 3, 57, -1, 1, 330, 0])
out.append({"id": 1, "command": "delay", "duration": 300})
print("\n".join(json.dumps(o) for o in out))
