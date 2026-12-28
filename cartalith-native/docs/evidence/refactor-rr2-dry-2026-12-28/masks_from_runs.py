"""RR-2: one mask per probe, form and frame size from the runs of this recording, by `frame_gate.py mkmask`.

WHAT IT DOES    for every (probe, form) with a masked or INFO frame in the first run root, calls `mkmask` over that cell's
                folder in every run root given.
WHY             the lane-d masks were made from R0's frames; every map and several layouts have changed since.
MUST NEVER      write outside `out`, or use a frame from anywhere but the run roots given.

Usage: python -I masks_from_runs.py <out> <run root> <run root> [...]
"""
import pathlib
import sys

EV = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(EV.parents[1] / "tools"))
import frame_gate as g  # noqa: E402

out, roots = sys.argv[1], [pathlib.Path(a) for a in sys.argv[2:]]
if len(roots) < 2:
    sys.exit("masks_from_runs.py: two run roots at least (one run has nothing to differ from)")
made = 0
for pd in sorted((roots[0] / "frames").iterdir()):
    for cell in sorted(pd.iterdir()):
        if not any(g.frame_mode(pd.name, cell.name, p.name) in (g.MASKED, g.INFO) for p in cell.glob("*.png")):
            continue
        dirs = [str(r / "frames" / pd.name / cell.name) for r in roots]
        if g.main(["mkmask", "--out", out, "--probe", pd.name, "--form", cell.name] + dirs):
            sys.exit(f"masks_from_runs.py: mkmask refused {pd.name} {cell.name}")
        made += 1
print(f"{made} cells masked from {len(roots)} runs")
