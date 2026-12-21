"""Lane D (G0-f2): build the frame-gate masks from every run of each probe and form, and measure how well a mask made from some runs
covers a run it has not seen.

WHAT IT DOES
    `build`   for every (probe, form) with MASKED-mode frames, collects its runs (R0's `frames/<probe>/<form>[_a|_b|_r]` plus this
              lane's `runs/frames/<probe>/<form>_<b|c|d>`), calls `frame_gate.derive_masks` on all of them and writes
              `masks/<probe>__<form>__<W>x<H>.png` (1-bit PNG, white = not compared) and `masks/INDEX.json`.
    `holdout` for each cell with three or more runs, derives the mask from all runs but one and counts the pixels of the left-out
              run that differ from each of the others OUTSIDE that mask.  0 means the mask would have passed an unseen run.
WHY
    A mask is only worth committing if it covers runs it was not built from.  The first two-run masks did not (lane-D README, "What
    went wrong first"); this tool is how that was measured, and how the final numbers were produced.
WHAT IT MUST NEVER DO
    Write outside `--out`, or touch any frame.  The frames are R0's untracked reference run and this lane's second runs.

USAGE
    python -I masks_tool.py build   --r0 <R0 baseline_gui/frames> --runs <lane-d/runs/frames> --runs <lane-d/fresh/frames> --out <lane-d/masks>
    python -I masks_tool.py holdout --r0 ... --runs ... --runs ... [--pixels-only]
"""
import argparse
import pathlib
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "tools"))
import frame_gate as g  # noqa: E402


def run_dirs(root, probe, form):
    """Frame folders of one probe and form under `root`: `<form>` and `<form>_<tag>`, sorted, untagged first."""
    pd = root / probe
    if not pd.is_dir():
        return []
    return sorted((d for d in pd.iterdir() if d.is_dir() and (d.name == form or d.name.startswith(form + "_"))), key=lambda d: (d.name != form, d.name))


def cells(r0, runs):
    """(probe, form) -> every run folder (R0's, then each root of `runs`), for the cells with at least one MASKED-mode PNG frame."""
    out = {}
    for pd in sorted(r0.iterdir()):
        for form in g.FORMS:
            ds = run_dirs(r0, pd.name, form) + [d for root in (runs or []) for d in run_dirs(root, pd.name, form)]
            if not ds:
                continue
            if any(g.frame_mode(pd.name, form, p.name) in (g.MASKED, g.INFO) for p in ds[0].glob("*.png")):
                out[(pd.name, form)] = ds
    return out


def main():
    """`build`: write the masks; `holdout`: print the leave-one-out table.  Returns 1 if a cell had too few runs to build a mask."""
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["build", "holdout"])
    ap.add_argument("--r0", required=True)
    ap.add_argument("--runs", action="append", help="a `frames` root of further runs; repeat for several (lane-d/runs/frames, lane-d/fresh/frames)")
    ap.add_argument("--out")
    ap.add_argument("--pixels-only", action="store_true")
    a = ap.parse_args()
    r0, runs = pathlib.Path(a.r0), [pathlib.Path(x) for x in (a.runs or [])]
    cs = cells(r0, runs)
    if a.cmd == "build":
        out = pathlib.Path(a.out)
        rc = 0
        for (probe, form), ds in cs.items():
            if len(ds) < 2:
                print(f"{probe} {form}: only {len(ds)} run, NO MASK WRITTEN")
                rc = 1
                continue
            print(g.main(["mkmask", "--out", str(out), "--probe", probe, "--form", form] + (["--pixels-only"] if a.pixels_only else []) + [str(d) for d in ds]) or "", end="")
        return rc
    print(f"{'cell':<24}{'runs':>5}  leave-one-out: px outside the mask of the other runs (per left-out run)")
    for (probe, form), ds in cs.items():
        if len(ds) < 3:
            print(f"{probe + ' ' + form:<24}{len(ds):>5}  (needs 3 runs)")
            continue
        per = []
        for k in range(len(ds)):
            rest = ds[:k] + ds[k + 1:]
            m = g.derive_masks(rest, probe, form, pixels_only=a.pixels_only)
            if isinstance(m, str):
                per.append((f"{ds[k].parents[2].name[:5]}/{ds[k].name}", m))
                continue
            names = sorted(p.name for p in ds[k].glob("*.png") if g.frame_mode(probe, form, p.name) in (g.MASKED, g.INFO) and g._decode(p) is not None)
            tot = 0
            for n in names:
                X = g._decode(ds[k] / n)
                for d in rest:
                    Y = g._decode(d / n)
                    tot += int(((X != Y).any(axis=2) & ~m[X.shape[1::-1]][0]).sum())
            per.append((f"{ds[k].parents[2].name[:5]}/{ds[k].name}", tot))
        print(f"{probe + ' ' + form:<24}{len(ds):>5}  " + "  ".join(f"{n}:{t}" for n, t in per))
    return 0


if __name__ == "__main__":
    sys.exit(main())
