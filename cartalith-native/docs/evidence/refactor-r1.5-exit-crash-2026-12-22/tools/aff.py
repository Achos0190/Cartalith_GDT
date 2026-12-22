"""aff.py <copy> <n> <affinity mask hex> [catch]: headless terrmissing runs pinned to a few cores, so rayon's idle threads need longer to fall asleep. Prints the abnormal ends."""
import subprocess, os, sys, ctypes, pathlib
S = pathlib.Path("C:/cw/exitc_run"); copy, n, mask = sys.argv[1], int(sys.argv[2]), int(sys.argv[3], 16); ap = S / f"aff_{copy}"; ap.mkdir(exist_ok=True)
env = dict(os.environ, APPDATA=str(ap), LOCALAPPDATA=str(ap), CARTALITH_CONFIG_PATH=str(ap / "c.cfg")); k = ctypes.WinDLL("kernel32"); k.SetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
k.SetProcessAffinityMask(ctypes.c_void_p(-1), mask); bad = nopass = 0   # children inherit it
for i in range(n):
    if len(sys.argv) > 4: env["EXITC_LOG"] = str(ap / f"c{i}.log")
    p = subprocess.run([r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe", "--headless", "--path", str(S / copy / "godot-project"), "--script", "res://_terrmissing_probe.gd"], env=env, capture_output=True, timeout=300)
    bad += p.returncode != 0; nopass += b"RESULT PASS" not in p.stdout
print(f"{copy} mask={mask:x}: {bad} of {n} ended abnormally ({hex(p.returncode & 0xffffffff)} last), {nopass} without RESULT PASS")
