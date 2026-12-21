"""Mutants for `frame_gate.py`: each one damages a COPY of an R0 run and says which gate must turn red.

WHAT IT PROTECTS
    A gate that cannot fail proves nothing (MISTAKES.md: "Mutation-test", "Run a pixel probe").  This file builds a throw-away run
    root from R0's own second runs (`_b` / `_r`), changes one thing per mutant, runs the comparator against R0's first run
    and asserts the exact outcome.  Every `expect_fail` mutant must fail WITH the named reason; every control must pass.  It never
    writes into `--ref`: the mutants live in a temp folder that is deleted at the end (that is the "restore").

USAGE
    python -I tools/frame_gate_selftest.py --ref <R0 baseline_gui> --masks <masks dir>
    Exit 0 only if every mutant and control behaved as listed.
"""
import argparse
import contextlib
import io
import pathlib
import shutil
import sys
import tempfile

import numpy as np
from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import frame_gate as g  # noqa: E402

# (probe, form, ref tag, run tag): the run folders are R0's own second runs.
CELLS = {
    "viewerframe": ("desktop", "_a", "_b"),
    "declutter": ("desktop", "", "_b"),
    "exportdialog": ("desktop", "", "_r"),
    "fgui2_walk": ("desktop", "", "_b"),
    "townpins": ("phone", "", "_b"),
}


def gate(ref, run, masks, probe, extra=None):
    """Run the comparator on one probe's cell; return (exit status, its printed text)."""
    form, rt, nt = CELLS[probe]
    argv = ["--ref", str(ref), "--run", str(run), "--probe", probe, "--form", form, "--ref-tag", rt, "--run-tag", nt]
    if masks is not None:
        argv += ["--masks", str(masks)]
    argv += extra or []
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        rc = g.main(argv)
    return rc, buf.getvalue()


def copy_run(ref, tmp, probe):
    """Copy the run cell of `probe` (frames + log) into the temp run root under the same names; return the temp root."""
    form, rt, nt = CELLS[probe]
    shutil.copytree(ref / "frames" / probe / (form + nt), tmp / "frames" / probe / (form + nt), dirs_exist_ok=True)
    (tmp / "logs").mkdir(exist_ok=True)
    shutil.copy2(ref / "logs" / f"{probe}_{form}{nt}.log", tmp / "logs" / f"{probe}_{form}{nt}.log")
    return tmp


def edit_pixel(path, x, y):
    """Change ONE pixel's red channel by 1 and re-save (so only that pixel's value moves)."""
    im = np.array(Image.open(path).convert("RGBA"))
    im[y, x, 0] = (int(im[y, x, 0]) + 1) % 256
    Image.fromarray(im, "RGBA").save(path)


def edit_log(path, fn):
    """Rewrite a log file's lines through `fn` (a list -> list function): the mutants of the check-line mode."""
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    path.write_text("\n".join(fn(lines)) + "\n", encoding="utf-8")


