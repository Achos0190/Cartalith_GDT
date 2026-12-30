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
import json
import pathlib
import shutil
import sys
import tempfile
import zipfile

import numpy as np
from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import frame_gate as g  # noqa: E402

# key -> (probe, form, ref tag, run tag).  Where R0 has two runs of a cell, the run folder is R0's own second run; where it has one
# (`civilcensus`, `pc1roster`, `fgui2_walk` phone, `exportdialog`... ) the run is a COPY of the one run into a temp root, which is a
# different folder, so the compare is not vacuous, and every mutant changes that copy only.
CELLS = {
    "viewerframe": ("viewerframe", "desktop", "_a", "_b"),
    "declutter": ("declutter", "desktop", "", "_b"),
    "exportdialog": ("exportdialog", "desktop", "", "_r"),
    "fgui2_walk": ("fgui2_walk", "desktop", "", "_b"),
    "townpins": ("townpins", "phone", "", "_b"),
    "declutter_phone": ("declutter", "phone", "", "_b"),  # an INFO cell
    "civilcensus_desktop": ("civilcensus", "desktop", "", ""),
    "pc1roster": ("pc1roster", "desktop", "", ""),
    "fgui2_phone": ("fgui2_walk", "phone", "", ""),
}


def gate(ref, run, masks, key, extra=None):
    """Run the comparator on one cell (a key of CELLS); return (exit status, its printed text)."""
    probe, form, rt, nt = CELLS[key]
    argv = ["--ref", str(ref), "--run", str(run), "--probe", probe, "--form", form, "--ref-tag", rt, "--run-tag", nt]
    if masks is not None:
        argv += ["--masks", str(masks)]
    argv += extra or []
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        rc = g.main(argv)
    return rc, buf.getvalue()


def copy_run(ref, tmp, key):
    """Copy the run cell `key` (frames + log) into the temp run root under the same names; return the temp root."""
    probe, form, rt, nt = CELLS[key]
    shutil.copytree(ref / "frames" / probe / (form + nt), tmp / "frames" / probe / (form + nt), dirs_exist_ok=True)
    (tmp / "logs").mkdir(exist_ok=True)
    shutil.copy2(ref / "logs" / f"{probe}_{form}{nt}.log", tmp / "logs" / f"{probe}_{form}{nt}.log")
    return tmp


def edit_pixel(path, x, y):
    """Change ONE pixel's red channel by 1 and re-save (so only that pixel's value moves)."""
    im = np.array(Image.open(path).convert("RGBA"))
    im[y, x, 0] = (int(im[y, x, 0]) + 1) % 256
    Image.fromarray(im, "RGBA").save(path)


def shift(path, points, step):
    """Move all three colours of the pixels `points` ((x, y) pairs) by `step`, up or, near white, down: never past the range, so the
    size of the difference is exactly `step`."""
    im = np.array(Image.open(path).convert("RGBA")).astype(int)
    for x, y in points:
        im[y, x, :3] += np.where(im[y, x, :3] + step > 255, -step, step)
    Image.fromarray(im.astype("uint8"), "RGBA").save(path)


def edit_log(path, fn):
    """Rewrite a log file's lines through `fn` (a list -> list function): the mutants of the check-line mode."""
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    path.write_text("\n".join(fn(lines)) + "\n", encoding="utf-8")


def write_save(path, members, minute=0, level=6):
    """A stand-in `.ctl` project: a zip of `members` [(name, bytes)], each stamped `minute` and deflated at `level`."""
    with zipfile.ZipFile(path, "w") as z:
        for name, data in members:
            z.writestr(zipfile.ZipInfo(name, (2026, 1, 1, 0, minute, 0)), data, zipfile.ZIP_DEFLATED, level)


