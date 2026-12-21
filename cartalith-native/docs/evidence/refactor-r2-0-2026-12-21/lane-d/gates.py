"""Lane D gate runs: R0's first run of every cell against each later run of it (R0's own `_a/_b/_r` pairs, then this lane's b, c, d).

WHAT IT PROTECTS
    That the committed masks and `frame_gate.py` agree with the very runs they were built from (in-sample, so a pass is necessary and
    not sufficient: `masks_tool.py holdout` is the out-of-sample measure).  It reads, never writes: output goes to stdout.
USAGE
    python -I gates.py --r0 <R0 baseline_gui> --runs <lane-d/runs> --masks <lane-d/masks>
"""
import argparse
import contextlib
import io
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "tools"))
import frame_gate as g  # noqa: E402


def one(ref, run, masks, probe, form, rt, nt):
    """Gate one cell (probe, form) of `ref` against `run`; return (exit status, printed text)."""
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        rc = g.main(["--ref", str(ref), "--run", str(run), "--masks", str(masks), "--probe", probe, "--form", form, "--ref-tag", rt, "--run-tag", nt])
    return rc, buf.getvalue()


def main():
    """Self-pairs of R0, then R0's first run against every later run of this lane; return 1 if any gate run failed."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--r0", required=True)
    ap.add_argument("--runs", required=True)
    ap.add_argument("--masks", required=True)
    a = ap.parse_args()
    r0, runs, masks = pathlib.Path(a.r0), pathlib.Path(a.runs), pathlib.Path(a.masks)
    bad = 0
    print("== R0 self-pairs (first run against its own second run, inside the R0 folder)")
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        rc = g.main(["--ref", str(r0), "--run", str(r0), "--masks", str(masks), "--self-pairs"])
    print(buf.getvalue())
    bad += rc != 0
    print("== R0 first run against each later run of the same cell")
    for pd in sorted((runs / "frames").iterdir()):
        for d in sorted(pd.iterdir()):
            for f in g.FORMS:
                if d.name.startswith(f + "_"):
                    nt = d.name[len(f):]
                    rt = "" if (r0 / "frames" / pd.name / f).is_dir() else "_a"
                    rc, text = one(r0, runs, masks, pd.name, f, rt, nt)
                    bad += rc != 0
                    print(f"-- {pd.name} {f} ref '{rt}' vs run '{nt}': rc={rc}")
                    print("\n".join(l for l in text.splitlines() if l.strip().startswith("-") or "->" in l or "REFUSED" in l))
    print(f"gate runs with a nonzero status: {bad}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
