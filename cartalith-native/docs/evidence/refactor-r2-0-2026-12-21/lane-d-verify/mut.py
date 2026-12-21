import sys, shutil, pathlib, io, contextlib, re
import numpy as np
from PIL import Image
sys.path.insert(0, "C:/cw/v0d/cartalith-native/tools")
import frame_gate as g
REF = pathlib.Path("C:/cw/v0d_run/r0"); FRESH = pathlib.Path("C:/cw/v0d_run/fresh")
MASKS = pathlib.Path("C:/cw/v0d/cartalith-native/docs/evidence/refactor-r2-0-2026-12-21/lane-d/masks")
TMP = pathlib.Path("C:/cw/v0d_run/tmp")

def mk(probe, form, src=FRESH, srctag=""):
    if TMP.exists(): shutil.rmtree(TMP)
    shutil.copytree(src/"frames"/probe/(form+srctag), TMP/"frames"/probe/form)
    (TMP/"logs").mkdir()
    shutil.copy2(src/"logs"/f"{probe}_{form}{srctag}.log", TMP/"logs"/f"{probe}_{form}.log")

def gate(probe, form, reftag=None, maskdir=MASKS):
    argv = ["--ref", str(REF), "--run", str(TMP), "--probe", probe, "--form", form, "--masks", str(maskdir)]
    if reftag is not None: argv += ["--ref-tag", reftag]
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        rc = g.main(argv)
    return rc, buf.getvalue()

def summarize(rc, out):
    lines = [l for l in out.splitlines() if l.startswith("      -") or "cells," in l]
    return rc, lines[:6], len(lines)

def frames(probe, form):
    return sorted((TMP/"frames"/probe/form).glob("*.png"))

def shift_all(probe, form, only=None):
    for p in frames(probe, form):
        if only and not only(p.name): continue
        a = np.array(Image.open(p).convert("RGBA"))
        Image.fromarray(np.roll(a, 1, axis=1), "RGBA").save(p)

if __name__ == "__main__":
    pass