def synthetic(results):
    """RR-2's three gate faults, on a made-up cell so they need no R0 run.  What each protects: a saved project is compared
    by GT-save's rule and said to be; `newworld_sync`'s `[tag]` check lines gate; an `ok` line that names a fault is OK."""
    body = [("a.json", b'{"k":1}' * 200), ("r.f32", bytes(range(256)) * 40)]
    tagged = ["[newworld_sync]   OK   first", "[newworld_sync]   OK   second"]
    named = "  ok   no SCRIPT ERROR anywhere in the run   script_errors=0"

    def cell(name, probe, ref_lines, run_lines, ref_save=None, run_save=None, want_rc=0, want=None):
        """Lay out one (probe, desktop) cell in two temp roots, gate it, and record whether rc and the text are as expected."""
        roots = [pathlib.Path(tempfile.mkdtemp(prefix="fg_syn_")) for _ in range(2)]
        try:
            for root, lines, save in zip(roots, (ref_lines, run_lines), (ref_save, run_save)):
                (root / "frames" / probe / "desktop").mkdir(parents=True)
                (root / "logs").mkdir()
                (root / "logs" / f"{probe}_desktop.log").write_text("\n".join(lines) + "\n", encoding="utf-8")
                if save:
                    save(root / "frames" / probe / "desktop" / "w.ctl")
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc = g.main(["--ref", str(roots[0]), "--run", str(roots[1]), "--probe", probe])
        finally:
            for root in roots:
                shutil.rmtree(root, ignore_errors=True)
        ok = rc == want_rc and (want is None or want in buf.getvalue())
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} {name}: rc={rc} (want {want_rc}) {'contains ' + repr(want) if want else ''}")
        if not ok:
            print(buf.getvalue())

    def save(members=body, **kw):
        return lambda p: write_save(p, members, **kw)

    flow = ["FLOW ok   a thing"]
    for name, run_save, want_rc, want in [
            ("saves written at different times are one save", save(minute=7), 0, "1 save(s) compared member by member"),
            ("a save with one byte of one member changed", save([body[0], ("r.f32", b"\x01" + body[1][1][1:])]), 1, "1 member(s) differ: r.f32"),
            ("a save with the same content compressed otherwise", save(level=1), 1, "member(s) differ"),
            ("a save one member short", save(body[:1]), 1, "members or their order differ"),
            ("a save with its members in another order", save(body[::-1]), 1, "members or their order differ"),
            ("a save that is no archive", lambda p: p.write_bytes(b"not a zip"), 1, "not a readable save")]:
        cell(name, "regenflow", flow, flow, save(), run_save, want_rc, want)
    cell("two saves with no member do not pass", "regenflow", flow, flow, save([]), save([], minute=3), 1, "has no member")
    cell("newworld_sync: equal runs pass with their lines counted", "newworld_sync", tagged, tagged, want="        2          0  PASS")
    cell("newworld_sync: a dropped [tag] OK line", "newworld_sync", tagged, tagged[:1], want_rc=1, want="OK LINE MISSING")
    cell("newworld_sync: a [tag] FAIL line", "newworld_sync", tagged, tagged + ["[newworld_sync]   FAIL third"], want_rc=1, want="NEW FAIL LINE")
    # A run root called `frames`: its scratch folder and its real frames folder read as the reference's do, and another file is still another line.
    def said(root, scratch, name="w.ctl"):
        return flow + [f"ERROR: cannot open {scratch}/regenflow_desktop/appdata/Godot/app_userdata/P/{name}", f"FLOW ok   wrote {root}/frames/regenflow/desktop/a.png"]
    there = said("C:/cw/rr_ref/gui2", "C:/cw/rr_scratch")
    cell("a run root called frames is no frames folder", "regenflow", there, said("C:/cw/x/frames", "C:/cw/x/frames/scratch"), save(), save(minute=7), want="PASS")
    cell("under it, an ERROR line on another file is new", "regenflow", there, said("C:/cw/x/frames", "C:/cw/x/frames/scratch", "v.ctl"), save(), save(minute=7), want_rc=1, want="NEW ERROR LINE")
    cell("an ok line naming SCRIPT ERROR, dropped, is a missing OK line", "regenflow", flow + [named], flow, want_rc=1, want="OK LINE MISSING")
    # A run's own scratch folder, at any depth, and the two probes' varying readings; a number elsewhere still gates.
    gone = "ERROR: Couldn't open directory at path \"C:/cw/%s/appdata/Godot/app_userdata/P q/Worlds\"."
    cell("scratch folders of different depth are one error line", "regenflow", flow + [gone % "a/regenflow_desktop"],
         flow + [gone % "b/c/pass2/regenflow_desktop"])
    for probe, one, two, want_rc in [
            ("viewkeep", "  ok   control: changed (0.905 of pixels)", "  ok   control: changed (0.971 of pixels)", 0),
            ("view3d_quadtree", "PASS  B3: no pop  0 of 83 frames", "PASS  B3: no pop  0 of 85 frames", 0),
            ("view3d_quadtree", "PASS  B3: no pop  0 of 83 frames", "PASS  B3: another check  0 of 83 frames", 1),
            ("declutter", "  ok   control: changed (0.905 of pixels)", "  ok   control: changed (0.971 of pixels)", 1),
            ## The plate frame's ink count gates since its probe waits for the pins (7315 px was a frame without them).
            ("plateframe", "  PASS  control: at x4 the overlay draws ink inside the plate (7315 px)",
             "  PASS  control: at x4 the overlay draws ink inside the plate (39547 px)", 1)]:
        cell(f"{probe}: {one.strip()!r} against {two.strip()!r}", probe, [one], [two], want_rc=want_rc,
             want="OK LINE MISSING" if want_rc else None)
    # A frame taken in motion reports only, in a cell that gates; its neighbours in the same cell still gate.
    for name, want in [("c_path_12.png", g.INFO), ("c_skirt_00.png", g.MASKED), ("a_entry.png", g.MASKED)]:
        got = g.frame_mode("view3d_quadtree", "desktop", name, {})
        results.append(got == want)
        print(f"{'OK ' if got == want else 'BAD'} view3d_quadtree {name} is {want}: got {got}")
    roots = [pathlib.Path(tempfile.mkdtemp(prefix="fg_move_")) for _ in range(2)]
    try:
        for k, root in enumerate(roots):
            Image.new("RGB", (8, 8), (10 + 40 * k, 0, 0)).save(root / "c_path_00.png")
            Image.new("RGB", (8, 8), (7, 7, 7)).save(root / "a_entry.png")
        masked = int(g.derive_masks(roots, "view3d_quadtree", "desktop")[(8, 8)][0].sum())
    finally:
        for root in roots:
            shutil.rmtree(root, ignore_errors=True)
    results.append(masked == 0)
    print(f"{'OK ' if masked == 0 else 'BAD'} a frame taken in motion adds nothing to the mask of its size: {masked} px masked")
    # A mask folder's own list of INFO cells replaces the built-in one: the pixel that fails here is only reported when the
    # folder names the cell, and a built-in INFO cell the folder does not name gates again.
    for name, probe, form, listed, want_rc, want in [
            ("a cell the folder lists only reports its pixels", "declutter", "desktop", {"declutter desktop": "why-x"}, 0, "why-x"),
            ("the same cell, not listed, fails", "declutter", "desktop", {}, 1, "OUTSIDE the mask"),
            ("a built-in INFO cell the folder does not list gates", "declutter", "phone", {}, 1, "OUTSIDE the mask"),
            ("with no list the built-in INFO cell only reports", "declutter", "phone", None, 0, "1 px outside the mask")]:
        roots = [pathlib.Path(tempfile.mkdtemp(prefix="fg_info_")) for _ in range(3)]
        try:
            for k, root in enumerate(roots[:2]):
                (root / "frames" / probe / form).mkdir(parents=True)
                (root / "logs").mkdir()
                (root / "logs" / f"{probe}_{form}.log").write_text("ok   a\n", encoding="utf-8")
                Image.new("RGB", (8, 8), (10 + 40 * k, 0, 0)).save(root / "frames" / probe / form / "f.png")
            mask = np.ones((8, 8), np.uint8) * 255
            mask[0, 0] = 0  # one pixel is compared
            Image.fromarray(mask, "L").convert("1").save(roots[2] / f"{probe}__{form}__8x8.png")
            if listed is not None:
                (roots[2] / "info_cells.json").write_text(json.dumps(listed), encoding="utf-8")
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc = g.main(["--ref", str(roots[0]), "--run", str(roots[1]), "--probe", probe, "--masks", str(roots[2])])
        finally:
            for root in roots:
                shutil.rmtree(root, ignore_errors=True)
        ok = rc == want_rc and want in buf.getvalue()
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} {name}: rc={rc} (want {want_rc}) contains {want!r}")
        if not ok:
            print(buf.getvalue())
    for line, kind in [(named, "ok"), ("FAIL no SCRIPT ERROR anywhere", "fail"), ("SCRIPT ERROR: Parse Error: x", "fail"),
                       ("RESULT: PASS (4 failed, 7 checks)", "fail"),
                       ("[newworld_sync]   OK   first", "ok"), ("[INFO] ok then", None)]:
        ok = g.classify(line) == kind
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} classify {line!r} is {kind}: got {g.classify(line)}")


