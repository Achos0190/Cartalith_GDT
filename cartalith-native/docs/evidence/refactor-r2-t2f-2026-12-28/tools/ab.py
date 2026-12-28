"""T2-f, parent against step, the flag off: GT-time and peak memory, the two release test programs alternating (parent step step parent ...).
  time <pairs>    GT-time's world40k, 5 timed generations a process: terrain and TOTAL by the clock, and the whole process's processor time.
  mem  <pairs>    one terrain a process: the planet (GT-time's world, no belts), and two worlds with mountain belts from coast_detail (c9: the planet and a 3 200 km region).
Every run is printed, then the median [min..max] a side. Refuses two sides that print different worlds."""
import ctypes, ctypes.wintypes as w, os, re, statistics as st, subprocess, sys, time
R = "C:/cw/fx08c_t2f"
CWD = "C:/cw/fx08c/cartalith-native/crates/cartalith-godot"
class PMC(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [(n, ctypes.c_size_t) for n in ("peak_ws", "ws", "a", "b", "c", "d", "pagefile", "peak_commit")]
def run(exe, name, env):
    p = subprocess.Popen([exe, name, "--ignored", "--nocapture", "--test-threads", "1"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env={**os.environ, **env}, cwd=CWD, text=True, encoding="utf-8", errors="replace")
    out = p.communicate()[0]
    assert p.returncode == 0, out[-800:]
    h = w.HANDLE(int(p._handle))
    m = PMC(); m.cb = ctypes.sizeof(m)
    assert ctypes.windll.psapi.GetProcessMemoryInfo(h, ctypes.byref(m), m.cb)
    t = [w.FILETIME() for _ in range(4)]
    assert ctypes.windll.kernel32.GetProcessTimes(h, *[ctypes.byref(x) for x in t])
    cpu = sum((x.dwHighDateTime << 32 | x.dwLowDateTime) for x in t[2:]) / 1e7
    return out, m.peak_ws / 2**20, m.peak_commit / 2**20, cpu
def sides(i):
    return ("parent", "step") if i % 2 == 0 else ("step", "parent")
def show(name, d, unit):
    med = {s: st.median(v) for s, v in d.items()}
    for s, v in d.items():
        print(f"{name:34} {s:6} median {med[s]:9.1f} [{min(v):.1f}..{max(v):.1f}] {unit} n={len(v)}")
    print(f"{name:34} step/parent {100 * (med['step'] / med['parent'] - 1):+.2f} %")
mode, pairs = sys.argv[1], int(sys.argv[2])
if mode == "time":
    T = {k: {"parent": [], "step": []} for k in ("terrain", "TOTAL", "process processor time")}
    seen = set()
    for i in range(pairs):
        for s in sides(i):
            o, ws, cm, cpu = run(f"{R}/exe/{s}.exe", "device_stage_bench", {"SNAP_WORLD": "world40k", "SNAP_REPS": "5"})
            a = [float(x) for x in re.findall(r"terrain total\s+([\d.]+) ms", o)]; b = [float(x) for x in re.findall(r"TOTAL rep=\d+ ([\d.]+) ms", o)]
            assert len(a) == len(b) == 5, o[-500:]
            T["terrain"][s] += a; T["TOTAL"][s] += b; T["process processor time"][s].append(cpu * 1000)
            seen.add(re.search(r"DIGEST .*", o)[0])
            print(time.strftime("%H:%M:%S"), i, s, "terrain", a, "TOTAL", b, f"cpu {cpu:.1f} s", flush=True)
    print(seen); assert len(seen) == 1
    for k, d in T.items(): show(k, d, "ms")
else:
    for label, exe, name, env, pat in (
        ("planet, no belts (GT-time's)", "", "device_stage_bench", {"SNAP_WORLD": "world40k", "SNAP_REPS": "1", "SNAP_WARM": "0", "SNAP_CIV": "0"}, r"DIGEST terrain=\w+"),
        ("planet with belts (c9)", "coast_", "measure_coast_detail", {"COAST_ARMS": "c9", "COAST_WORLDS": "world40k", "COAST_SEEDS": "12345"}, r"height digest 0x\w+"),
        ("3 200 km region with belts (c9)", "coast_", "measure_coast_detail", {"COAST_ARMS": "c9", "COAST_WORLDS": "region3200", "COAST_SEEDS": "12345"}, r"height digest 0x\w+"),
    ):
        W = {"parent": [], "step": []}; C = {"parent": [], "step": []}; seen = set()
        for i in range(pairs):
            for s in sides(i):
                o, ws, cm, cpu = run(f"{R}/exe/{exe}{s}.exe", name, env)
                W[s].append(ws); C[s].append(cm); seen.add(re.search(pat, o)[0])
                print(i, s, label, f"working set {ws:.1f} commit {cm:.1f} MiB", flush=True)
        print(seen); assert len(seen) == 1
        show(label + " WS", W, "MiB"); show(label + " commit", C, "MiB")
