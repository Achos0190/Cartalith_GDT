"""Item 1 mutant: the magnify arm's guard back to main's `_touches.size() < 2`, in the scratch copy only; v3dtouch on the
phone form must go red. Restores in finally."""
import pathlib, subprocess, shutil
W = pathlib.Path("C:/cw/v3g/cartalith-native/godot-project/shell/view3d.gd")
S = pathlib.Path("C:/cw/v3g_s/godot-project/shell/view3d.gd")
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
old, new = "if msig != _last_magnify_sig and not _raw_pair:", "if msig != _last_magnify_sig and _touches.size() < 2:"
src = W.read_bytes().decode("utf-8")
assert src.count(old) == 1
try:
    S.write_bytes(src.replace(old, new).encode("utf-8"))
    r = subprocess.run(["python", "-I", "C:/cw/v3g/cartalith-native/tools/vp_drive.py", G, "C:/cw/v3g_s", "res://tools/sixt3_drive.gd",
                        "C:/cw/v3g_out/item1/mut_ph", "v3dtouch", "1080x2340", "2.8125", "SIX_PHASE=v3dtouch", "SIX_TAG=mut"], capture_output=True, text=True)
    print(r.stdout)
    print("MUTANT magnify_guard_old:", "RED (killed)" if "FAIL" in r.stdout else "GREEN (SURVIVED)")
finally:
    shutil.copy(W, S)