def main():
    """Run every mutant and control; print one OK/BAD line each; return 1 if any behaved otherwise than listed."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--ref", required=True)
    ap.add_argument("--masks", required=True)
    a = ap.parse_args()
    ref, masks = pathlib.Path(a.ref), pathlib.Path(a.masks)
    results = []

    def check(name, probe, mutate, want_rc, want_text, masks_dir=masks, extra=None):
        """Copy the cell, apply `mutate(frames_dir, log_path)`, gate it, and record whether rc and text are as expected."""
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="fg_selftest_"))
        try:
            copy_run(ref, tmp, probe)
            if mutate:
                mutate(tmp / "frames" / probe / (CELLS[probe][0] + CELLS[probe][2]), tmp / "logs" / f"{probe}_{CELLS[probe][0]}{CELLS[probe][2]}.log")
            rc, text = gate(ref, tmp, masks_dir, probe, extra)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
        ok = rc == want_rc and (want_text is None or want_text in text)
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} {name}: rc={rc} (want {want_rc}) {'contains ' + repr(want_text) if want_text else ''}")
        if not ok:
            print(text)

    def frames_of(d, pattern):
        """Sorted frame paths in a copied cell."""
        return sorted(d.glob(pattern))

    def drop_ok(d, l):
        """Mutant: delete the first OK-class line of the log."""
        edit_log(l, lambda ls: [x for i, x in enumerate(ls) if not (g.classify(x) == "ok" and i == next(j for j, y in enumerate(ls) if g.classify(y) == "ok"))])
    # --- controls: the unmodified second runs pass ---
    for p in CELLS:
        check(f"control {p}: R0's two runs pass", p, None, 0, "-> PASS")
    # --- byte mode ---
    check("viewerframe: one pixel of one frame", "viewerframe", lambda d, l: edit_pixel(frames_of(d, "*.png")[0], 3, 3), 1, "BYTE MISMATCH")
    check("declutter: one pixel of an *_export_* frame", "declutter", lambda d, l: edit_pixel(frames_of(d, "*_export_pins.png")[0], 3, 3), 1, "BYTE MISMATCH")
    # --- masked mode ---
    check("declutter: one pixel changed OUTSIDE the mask (fit frame)", "declutter",
          lambda d, l: edit_pixel(d / "declutter_desktop_fit.png", 5, 5), 1, "OUTSIDE the mask")
    mk = np.array(Image.open(masks / "declutter__desktop__1600x900.png").convert("L")) > 0
    iy, ix = [int(v[0]) for v in np.where(mk)]
    check("declutter: one pixel changed INSIDE the mask (control, must pass)", "declutter",
          lambda d, l: edit_pixel(d / "declutter_desktop_fit.png", ix, iy), 0, "-> PASS")
    check("exportdialog: one pixel outside the mask", "exportdialog",
          lambda d, l: edit_pixel(d / "_exportdialog_look_desktop.png", 5, 5), 1, "OUTSIDE the mask")

    def resize(d, l):
        """Mutant: crop one column off a frame (a size change)."""
        p = d / "declutter_desktop_fit.png"
        Image.open(p).convert("RGBA").crop((0, 0, 1599, 900)).save(p)
    check("declutter: a frame one pixel narrower", "declutter", resize, 1, "SIZE MISMATCH")
    check("declutter: a frame missing", "declutter", lambda d, l: (d / "declutter_desktop_fit.png").unlink(), 1, "MISSING FRAME")
    check("declutter: a zero-byte frame", "declutter", lambda d, l: (d / "declutter_desktop_fit.png").write_bytes(b""), 1, "empty file")
    check("declutter: a truncated PNG", "declutter",
          lambda d, l: (d / "declutter_desktop_fit.png").write_bytes((d / "declutter_desktop_fit.png").read_bytes()[:2000]), 1, "does not decode")
    check("declutter: no mask directory given", "declutter", None, 1, "NO MASK", masks_dir=None)
    empty_masks = pathlib.Path(tempfile.mkdtemp(prefix="fg_emptymask_"))
    check("declutter: empty mask directory", "declutter", None, 1, "NO MASK", masks_dir=empty_masks)
    shutil.rmtree(empty_masks, ignore_errors=True)
    # --- excluded mode: pixels skipped, check lines still gate ---
    check("declutter: x4 frame wrecked (excluded, must pass)", "declutter",
          lambda d, l: edit_pixel(d / "declutter_desktop_x4.png", 5, 5), 0, "-> PASS")
    check("townpins phone: every frame wrecked (excluded, must pass)", "townpins",
          lambda d, l: [edit_pixel(f, 5, 5) for f in frames_of(d, "*.png")], 0, "-> PASS")
    check("townpins phone: an OK line dropped (excluded frames, lines still gate)", "townpins", drop_ok, 1, "OK LINE MISSING")
    # --- check-line mode ---
    check("declutter: the first OK line dropped", "declutter", drop_ok, 1, "OK LINE MISSING")
    check("declutter: a FAIL line added", "declutter", lambda d, l: edit_log(l, lambda ls: ls + ["FAIL B1 a newly broken thing  got=3 want=4"]), 1, "NEW FAIL LINE")
    check("declutter: a number inside an OK line changed (155 pins -> 156)", "declutter",
          lambda d, l: edit_log(l, lambda ls: [x.replace("(155 pins)", "(156 pins)") for x in ls]), 1, "OK LINE MISSING")
    check("declutter: only a wall-clock number changed in an OK line (control, must pass)", "exportdialog",
          lambda d, l: edit_log(l, lambda ls: [x.replace("in 0.5 s", "in 0.9 s").replace('"ms": ', '"ms": 9') for x in ls]), 0, "-> PASS")

    def drop_fail(d, l):
        """Mutant: delete the first FAIL-class line of the log."""
        edit_log(l, lambda ls: [x for i, x in enumerate(ls) if not (g.classify(x) == "fail" and i == next(j for j, y in enumerate(ls) if g.classify(y) == "fail"))])
    check("exportdialog: a reference FAIL line goes missing", "exportdialog", drop_fail, 1, "FAIL LINE GONE")
    check("fgui2_walk: a second FAIL line added to a red probe", "fgui2_walk",
          lambda d, l: edit_log(l, lambda ls: ls + ["WALK FAIL  a window that used to fit  -- 9 issues"]), 1, "NEW FAIL LINE")
    # --- refusals ---
    empty = pathlib.Path(tempfile.mkdtemp(prefix="fg_empty_"))
    try:
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = g.main(["--ref", str(ref), "--run", str(empty), "--probe", "declutter"])
        ok = rc != 0
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} an empty run root is refused: rc={rc}")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = g.main(["--ref", str(ref), "--run", str(ref), "--probe", "declutter", "--masks", str(masks)])
        ok = rc != 0 and "same folder" in buf.getvalue()
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} reference == run is refused as vacuous: rc={rc}")
    finally:
        shutil.rmtree(empty, ignore_errors=True)
    bad = results.count(False)
    print(f"{len(results)} checks, {bad} bad -> {'FAIL' if bad else 'PASS'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
