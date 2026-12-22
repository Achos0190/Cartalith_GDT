"""Lay out a project copy: copy.py <root>.  Tracked + new files of the worktree's godot-project, the main tree's untracked *.import files, the DLL, its own config/name."""
import sys, shutil, pathlib, subprocess, re
root = pathlib.Path(sys.argv[1]); src = pathlib.Path("C:/cw/fx12b/cartalith-native/godot-project"); main = pathlib.Path("C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project")
dst = root / "godot-project"
shutil.copytree(src, dst, dirs_exist_ok=True)
n = 0
for f in main.rglob("*.import"):
    rel = f.relative_to(main)
    if ".godot" in rel.parts or "android" in rel.parts: continue
    if (src / rel.with_suffix("")).exists() and not (dst / rel).exists():
        shutil.copy2(f, dst / rel); n += 1
(root / "target/debug").mkdir(parents=True, exist_ok=True)
shutil.copy2("C:/cw/fx12b-target/debug/cartalith_godot.dll", root / "target/debug/cartalith_godot.dll")
rel = "crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip"
(root / rel).parent.mkdir(parents=True, exist_ok=True); shutil.copy2(src.parent / rel, root / rel)
p = dst / "project.godot"; t = p.read_bytes().decode()
t2, k = re.subn(r'config/name="[^"]*"', f'config/name="Cartalith {root.name}"', t); assert k == 1
p.write_bytes(t2.encode()); print("imports", n, "comment lines", sum(l.startswith(";") for l in t2.splitlines()))
