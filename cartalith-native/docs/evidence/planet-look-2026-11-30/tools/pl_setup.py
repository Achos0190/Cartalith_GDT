"""Scratch project for the planet-look run: a copy of a tree's godot-project (no `_*` probes), the owner's untracked
*.import files copied in (MISTAKES: fonts), own config/name, the dll beside it, then one headless import."""
import sys, os, pathlib, shutil, subprocess
tree, dll, root = map(pathlib.Path, sys.argv[1:4])
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
src = tree / "cartalith-native" / "godot-project"
proj = root / "godot-project"
if proj.exists():
    shutil.rmtree(root)
shutil.copytree(src, proj, ignore=shutil.ignore_patterns("_*", ".godot", "*.uid", "*.apk"))
own = pathlib.Path("C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project")
n = 0
for f in own.rglob("*.import"):
    rel = f.relative_to(own)
    if rel.parts[0].startswith((".godot", "_")):
        continue
    dst = proj / rel
    if dst.with_suffix("").exists() and not dst.exists():
        shutil.copy(f, dst); n += 1
print("import files copied", n)
(root / "target" / "debug").mkdir(parents=True)
shutil.copy(dll, root / "target" / "debug" / "cartalith_godot.dll")
pg = proj / "project.godot"
t = pg.read_text(encoding="utf-8")
assert t.count('config/name="Cartalith Terrain Generator"') == 1
pg.write_text(t.replace('config/name="Cartalith Terrain Generator"', 'config/name="cartalith_pl_scratch"'), encoding="utf-8")
env = dict(os.environ, APPDATA=str(root / "appdata"), LOCALAPPDATA=str(root / "localappdata"),
           CARTALITH_CONFIG_PATH=str(root / "appdata" / "cartalith_settings.cfg"))
for v in ("appdata", "localappdata"):
    (root / v).mkdir(exist_ok=True)
r = subprocess.run([G, "--headless", "--path", str(proj), "--import"], capture_output=True, text=True, env=env, timeout=2400)
print("import rc", r.returncode, (r.stdout + r.stderr)[-1500:])
