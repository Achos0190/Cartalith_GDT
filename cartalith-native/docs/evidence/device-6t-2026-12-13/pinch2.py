# Real two-finger pinch through AOSP uinput, paced: one inject per frame with a delay between
# (the 2026-12-12 recipe injected all 20 frames in one burst). usage: y x0a x0b x1a x1b steps delay_ms
import json, sys
y = int(sys.argv[1]); x0a, x0b, x1a, x1b = map(int, sys.argv[2:6]); N = int(sys.argv[6]); D = int(sys.argv[7])
def ai(mx): return {"value": 0, "minimum": 0, "maximum": mx, "fuzz": 0, "flat": 0, "resolution": 0}
reg = {"id": 1, "command": "register", "name": "pinchtest", "vid": 6, "pid": 1, "bus": "usb",
       "configuration": [{"type": 100, "data": [1, 3]}, {"type": 101, "data": [330]},
                         {"type": 103, "data": [47, 53, 54, 57]}, {"type": 110, "data": [1]}],
       "abs_info": [{"code": 47, "info": ai(9)}, {"code": 53, "info": ai(1079)},
                    {"code": 54, "info": ai(2339)}, {"code": 57, "info": ai(65535)}]}
out = [reg, {"id": 1, "command": "delay", "duration": 2000}]
def inj(e): out.append({"id": 1, "command": "inject", "events": e + [0, 0, 0]})
inj([3, 47, 0, 3, 57, 100, 3, 53, x0a, 3, 54, y, 3, 47, 1, 3, 57, 101, 3, 53, x0b, 3, 54, y, 1, 330, 1])
for i in range(1, N + 1):
    out.append({"id": 1, "command": "delay", "duration": D})
    t = i / N
    inj([3, 47, 0, 3, 53, round(x0a + (x1a - x0a) * t), 3, 54, y, 3, 47, 1, 3, 53, round(x0b + (x1b - x0b) * t), 3, 54, y])
out.append({"id": 1, "command": "delay", "duration": D})
inj([3, 47, 0, 3, 57, -1, 3, 47, 1, 3, 57, -1, 1, 330, 0])
out.append({"id": 1, "command": "delay", "duration": 300})
print("\n".join(json.dumps(o) for o in out))
