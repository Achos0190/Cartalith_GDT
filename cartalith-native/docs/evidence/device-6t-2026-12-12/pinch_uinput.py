# Generates the uinput JSON for a real two-finger pinch (ANDROID_BUILD_SCOPE.md 2.2 recipe).
# usage: python pinch_uinput.py y x0a x0b x1a x1b  -> JSON on stdout (fingers start x0a,x0b end x1a,x1b at height y)
import json, sys
y = int(sys.argv[1]); x0a, x0b, x1a, x1b = map(int, sys.argv[2:6])
def abs_info(mx): return {"value": 0, "minimum": 0, "maximum": mx, "fuzz": 0, "flat": 0, "resolution": 0}
reg = {"id": 1, "command": "register", "name": "pinchtest", "vid": 6, "pid": 1, "bus": "usb",
       "configuration": [{"type": 100, "data": [1, 3]}, {"type": 101, "data": [330]},
                         {"type": 103, "data": [47, 53, 54, 57]}, {"type": 110, "data": [1]}],
       "abs_info": [{"code": 47, "info": abs_info(9)}, {"code": 53, "info": abs_info(1079)},
                    {"code": 54, "info": abs_info(2339)}, {"code": 57, "info": abs_info(65535)}]}
ev = []
def frame(a, b, first=False, last=False):
    e = []
    if first:
        e += [3, 47, 0, 3, 57, 100, 3, 53, a, 3, 54, y, 3, 47, 1, 3, 57, 101, 3, 53, b, 3, 54, y, 1, 330, 1]
    elif last:
        e += [3, 47, 0, 3, 57, -1, 3, 47, 1, 3, 57, -1, 1, 330, 0]
    else:
        e += [3, 47, 0, 3, 53, a, 3, 54, y, 3, 47, 1, 3, 53, b, 3, 54, y]
    e += [0, 0, 0]
    return e
ev += frame(x0a, x0b, first=True)
N = 20
for i in range(1, N + 1):
    t = i / N
    ev += frame(round(x0a + (x1a - x0a) * t), round(x0b + (x1b - x0b) * t))
ev += frame(0, 0, last=True)
out = [reg, {"id": 1, "command": "delay", "duration": 2500},
       {"id": 1, "command": "inject", "events": ev}, {"id": 1, "command": "delay", "duration": 500}]
print(json.dumps(out))
