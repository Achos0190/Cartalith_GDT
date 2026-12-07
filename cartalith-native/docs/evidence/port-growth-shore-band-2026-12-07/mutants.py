"""mutants.py: named literal mutants of the shallow-band change, each graded by the windowed _shoreband_probe in the
scratch root C:/cw/rb6_mut (never the worktree). Exact replace, occurs-exactly-once asserted, restored in `finally`;
a run that cannot start (exit 2 or 9) is BUILD_ERROR, not SURVIVED. The control is the unmutated run (`after`)."""
import subprocess, sys
R = "C:/cw/rb6_mut/godot-project/shell/"
M = [
    ("no_band", "urban_layout_look.gd", "for line in BASE.SHORE.mask_band_lines(layout, BASE.mask_release(layout), band * 0.5 / m_scale):", "for line in []:"),
    ("inset_outward", "urban_shore.gd", "Geometry2D.offset_polygon(piece, -inset_m, Geometry2D.JOIN_ROUND)", "Geometry2D.offset_polygon(piece, inset_m, Geometry2D.JOIN_ROUND)"),
    ("no_box_cut", "urban_shore.gd", "return p.x < tol or p.y < tol or p.x > wm - tol or p.y > hm - tol", "return false"),
]
only = sys.argv[1:]
for name, f, old, new in M:
    if only and name not in only:
        continue
    p = R + f
    src = open(p, encoding="utf-8", newline="").read()
    assert src.count(old) == 1, (name, src.count(old))
    try:
        open(p, "w", encoding="utf-8", newline="").write(src.replace(old, new))
        rc = subprocess.run(["C:/Program Files/Git/bin/bash.exe", "C:/cw/rb6/band.sh", "C:/cw/rb6_mut", "mut_" + name]).returncode
        log = open(f"C:/cw/rb6/band_mut_{name}.log", encoding="utf-8", errors="replace").read()
        ex = [l for l in log.splitlines() if l.startswith("exit ")]
        code = int(ex[-1].split()[1]) if ex else -1
        verdict = "KILLED" if code == 1 else ("SURVIVED" if code == 0 else "BUILD_ERROR")
        fails = [l.strip() for l in log.splitlines() if "FAIL" in l]
        print(f"{name}: exit {code} -> {verdict}; {fails[:6]}")
    finally:
        open(p, "w", encoding="utf-8", newline="").write(src)