def main():
    """Run every mutant and control; print one OK/BAD line each; return 1 if any behaved otherwise than listed."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--ref", required=True)
    ap.add_argument("--masks", required=True)
    a = ap.parse_args()
    ref, masks = pathlib.Path(a.ref), pathlib.Path(a.masks)
    results = []
    synthetic(results)

    def check(name, key, mutate, want_rc, want_text, masks_dir=masks, extra=None, absent=None):
        """Copy the cell, apply `mutate(frames_dir, log_path)`, gate it, and record whether rc and text are as expected
        (`absent`: a text that must NOT appear)."""
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="fg_selftest_"))
        probe, form, rt, nt = CELLS[key]
        try:
            copy_run(ref, tmp, key)
            if mutate:
                mutate(tmp / "frames" / probe / (form + nt), tmp / "logs" / f"{probe}_{form}{nt}.log")
            rc, text = gate(ref, tmp, masks_dir, key, extra)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
        ok = rc == want_rc and (want_text is None or want_text in text) and (absent is None or absent not in text)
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
          lambda d, l: shift(d / "declutter_desktop_fit.png", [(5, 5)], 2), 1, "OUTSIDE the mask")
    mk = np.array(Image.open(masks / "declutter__desktop__1600x900.png").convert("L")) > 0
    iy, ix = [int(v[0]) for v in np.where(mk)]
    check("declutter: one pixel changed INSIDE the mask (control, must pass)", "declutter",
          lambda d, l: edit_pixel(d / "declutter_desktop_fit.png", ix, iy), 0, "-> PASS")
    check("exportdialog: one pixel outside the mask", "exportdialog",
          lambda d, l: shift(d / "_exportdialog_look_desktop.png", [(5, 5)], 2), 1, "OUTSIDE the mask")
    # --- ROUNDING (Ruling LC item 43): 1 of 255, at most 24 pixels, runs one pixel wide ---
    free = ~mk  # 60 x 60 corner of the fit frame with no masked pixel in it, so every pixel moved below is compared
    oy, ox = next((y, x) for y in range(0, 840, 10) for x in range(0, 1540, 10) if free[y:y + 60, x:x + 60].all())

    def col(n, x=0, y=0):
        """`n` pixels straight down from (x, y) of the free corner."""
        return [(ox + x, oy + y + i) for i in range(n)]

    def rounding(name, points, step, passes):
        """One frame whose only differences are `points` moved by `step`: printed as ROUNDING and passed, or failed as ever."""
        check(f"rounding: {name}", "declutter", lambda d, l: shift(d / "declutter_desktop_fit.png", points, step), 0 if passes else 1,
              "ROUNDING declutter_desktop_fit.png" if passes else "OUTSIDE the mask", absent=None if passes else "ROUNDING")
    rounding("a column of 3, 1 of 255 (the case seen)", col(3), 1, True)
    rounding("24 pixels in three columns", col(9) + col(9, 5) + col(6, 9), 1, True)
    rounding("25 pixels in three columns", col(9) + col(9, 5) + col(7, 9), 1, False)
    rounding("a block of 2 by 2", col(2) + col(2, 1), 1, False)
    rounding("2 pixels side by side", col(1) + col(1, 1), 1, False)
    rounding("2 pixels corner to corner", col(1) + col(1, 1, 1), 1, False)
    rounding("a column of 9 (a letter's stroke), 2 of 255", col(9), 2, False)
    check("rounding: a column of 3 at 1 of 255 and one more pixel at 2", "declutter", lambda d, l: (shift(d / "declutter_desktop_fit.png", col(3), 1),
          shift(d / "declutter_desktop_fit.png", col(1, 20), 2)), 1, "OUTSIDE the mask", absent="ROUNDING")
    letter = [(ox + x, oy + y) for y, row in enumerate(["..#..", ".#.#.", ".#.#.", "#...#", "#####", "#...#", "#...#"]) for x, c in enumerate(row) if c == "#"]
    rounding("a whole letter A, 2 of 255 (the owner's control)", letter, 2, False)
    rounding("a colour wash of 40 by 40, 1 of 255 (the owner's control)", [(ox + x, oy + y) for x in range(40) for y in range(40)], 1, False)
    check("rounding: does not hide a dropped OK line", "declutter", lambda d, l: (shift(d / "declutter_desktop_fit.png", col(3), 1), drop_ok(d, l)), 1, "OK LINE MISSING")
    check("rounding: not for a byte frame", "declutter", lambda d, l: shift(frames_of(d, "*_export_pins.png")[0], [(3, 3)], 1), 1, "BYTE MISMATCH", absent="ROUNDING")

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
    # --- lane-D verifier fix 1: INFO cells (declutter phone) never fail on pixels, still fail structurally and on check lines ---
    check("INFO cell: a pixel changed outside the mask is reported, not failed", "declutter_phone",
          lambda d, l: edit_pixel(d / "declutter_phone_fit.png", 5, 5), 0, "info: declutter_phone_fit.png: 1 px outside the mask")
    check("INFO cell: a missing frame still fails", "declutter_phone", lambda d, l: (d / "declutter_phone_fit.png").unlink(), 1, "MISSING FRAME")
    check("INFO cell: a size change still fails", "declutter_phone",
          lambda d, l: Image.open(d / "declutter_phone_fit.png").convert("RGBA").crop((0, 0, 1079, 2340)).save(d / "declutter_phone_fit.png"), 1, "SIZE MISMATCH")
    check("INFO cell: a dropped OK line still fails", "declutter_phone", drop_ok, 1, "OK LINE MISSING")
    # --- fix 2: a text table is compared by its fields, only the path normalisers applied ---
    def census(d):
        return d / "census.tsv"

    def census_edit(d, fn):
        t = census(d).read_text(encoding="utf-8")
        t2 = fn(t)
        assert t2 != t, "the census mutant did not change census.tsv: the mutant would be vacuous"
        census(d).write_text(t2, encoding="utf-8")
    check("census.tsv: only the scratch path in its ERR row changed (control, must pass)", "civilcensus_desktop",
          lambda d, l: census_edit(d, lambda t: t.replace("C:/cw/r0gui_runs/civilcensus_desktop/", "C:/cw/elsewhere_runs/civilcensus_x/")), 0, "-> PASS")
    check("census.tsv: a tooltip's clock text changed (1.0 s -> 9.0 s)", "civilcensus_desktop",
          lambda d, l: census_edit(d, lambda t: __import__("re").sub(r"(\d)\.0 s\b", lambda m: "9.0 s" if m.group(1) != "9" else "8.0 s", t, count=1)), 1, "table fields differ")
    check("census.tsv: a value moved one tab column to the right", "civilcensus_desktop",
          lambda d, l: census_edit(d, lambda t: t.replace("\tButton\t", "\t\tButton\t", 1)), 1, "table fields differ")
    # --- fix 3: non-zero failed counts and the FAIL multiset ---
    check("declutter: '== done: 0 failed ==' becomes '3 failed'", "declutter",
          lambda d, l: edit_log(l, lambda ls: [x.replace("done: 0 failed", "done: 3 failed") for x in ls]), 1, "NEW FAIL LINE")
    check("pc1roster: 'RESULT: PASS (0 failed, 7 checks)' becomes '(4 failed, 7 checks)'", "pc1roster",
          lambda d, l: edit_log(l, lambda ls: [x.replace("(0 failed", "(4 failed") for x in ls]), 1, "NEW FAIL LINE")

    def dup_fail(d, l):
        edit_log(l, lambda ls: ls + [next(x for x in ls if g.classify(x) == "fail")] * 3)
    check("exportdialog: one FAIL line printed 4 times instead of once", "exportdialog", dup_fail, 1, "NEW FAIL LINE x3")
    # --- fix 4: product numbers and new engine/script error lines ---
    check("fgui2_walk phone: 'WALK 619 command rows' becomes 618", "fgui2_phone",
          lambda d, l: edit_log(l, lambda ls: [x.replace("WALK 619 command rows", "WALK 618 command rows") for x in ls]), 1, "OK LINE MISSING")
    check("fgui2_walk phone: 'bake 32 baked' becomes 31", "fgui2_phone",
          lambda d, l: edit_log(l, lambda ls: [x.replace("bake 32 baked", "bake 31 baked") for x in ls]), 1, "OK LINE MISSING")
    check("fgui2_walk phone: the bake reports 1 failed", "fgui2_phone",
          lambda d, l: edit_log(l, lambda ls: [x.replace("0 skipped, 0 failed", "0 skipped, 1 failed") for x in ls]), 1, "NEW FAIL LINE")
    check("a new engine ERROR: line appears", "civilcensus_desktop",
          lambda d, l: edit_log(l, lambda ls: ls + ["ERROR: a brand new engine error"]), 1, "NEW ERROR LINE")
    check("a new backtrace line appears", "civilcensus_desktop",
          lambda d, l: edit_log(l, lambda ls: ls + ["       [9] _brand_new (res://shell/new_thing.gd:12)"]), 1, "NEW ERROR LINE")
    check("a reference ERROR: line disappears (allowed, control)", "civilcensus_desktop",
          lambda d, l: edit_log(l, lambda ls: [x for x in ls if not x.startswith("ERROR:")]), 0, "-> PASS")
    check("only a GDScript line number in a backtrace moves (control, must pass)", "civilcensus_desktop",
          lambda d, l: edit_log(l, lambda ls: [x.replace("open_project_dialog.gd:999", "open_project_dialog.gd:1004") for x in ls]), 0, "-> PASS")
    # --- fix 5: the byte-mode message says which kind of mismatch it is ---
    def reencode(d, l):
        f = frames_of(d, "*.png")[0]
        Image.open(f).convert("RGBA").save(f, optimize=True, compress_level=1)
    check("byte mode: identical pixels, different encoding", "viewerframe", reencode, 1, "pixels equal, ENCODING differs")
    check("byte mode: one pixel differs", "viewerframe", lambda d, l: edit_pixel(frames_of(d, "*.png")[0], 3, 3), 1, "PIXELS DIFFER", absent="ENCODING differs")
    # --- P-3: `--rust-step`, two copies of one cell so the frames and lines agree and only the library hashes decide ---
    for name, ref_sha, run_sha, extra, want_rc, want_text in [
            ("no hash and no --rust-step (control)", None, None, [], 0, "-> PASS"),
            ("--rust-step with two different libraries (control)", "a" * 64, "b" * 64, ["--rust-step"], 0, "-> PASS"),
            ("--rust-step with one library for both", "a" * 64, "a" * 64, ["--rust-step"], 1, "SAME DLL"),
            ("--rust-step, the run names no library", "a" * 64, None, ["--rust-step"], 1, "NO DLL HASH"),
            ("--rust-step, neither names a library", None, None, ["--rust-step"], 1, "NO DLL HASH"),
            ("--rust-step, the run's library changed under it", "a" * 64, "b" * 64 + '", "dll_sha256_after": "c', ["--rust-step"], 1, "NO DLL HASH")]:
        two = [pathlib.Path(tempfile.mkdtemp(prefix="fg_rust_")) for _ in range(2)]
        try:
            for d, sha in zip(two, (ref_sha, run_sha)):
                copy_run(ref, d, "pc1roster")
                if sha:
                    (d / "logs" / "pc1roster_desktop.json").write_text('{"dll_sha256": "%s"}' % sha)
            rc, text = gate(two[0], two[1], masks, "pc1roster", extra)
        finally:
            for d in two:
                shutil.rmtree(d, ignore_errors=True)
        ok = rc == want_rc and want_text in text
        results.append(ok)
        print(f"{'OK ' if ok else 'BAD'} {name}: rc={rc} (want {want_rc}) contains {want_text!r}")
        if not ok:
            print(text)
    # --- two reference roots: the later one stands for its cells, and only for those ---
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="fg_selftest_"))
    newer = pathlib.Path(tempfile.mkdtemp(prefix="fg_newer_"))
    try:
        copy_run(ref, tmp, "declutter")
        copy_run(ref, newer, "declutter")
        probe, form, rt, nt = CELLS["declutter"]
        for root_tag in (nt, rt):  # the newer root's cell under the reference's tag
            if root_tag != nt:
                shutil.copytree(newer / "frames" / probe / (form + nt), newer / "frames" / probe / (form + rt), dirs_exist_ok=True)
                shutil.copy(newer / "logs" / f"{probe}_{form}{nt}.log", newer / "logs" / f"{probe}_{form}{rt}.log")
        edit_pixel(sorted((newer / "frames" / probe / (form + rt)).glob("*_export_pins.png"))[0], 3, 3)
        for name, key, want_rc, want in (("a later root's cell is the one compared", "declutter", 1, "BYTE MISMATCH"),
                                        ("a cell the later root lacks keeps the first reference", "exportdialog", 0, "-> PASS")):
            run = tmp if key == "declutter" else ref
            probe2, form2, rt2, nt2 = CELLS[key]
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                if key != "declutter":
                    run = pathlib.Path(tempfile.mkdtemp(prefix="fg_selftest_"))
                    copy_run(ref, run, key)
                rc = g.main(["--ref", str(ref), "--ref", str(newer), "--run", str(run), "--probe", probe2, "--form", form2,
                             "--ref-tag", rt2, "--run-tag", nt2, "--masks", str(masks)])
            if key != "declutter":
                shutil.rmtree(run, ignore_errors=True)
            ok = rc == want_rc and want in buf.getvalue()
            results.append(ok)
            print(f"{'OK ' if ok else 'BAD'} {name}: rc={rc} (want {want_rc}) contains {want!r}")
            if not ok:
                print(buf.getvalue())
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
        shutil.rmtree(newer, ignore_errors=True)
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
