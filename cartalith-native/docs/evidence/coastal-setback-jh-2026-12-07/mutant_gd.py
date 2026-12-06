"""mutant_gd.py: Ruling JH item 2's shell mutants. Each is an exact literal replace (occurs once) in the `on` project
copy's `shell/urban_shore.gd`, then `frames.sh on mut_<name>`; the file is restored in a `finally`. Graded by the
City Viewer frame's dark-water pixel count against the `on` and `base` frames (count_water.py)."""
import pathlib, subprocess, sys
BASH = r"C:\Program Files\Git\usr\bin\bash.exe"
p = pathlib.Path("C:/cw/jh/on/godot-project/shell/urban_shore.gd")
M = {
    "river": ('\tif layout.has("drawn_river"):\n\t\treturn PackedVector2Array()\n\treturn _smooth_outline(layout, "river", false, passes, smooth_passes)',
              '\treturn _smooth_outline(layout, "river", false, passes, smooth_passes)'),
    "strokes": ('\tif ends.is_empty() or ends.size() != 2 * widths.size():\n\t\treturn false',
                '\tif true:\n\t\treturn false'),
}
for name in sys.argv[1:]:
    old, new = M[name]
    s = p.read_text(encoding="utf-8")
    assert s.count(old) == 1, name
    try:
        p.write_text(s.replace(old, new), encoding="utf-8", newline="")
        r = subprocess.run([BASH, "C:/cw/jh/tools/frames.sh", "on", "mut_" + name])
    finally:
        p.write_text(s, encoding="utf-8", newline="")
    print(name, "exit", r.returncode, "restored", p.read_text(encoding="utf-8") == s)
