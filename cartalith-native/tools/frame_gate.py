"""GT-frame: the GUI frame gate comparator (REFACTOR_PLAN.md GT-frame / G0-f1; REFACTOR_DESIGN_REVIEW.md section 5a items 1-4).

WHAT IT DOES
    Compares one set of GUI-probe results (`--run`) against a reference set (`--ref`, normally R0's
    `docs/evidence/refactor-r0-2026-12-21/baseline_gui`).  Both are folders in the layout `tools/run_probe.py` writes:
        <root>/frames/<probe>/<form>[_<tag>]/*.png      the frames a probe saved
        <root>/logs/<probe>_<form>[_<tag>].log          the probe's full stdout
    For every (probe, form) cell it applies four modes, one per frame or per log:
      1. BYTE      `viewerframe`'s frames and `declutter`'s `*_export_*` frames (renderer output of fixed inputs, which is what
                   the render moves change): the file bytes must be equal.  Any `.png` that does not decode (exportdialog's
                   5-byte `dlg_<form>.png` placeholder) is also compared by bytes; a `.tsv`/`.txt` table a probe writes
                   (`civilcensus`'s census.tsv, which quotes the run's scratch path) line by line after the log normalisers.
                   SAVES: a `.ctl` project a probe writes (`regenflow`'s ten) is never compared as a file, whose zip headers
                   carry the clock, but by GT-save's rule (`resave_gate.rs`): the same members in the same order, each with
                   the same compression method, size, CRC-32 and compressed bytes.  The count compared is printed.
      2. MASKED    every other shell screenshot: decoded to RGBA and compared with ZERO tolerance outside the mask for that
                   probe, form and image size (`--masks`, made by `mkmask` from the pixels that differed between EVERY available
                   run of the cell, widened over text lines: the plan's "two runs" was measured insufficient, see lane-D README).
                   Pixels inside the mask are not compared; they are counted so a mask that swallows the frame is visible.
                   WHICH CELLS ARE INFO belongs to the masks: a mask folder with an `info_cells.json` ({"probe form": reason})
                   names them for the reference it was measured on; without the file the built-in `INFO_CELLS` holds (R0's
                   reference and lane D's masks).
                   ONE exception to zero (`rounding_places`, Ruling LC item 43): a frame whose only differences are 1 of 255, in at
                   most 24 pixels, in runs one pixel wide, is printed as ROUNDING with its places and does not fail.
      3. EXCLUDED  `x4` frames, every `townpins` phone frame and every `newproj` frame: not compared for pixels (what moves
                   them is unexplained, review 5a item 3).  Their probe's CHECK LINES still gate (mode 4).
      4. CHECK     per cell: the SET of FAIL-class lines must equal the reference's, and no OK-class line the reference
                   printed may be missing from the run (a multiset: a line printed twice must still be printed twice).  Lines
                   are normalised first: wall-clock numbers (`123 ms`, `0.5 s`), scratch / frame / user-data paths and
                   whitespace; digits in summary lines (`RESULT ... checks=575 fails=6`).  Numbers that are measurements of the
                   product (`got=3 want=4`, `(2154 x 1642)`) are NOT normalised: they are the identity the gate protects.

WHAT IT MUST NEVER DO
    * Pass on empty input: no cells, a cell with no log, a reference cell with no check line, zero frames and zero check lines
      compared overall, or the reference and run being the very same folder, all fail.
    * Skip a missing frame, a frame of a different size, or a frame with no mask: each fails the cell.
    * Compare a mask that was not derived for exactly that probe, form and size.
    * Call a difference ROUNDING in a BYTE frame, or silently: every such frame is printed with its places and counted.
    * Treat a probe's own PASS/FAIL verdict as the gate: red probes gate identity through their check lines (a red probe is a
      reference, not an excuse).
    * Write anywhere except `--report`, `--diff-out` and (`mkmask`) `--out`.

    `--rust-step` (P-3): the step changes Rust, so REF is the parent's run and RUN the step's, and each cell's two result files
    (`logs/<probe>_<form>[_<tag>].json`, `run_probe.py`) must name the library they loaded, with DIFFERENT `dll_sha256`, and
    the same one before and after that run.  The same hash is red: the two runs loaded one build and would agree whatever
    the step did.  A different hash proves nothing by itself (identical source relinks to another hash): that a run's
    library is of its source is `run_probe.py`'s check, which refuses one older than the source and records the commit.

USAGE
    python -I tools/frame_gate.py --ref REF [--ref NEWER ...] --run RUN [--masks DIR] [--probe P ...] [--form F ...] [--rust-step]
                                  [--ref-tag T --run-tag T] [--self-pairs] [--report FILE] [--diff-out DIR]
    python -I tools/frame_gate.py mkmask --out DIR --probe P --form F [--pixels-only] [--dilate 1 --thin-rows 24 --pad-y 2 --pad-x 24] FRAMEDIR FRAMEDIR [...]
    With several `--ref` roots each cell is compared with the last root that holds it (a re-recorded cell beside the
    untouched record). The run is expected to be a complete run of every cell in the reference (use --probe/--form to narrow both); a probe that was
    not run is reported as a failure, never silently skipped.
    `--self-pairs` compares R0's own two runs of each cell (first of '' / `_a`, against first of `_b` / `_r`) inside `--ref`.
    Exit status: 0 = gate passed, 1 = at least one cell failed, 2 = refused (bad arguments or empty input).

DEPENDENCIES
    Pillow and numpy (already installed with this project's Python; nothing is installed by this tool).  The R0 runner is
    stdlib-only, but decoding PNGs for a masked compare in pure Python is too slow for 1080 x 2340 frames.
"""
import argparse
import collections
import fnmatch
import hashlib
import json
import pathlib
import re
import struct
import sys
import zipfile

try:
    import numpy as np
    from PIL import Image
except ImportError as e:  # a clear refusal beats a traceback in a gate
    sys.exit(f"frame_gate.py: needs Pillow and numpy ({e})")

FORMS = ("desktop", "tablet", "phone", "headless")
BYTE, MASKED, INFO, EXCLUDED = "byte", "masked", "info", "excluded"

# INFO cells (lane-D verifier fix 1, owner direction Ruling LC item 13, 2026-12-21: the owner's eye covers what automated comparison
# cannot).  A cell is PIXEL-GATED only if its mask held on at least 4 held-out runs (leave-one-out, `masks_tool.py holdout`) with 0 pixels
# outside; these 9 cells did not (leaks in 1 to 4 of their 4 to 5 folds, lane-D `holdout_output.txt`), so a green tree can fail them.
# For them the comparator still computes the masked diff, prints `info: N px outside the mask` and writes `--diff-out` images, but the
# pixels never fail the gate; a missing frame, an empty or undecodable file and a size change still do, and the cell's check lines still gate
# (as for `x4`).  When a step touches the GDScript shell, the INFO diff images of these cells go to the owner.  Promote a cell back by
# deleting it here once its probe waits for layout and tiles to settle and it passes 4 held-out folds with 0 leaks.
INFO_CELLS = {
    ("ctxphone", "phone"), ("lmglyph", "desktop"), ("declutter", "phone"), ("declutter", "tablet"), ("factionhub", "desktop"),
    ("llmpanel", "desktop"), ("llmpanel", "tablet"), ("llmpanel", "phone"), ("exportdialog", "phone"),
}

# Run-to-run differences measured on R0's own pairs of runs and on the lane-D second runs (declutter, exportdialog,
# civilcensus, factionhub, townpins, llmpanel):
# the only differences in the check lines were these, and nothing else.  Each pattern is applied in this order.
_NORMALISERS = [
    # scratch roots and the user-data path: the run folder's name, the project copy's `config/name`, the frames folder.
    # That one is `frames/<probe>/<form>[_<tag>]`, the form by name: a run root that is itself called `frames` is no frames
    # folder, and read as one it made a scratch path under it a new ERROR line (T3-b's check, 2026-12-29).
    (re.compile(r"[A-Za-z]:[\\/][^\s\"']*?[\\/]frames[\\/][^\\/\s\"']+[\\/](?:desktop|tablet|phone|headless)(?:_[^\\/\s\"']+)?(?=[\\/\s\"']|$)"), "<FRAMES>"),
    # the run's scratch APPDATA however deep `--scratch` is (RR-2: a folder per pass read as a new ERROR line)
    (re.compile(r"[A-Za-z]:[\\/][^\"'\n]*?[\\/](?=appdata[\\/]Godot[\\/]app_userdata)"), "<SCRATCH>/"),
    (re.compile(r"[A-Za-z]:[\\/]cw[\\/][^\\/\s\"']+[\\/][^\\/\s\"']+"), "<SCRATCH>"),
    (re.compile(r"(app_userdata[\\/])[^\\/\n]*?(?=[\\/])"), r"\1<PROJ>"),
    # wall-clock readings: "2801 ms", "0.5 s", "17.62s" (the `[np  17.62s]` prefix of newproj's lines)
    (re.compile(r"\b\d+(?:\.\d+)?\s?(?:ms|s)\b"), "<T>"),
    # the export dialog's reply is JSON with the encode time in it: `"ms": 512.9548` (R0 exportdialog desktop vs `_r`)
    (re.compile(r'("ms"\s*:\s*)[\d.]+'), r"\1<T>"),
    # llmpanel's loopback mock server takes an ephemeral port each run, and the size of godot.log it greps varies
    (re.compile(r"(127\.0\.0\.1:)\d+"), r"\1<PORT>"),
    (re.compile(r"(godot\.log \()\d+( bytes\))"), r"\1<N>\2"),
    # ctxphone's "time_left does not advance" check prints a clock-dependent value on both sides of `got=... want=...`
    (re.compile(r"(time_left[^\n]*?got=)[-\d.]+( want=)[-\d.]+"), r"\1<T>\2<T>"),
    (re.compile(r"\s+"), " "),
]
# Readings in OK lines that two runs of ONE build print differently (measured, RR-2 dry run, 2026-12-28).  Keyed by probe, and applied
# to no other: everywhere else a number in a line is the identity the gate protects.  The probe's own bar still judges each, so a
# reading past it is a FAIL line, which keeps its numbers.
_VOLATILE = {
    # the style-change control: 0.905 and 0.971 of the pixels
    "viewkeep": (re.compile(r"\d\.\d{3}(?= of pixels\))"), "<N>"),
    # `PASS  name  detail`: levels met, frames on which the drawn set changed, metres, MB and tiles follow the frame timing
    "view3d_quadtree": (re.compile(r"^(PASS  .*?  ).*$"), r"\1<measured>"),
}
# A summary line's counts are the number of checks, which the individual lines already gate.
_SUMMARY = re.compile(r"RESULT|^\s*==\s*done|^\s*[A-Z]+\s+-{4}|\bchecks=|\bprobe(?: \[\w+\])?:\s*(?:PASS|FAIL|\d+ FAIL)")
# An OK or FAIL verdict token at the start of a line, after an optional all-caps tag word, newproj's `[np  1.2s]` or a
# probe's own `[name]` tag (`[newworld_sync]   OK ...`; engine lines `[INFO`/`[WARN` are dropped before this is read).
_VERDICT = re.compile(r"^\s*(?:\[np\s+[\d.]+s\]\s+|\[[a-z0-9_]+\]\s+)?(?:[A-Z][A-Z0-9_]*\s+)?(ok|OK|PASS|FAIL|PROBE-FAIL)(?=\s|:|$)")
# Product numbers a refactor must not move (lane-D verifier fix 4): fgui2_walk's number of command rows and the asset bake's counts.  Gated as OK
# lines with their digits kept; a non-zero `failed` count in them is a FAIL-class line.
_PRODUCT = re.compile(r"^\s*WALK \d+ command rows|\bbake \d+ baked, \d+ skipped, \d+ failed")
_NONZERO_FAILED = re.compile(r"\b[1-9]\d* failed\b")
# Engine and script diagnostics: not verdicts, but a NEW one against the reference fails the gate (a reference one is allowed).
_ERRLINE = re.compile(r"^(?:ERROR|WARNING):|^\s+(?:at: |\[\d+\] |GDScript backtrace)")
_ERR_NORMALISERS = [
    (re.compile(r"(\.gd:)\d+"), r"\1N"),  # a refactor of the shell shifts GDScript line numbers; the file and function stay
    (re.compile(r"\b\d+( ObjectDB instances| RIDs? of type| resources still in use)"), r"#\1"),  # leak counts at exit
]
_ZERO_FAIL = re.compile(r"\b0 (?:FAIL\w*|failed|fails)\b|\bfails=0\b|\(0 failed")
_FAIL_WORD = re.compile(r"\bFAIL(?:ED)?\b|FAILURE\(S\)|\bfails=[1-9]|SCRIPT ERROR|ABORT")


def normalise(line):
    """Strip run-specific text from one log line (see `_NORMALISERS`) and, for a summary line, its digits."""
    for pat, rep in _NORMALISERS:
        line = pat.sub(rep, line)
    line = line.strip()
    if _SUMMARY.search(line):
        line = re.sub(r"\d+", "#", line)
    return line


def classify(line):
    """Return 'fail', 'ok' or None for one raw log line.  A check line is a verdict-token line or a result/summary line; a
    FAIL-class line carries a FAIL word that is not a zero count ("0 failed").  Engine log lines (`[INFO`, `ERROR:`) are None.
    A line that BEGINS `ok` is OK whatever its text names (`ok no SCRIPT ERROR anywhere`): the words are what was checked."""
    if line.startswith("[INFO") or line.startswith("[WARN"):
        return None
    m = _VERDICT.match(line)
    summary = bool(_SUMMARY.search(line)) or bool(_PRODUCT.search(line))
    is_check = bool(m) or summary or "FAILURE(S)" in line or "SCRIPT ERROR" in line or "FAILED" in line
    if not is_check:
        return None
    if m and m.group(1) in ("FAIL", "PROBE-FAIL"):
        return "fail"
    if m and m.group(1) in ("ok", "OK") and not summary:  # a summary that begins so still has its failed count read
        return "ok"
    stripped = _ZERO_FAIL.sub("", line)
    # a non-zero "N failed" in a summary or product line is a failure ("== done: 3 failed ==", "RESULT: PASS (4 failed, 7 checks)")
    if _FAIL_WORD.search(stripped) or (summary and _NONZERO_FAILED.search(stripped)):
        return "fail"
    return "ok"


def normalise_error(line):
    """`normalise` plus the two rules that make an ERROR/WARNING/backtrace line comparable across runs and across shell edits."""
    line = normalise(line)
    for pat, rep in _ERR_NORMALISERS:
        line = pat.sub(rep, line)
    return line


def check_lines(log_path, probe=""):
    """(fail multiset, ok multiset, error-line set) from one probe log, all keyed by normalised text.  The error set holds the engine
    `ERROR:`/`WARNING:` lines and the script backtrace lines that are not themselves verdicts.  `probe` picks its `_VOLATILE` readings."""
    fails, oks, errs = collections.Counter(), collections.Counter(), set()
    for raw in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
        k = classify(raw)
        if k == "fail":
            fails[normalise(raw)] += 1
        elif k == "ok":
            oks[normalise(_VOLATILE[probe][0].sub(_VOLATILE[probe][1], raw) if probe in _VOLATILE else raw)] += 1
        elif _ERRLINE.search(raw):
            errs.add(normalise_error(raw))
    return fails, oks, errs


def table_fields(raw_bytes):
    """A `.tsv`/`.txt` table as a list of field lists: ONLY the path normalisers (the first four of `_NORMALISERS`: frames, scratch, user
    data) are applied, then each line is split on tabs, with no clock or whitespace normaliser, so a changed tooltip such as "1.0 s" or a
    value moved one tab column is a difference (lane-D verifier fix 2)."""
    out = []
    for l in raw_bytes.decode("utf-8", "replace").splitlines():
        for pat, rep in _NORMALISERS[:4]:
            l = pat.sub(rep, l)
        out.append(l.split("\t"))
    return out


def info_cells(maskdir):
    """{(probe, form): reason} of the cells whose pixels are reported and never fail, for this mask folder: its
    `info_cells.json` when it has one (the list then replaces `INFO_CELLS`, so a cell absent from it gates), else
    `INFO_CELLS`."""
    f = maskdir / "info_cells.json" if maskdir else None
    if f is None or not f.is_file():
        return {c: "lane D: leaked in a held-out run (INFO_CELLS)" for c in INFO_CELLS}
    return {tuple(k.split(" ", 1)): v for k, v in json.loads(f.read_text(encoding="utf-8")).items()}


# Frames a probe takes while the picture is meant to be moving (RR-2, 2026-12-28): reported, never failed, and left out of every
# mask.  A mask is per frame size, so their differences would blind every other frame of that size.
#   view3d_quadtree c_path_*: taken along a camera path as tiles arrive; c_path_12 had two pictures in 15 runs of one shell (S1-a1).
MOVING_FRAMES = {("view3d_quadtree", "desktop"): ("c_path_*",),
                 ## A reply mid-stream, or stopped mid-stream: how many words have arrived is the mock server's timing.
                 **{("llmpanel", f): ("llm3_*_3_streaming*", "llm3_*_7_stopped*") for f in ("desktop", "tablet", "phone")}}


def moving(probe, form, name):
    """Whether this frame is one of `MOVING_FRAMES`."""
    return any(fnmatch.fnmatchcase(name, g) for g in MOVING_FRAMES.get((probe, form), ()))


def frame_mode(probe, form, name, info=INFO_CELLS):
    """Which pixel mode a frame is in (byte, masked, info or excluded).  Review 5a items 1 to 3 plus `INFO_CELLS`; change them here and nowhere else."""
    if probe == "viewerframe":
        return BYTE
    if probe == "declutter" and "_export_" in name:
        return BYTE
    if probe == "newproj" or (probe == "townpins" and form == "phone"):
        return EXCLUDED
    if re.search(r"(?:^|[_\-.])x4(?:[_\-.]|$)", name):
        return EXCLUDED
    return INFO if (probe, form) in info or moving(probe, form, name) else MASKED


def _decode(path):
    """RGBA uint8 array of a PNG, or None if the file is not an image (a placeholder, a truncated file)."""
    try:
        with Image.open(path) as im:
            return np.array(im.convert("RGBA"))
    except Exception:
        return None


# The most pixels a frame may differ in and still be ROUNDING (Ruling LC item 43).  The most seen is 13 (shell finds check, 2026-12-23).
ROUNDING_PX = 24


def rounding_places(ra, na, out):
    """The places, as text, where `out` (True = a pixel that differs outside the mask) is only rounding, or None if it is more.

    What it is (measured, `docs/evidence/refactor-r1.5-shell-finds-verify-2026-12-23/README.md` section 1): at a letter's upright edge a few
    pixels of ONE column take the value next door, 1 of 255.  Which way they fall is settled when the process starts and can change with
    a line of script that does nothing.  So all of this must hold: no channel moves by more than 1; at most `ROUNDING_PX` pixels; and every
    run is one pixel wide, that is, no differing pixel touches one in the column beside it, not even at a corner.  A wash of colour touches
    its neighbours, and a changed letter moves by more than 1.  It must never be widened to make a red gate green: that is the owner's word."""
    if int(out.sum()) > ROUNDING_PX or int(np.abs(ra.astype(int) - na.astype(int)).max(axis=2)[out].max()) > 1:
        return None
    left, right = out[:, :-1], out[:, 1:]
    if (left & right).any() or (left[:-1] & right[1:]).any() or (left[1:] & right[:-1]).any():
        return None
    places = []  # one entry per run, top to bottom within a column
    for x, y in sorted((int(x), int(y)) for y, x in zip(*np.where(out))):
        if places and places[-1][0] == x and places[-1][2] == y - 1:
            places[-1][2] = y
        else:
            places.append([x, y, y])
    return ", ".join(f"x{x} y{y0}" + (f"..{y1}" if y1 > y0 else "") for x, y0, y1 in places)


def save_members(path):
    """A `.ctl` project as GT-save compares it, one tuple per member in archive order: name, compression method, size, CRC-32 and
    the stored (compressed) bytes.  The stored bytes stand for the content, so no zstd decoder is needed: equal method and equal
    stored bytes decompress alike.  The member headers' date and time are left out; they differ between any two runs."""
    data = path.read_bytes()
    out = []
    with zipfile.ZipFile(path) as z:
        for i in z.infolist():
            name_len, extra_len = struct.unpack_from("<HH", data, i.header_offset + 26)  # the local header, 30 bytes
            at = i.header_offset + 30 + name_len + extra_len
            out.append((i.filename, i.compress_type, i.file_size, i.CRC, data[at:at + i.compress_size]))
    return out


def save_diff(ref, run):
    """Why two `.ctl` saves differ (`save_members`), or "" when they are the same save.  A file that is no archive, or an
    archive with no member, is a difference: it must never pass by holding nothing."""
    try:
        a, b = save_members(ref), save_members(run)
    except (zipfile.BadZipFile, struct.error) as e:
        return f"not a readable save ({e})"
    if not a:
        return "the reference save has no member"
    if [m[0] for m in a] != [m[0] for m in b]:
        return f"members or their order differ ({len(a)} against {len(b)})"
    changed = [x[0] for x, y in zip(a, b) if x != y]
    return f"{len(changed)} member(s) differ: {', '.join(changed[:6])}" if changed else ""


def _mask_path(maskdir, probe, form, w, h):
    """File name of the mask for one probe, form and frame size: a mask is only valid for exactly the size it was measured at."""
    return maskdir / f"{probe}__{form}__{w}x{h}.png"


def _load_mask(path):
    """A mask PNG as a boolean array, True where the pixel is NOT compared.  Never returns a mask of another size than the file."""
    with Image.open(path) as im:
        return np.array(im.convert("L")) > 0  # 1-bit PNG: white = masked (not compared)


def cell_dirs(root, tag, probes=None, forms=None):
    """Every (probe, form) that has a frames folder named `<form><tag>` under `root`."""
    out = []
    fr = root / "frames"
    if not fr.is_dir():
        return out
    for pd in sorted(p for p in fr.iterdir() if p.is_dir()):
        for f in FORMS:
            if (pd / (f + tag)).is_dir() and (not probes or pd.name in probes) and (not forms or f in forms):
                out.append((pd.name, f))
    return out


def compare_cell(probe, form, ref_root, ref_tag, run_root, run_tag, maskdir, diff_out=None):
    """Compare one cell of two run roots (the folder layout `run_probe.py` writes).  See `compare_dirs`."""
    return compare_dirs(probe, form, ref_root / "frames" / probe / (form + ref_tag), run_root / "frames" / probe / (form + run_tag),
                        ref_root / "logs" / f"{probe}_{form}{ref_tag}.log", run_root / "logs" / f"{probe}_{form}{run_tag}.log", maskdir, diff_out)


def compare_dirs(probe, form, rd, nd, rl, nl, maskdir, diff_out=None, check_logs=True):
    """Compare one cell given its two frame folders and two logs.  Returns a dict: `fails` (human-readable failures; empty = pass),
    per-mode frame counts, `rounding` (frames that differ by rounding only, see `rounding_places`), `info_px` and `info` (the INFO cells' pixels outside the mask, never failures).  `check_logs=False`
    (the leave-one-out fold runner, whose runs are spread over several roots) skips mode 4."""
    res = dict(probe=probe, form=form, fails=[], byte=0, masked=0, saves=0, info=[], info_px=0, excluded=0, masked_px_inside=0, ok_lines=0, fail_lines=0, rounding=[])
    f = res["fails"]
    if rd.resolve() == nd.resolve():
        f.append("reference and run are the same folder (a vacuous compare)")
        return res
    if not nd.is_dir():
        f.append(f"run folder missing: {nd}")
        return res
    info = info_cells(maskdir)
    res["info_why"] = info.get((probe, form), "a frame taken in motion (MOVING_FRAMES)")
    ref_files = {p.name: p for p in rd.iterdir() if p.is_file() and p.name != "result.json"}
    run_files = {p.name: p for p in nd.iterdir() if p.is_file() and p.name != "result.json"}
    for name in sorted(set(ref_files) - set(run_files)):
        f.append(f"MISSING FRAME {name}")
    for name in sorted(set(run_files) - set(ref_files)):
        res.setdefault("extra", []).append(name)  # new frames are reported, not failed: the reference cannot judge them
    for name in sorted(set(ref_files) & set(run_files)):
        rp, np_ = ref_files[name], run_files[name]
        rb, nb = rp.read_bytes(), np_.read_bytes()
        if not rb or not nb:
            f.append(f"{name}: empty file (ref {len(rb)} bytes, run {len(nb)} bytes)")
            continue
        if name.lower().endswith(".ctl"):  # a saved project, in every cell and every pixel mode
            res["saves"] += 1
            if why := save_diff(rp, np_):
                f.append(f"{name}: SAVE MISMATCH, {why}")
            continue
        mode = frame_mode(probe, form, name, info)
        if mode == EXCLUDED:
            res["excluded"] += 1
            continue
        ra = _decode(rp) if name.lower().endswith(".png") else None
        if ra is None:  # not an image: only bytes (or, for a text table, its fields) can be compared
            mode = BYTE
        if mode == BYTE:
            res["byte"] += 1
            if name.lower().endswith((".tsv", ".txt")):
                same = table_fields(rb) == table_fields(nb)  # path normalisers only; see `table_fields`
                why = "table fields differ"
            elif rb == nb:
                same, why = True, ""
            else:
                na = _decode(np_) if ra is not None else None
                if na is not None and na.shape == ra.shape and (na == ra).all():
                    why = "pixels equal, ENCODING differs (the file was re-encoded; the renderer's pixels did not move)"
                elif na is not None and na.shape == ra.shape:
                    why = f"PIXELS DIFFER ({int((na != ra).any(axis=2).sum())} px)"
                else:
                    why = "bytes differ"
                same = False
            if not same:
                f.append(f"{name}: BYTE MISMATCH, {why} (sha256 {hashlib.sha256(rb).hexdigest()[:12]} vs {hashlib.sha256(nb).hexdigest()[:12]})")
            continue
        na = _decode(np_)
        if na is None:
            f.append(f"{name}: run frame does not decode as an image")
            continue
        if ra.shape != na.shape:
            f.append(f"{name}: SIZE MISMATCH ref {ra.shape[1]}x{ra.shape[0]} vs run {na.shape[1]}x{na.shape[0]}")
            continue
        h, w = ra.shape[:2]
        mp = _mask_path(maskdir, probe, form, w, h) if maskdir else None
        mask = None
        if mp is not None and mp.is_file():
            mask = _load_mask(mp)
            if mask.shape != (h, w):
                f.append(f"{name}: mask {mp.name} is {mask.shape[1]}x{mask.shape[0]}, frame is {w}x{h}")
                continue
        elif mode == MASKED:
            f.append(f"{name}: NO MASK for {probe} {form} {w}x{h} (expected {mp})")
            continue
        else:
            mask = np.zeros((h, w), bool)  # an INFO frame with no mask: report every differing pixel, still no failure
        res["masked"] += 1
        diff = (ra != na).any(axis=2)
        res["masked_px_inside"] += int((diff & mask).sum())
        out = diff & ~mask
        n = int(out.sum())
        if n:
            ys, xs = np.where(out)
            where = f"{n} px outside the mask, bbox x{xs.min()}..{xs.max()} y{ys.min()}..{ys.max()} (frame {w}x{h})"
            if mode == INFO:
                res["info_px"] += n
                res["info"].append(f"{name}: {where}")
            elif (places := rounding_places(ra, na, out)) is not None:
                res["rounding"].append(f"{name}: {n} px by 1 of 255 at {places}")
            else:
                f.append(f"{name}: {n} px differ OUTSIDE the mask, bbox x{xs.min()}..{xs.max()} y{ys.min()}..{ys.max()} (frame {w}x{h})")
            if diff_out:
                diff_out.mkdir(parents=True, exist_ok=True)
                Image.fromarray((out * 255).astype("uint8"), "L").save(diff_out / f"{probe}_{form}_{name}")
    if not check_logs:
        return res
    # check lines (mode 4)
    if not rl.is_file():
        f.append(f"reference log missing: {rl}")
        return res
    if not nl.is_file():
        f.append(f"run log missing: {nl}")
        return res
    rf, ro, re_ = check_lines(rl, probe)
    nf, no, ne = check_lines(nl, probe)
    res["ok_lines"], res["fail_lines"] = sum(ro.values()), sum(rf.values())
    if not rf and not ro:
        f.append(f"reference log {rl.name} has no check line at all (an empty reference proves nothing)")
        return res
    for k, c in sorted((nf - rf).items()):  # a multiset: a FAIL printed 4 times instead of once is a new FAIL
        f.append(f"NEW FAIL LINE x{c}: {k[:200]}")
    for k, c in sorted((rf - nf).items()):
        f.append(f"FAIL LINE GONE x{c} (the reference's red is part of the baseline; re-baseline it deliberately): {k[:200]}")
    for k, c in sorted((ro - no).items()):
        f.append(f"OK LINE MISSING x{c}: {k[:200]}")
    for k in sorted(ne - re_):  # engine ERROR:/WARNING: lines and backtraces the reference did not have
        f.append(f"NEW ERROR LINE: {k[:200]}")
    return res


def dll_hash(root, probe, form, tag):
    """The `dll_sha256` `run_probe.py` recorded for one run, or None: no result file, one from before it recorded it, or a
    run during which the library changed (its hash then names no run)."""
    try:
        r = json.loads((root / "logs" / f"{probe}_{form}{tag}.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    before = r.get("dll_sha256")
    return before if r.get("dll_sha256_after", before) == before else None


def rust_step_fails(ref_root, ref_tag, run_root, run_tag, probe, form):
    """`--rust-step`'s failures for one cell (empty = pass): both runs name their library and the two differ.  A missing hash
    fails; it must never be read as "differs"."""
    a, b = dll_hash(ref_root, probe, form, ref_tag), dll_hash(run_root, probe, form, run_tag)
    if not a or not b:
        return [f"NO DLL HASH (ref {a and a[:12]}, run {b and b[:12]}): a Rust step needs both runs to name the library they loaded"]
    if a == b:
        return [f"SAME DLL {a[:12]} in the reference and the run: the run did not load the step's build"]
    return []


def cmd_compare(a):
    """The default command: pick the cells (every cell of `--ref`, or R0's own pairs with `--self-pairs`), compare each with
    `compare_cell`, print one row per cell and the failures under it.  Returns 0 pass, 1 a cell failed, 2 refused (an empty or
    missing root, no cells, or nothing compared).  Never writes except `--report` and `--diff-out`."""
    refs, run = [pathlib.Path(r) for r in a.ref], pathlib.Path(a.run)
    ref = refs[0]

    def newest(probe, form, tag):
        """The last `--ref` root that holds the cell's frames: a later root's cell stands in place of an earlier one's."""
        return next((r for r in reversed(refs) if (r / "frames" / probe / (form + tag)).is_dir()), ref)

    maskdir = pathlib.Path(a.masks) if a.masks else None
    probes, forms = set(a.probe or []), set(a.form or [])
    jobs = []  # (probe, form, ref_tag, run_tag)
    skipped = []
    if a.self_pairs:
        seen = set()
        for tag in ("", "_a", "_b", "_r"):
            for c in cell_dirs(ref, tag, probes, forms):
                seen.add(c)
        for probe, form in sorted(seen):
            first = next((t for t in ("", "_a") if (ref / "frames" / probe / (form + t)).is_dir()), None)
            second = next((t for t in ("_b", "_r") if (ref / "frames" / probe / (form + t)).is_dir()), None)
            if first is None or second is None:
                skipped.append(f"{probe} {form}: only one run in the root")
            else:
                jobs.append((probe, form, first, second))
        run = ref
    else:
        if a.ref_tag is None:
            # R0's reference is the untagged first run of each cell, except `viewerframe`, which R0 only ran as `_a` and `_b`
            found = {}
            for root in refs:
                for tag in ("_a", ""):
                    for c in cell_dirs(root, tag, probes, forms):
                        found[c] = tag
            jobs += [(probe, form, tag, a.run_tag) for (probe, form), tag in sorted(found.items())]
        else:
            cells = sorted({c for root in refs for c in cell_dirs(root, a.ref_tag, probes, forms)})
            jobs += [(probe, form, a.ref_tag, a.run_tag) for probe, form in cells]
    for root in refs:
        if not root.is_dir() or not (root / "frames").is_dir():
            print(f"REFUSED: reference root has no frames/ folder: {root}")
            return 2
    if not run.is_dir() or not (run / "frames").is_dir():
        print(f"REFUSED: run root has no frames/ folder: {run}")
        return 2
    if not jobs:
        print("REFUSED: no cells to compare (empty input or filters match nothing)")
        return 2
    results = []
    diff_out = pathlib.Path(a.diff_out) if a.diff_out else None
    for probe, form, rt, nt in jobs:
        root = ref if a.self_pairs else newest(probe, form, rt)
        results.append(compare_cell(probe, form, root, rt, run, nt, maskdir, diff_out))
        results[-1]["ref"] = str(root)
        if a.rust_step:
            results[-1]["fails"] += rust_step_fails(root, rt, run, nt, probe, form)
    tot_frames = sum(r["byte"] + r["masked"] + r["saves"] for r in results)
    tot_lines = sum(r["ok_lines"] + r["fail_lines"] for r in results)
    print(f"{'cell':<26}{'byte':>5}{'masked':>7}{'excl':>5}{'in-mask px':>11}{'info px':>9}{'ok lines':>9}{'fail lines':>11}  verdict")
    bad = 0
    for r in results:
        v = "PASS" if not r["fails"] else "FAIL"
        bad += v == "FAIL"
        print(f"{r['probe'] + ' ' + r['form']:<26}{r['byte']:>5}{r['masked']:>7}{r['excluded']:>5}{r['masked_px_inside']:>11}{r['info_px']:>9}{r['ok_lines']:>9}{r['fail_lines']:>11}  {v}")
        if len(refs) > 1 and r["ref"] != str(ref):
            print(f"      = reference of this cell: {r['ref']}")
        if r["saves"]:
            print(f"      = {r['saves']} save(s) compared member by member (GT-save's rule; the archive's clock is not read)")
        if r["info"]:
            print(f"      i INFO cell, pixels never fail: {r['info_why']}")
        for m in r["info"]:
            print(f"      i info: {m}")
        for m in r["rounding"]:
            print(f"      ~ ROUNDING {m}")
        for m in r["fails"]:
            print(f"      - {m}")
        for m in r.get("extra", []):
            print(f"      . extra frame in run (not judged): {m}")
    for s in skipped:
        print(f"skipped: {s}")
    if tot_frames == 0 and tot_lines == 0:
        print("REFUSED: nothing was compared (zero frames and zero check lines)")
        return 2
    rounded = sum(len(r["rounding"]) for r in results)
    print(f"{len(results)} cells, {tot_frames} frames and saves compared, {tot_lines} reference check lines, "
          + (f"{rounded} frame(s) ROUNDING, " if rounded else "") + f"{bad} cell(s) failed -> {'FAIL' if bad else 'PASS'}")
    if a.report:
        pathlib.Path(a.report).write_text(json.dumps(dict(cells=results, skipped=skipped, failed=bad), indent=1, default=str), encoding="utf-8")
    return 1 if bad else 0


def _dilate(m, n):
    """Grow a boolean mask by n pixels in every direction (square structuring element), without scipy."""
    if n <= 0:
        return m
    p = np.pad(m, n)
    out = np.zeros_like(m)
    for dy in range(2 * n + 1):
        for dx in range(2 * n + 1):
            out |= p[dy:dy + m.shape[0], dx:dx + m.shape[1]]
    return out


def _clusters(m, pad_x, pad_y):
    """Connected clusters of a boolean mask after growing it by `pad_x` horizontally and `pad_y` vertically, as (y0, y1, x0, x1)
    extents (inclusive rows, columns) of the ORIGINAL pixels in each cluster.  Row runs are joined with a union-find, so no scipy is needed."""
    h, w = m.shape
    g = np.pad(m, ((pad_y, pad_y), (pad_x, pad_x)))
    d = np.zeros_like(m)
    for dx in range(2 * pad_x + 1):  # horizontal then vertical growth, separable
        d |= g[pad_y:pad_y + h, dx:dx + w]
    gv = np.pad(d, ((pad_y, pad_y), (0, 0)))
    dd = np.zeros_like(d)
    for dy in range(2 * pad_y + 1):
        dd |= gv[dy:dy + h]
    parent = []

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    runs, prev = [], []  # prev: (x0, x1, id) of the row above
    for y in range(h):
        row = dd[y]
        edge = np.flatnonzero(np.diff(np.concatenate(([0], row.view(np.uint8), [0]))))
        cur = []
        for k in range(0, len(edge), 2):
            x0, x1 = int(edge[k]), int(edge[k + 1])
            parent.append(len(parent))
            rid = len(parent) - 1
            runs.append((y, x0, x1, rid))
            for px0, px1, pid in prev:
                if px0 < x1 and x0 < px1:
                    parent[find(rid)] = find(pid)
            cur.append((x0, x1, rid))
        prev = cur
    ext = {}
    for y, x0, x1, rid in runs:
        e = ext.setdefault(find(rid), [y, y, x0, x1])
        e[0], e[1], e[2], e[3] = min(e[0], y), max(e[1], y), min(e[2], x0), max(e[3], x1)
    # the runs are of the GROWN mask: shrink each extent back by the padding to the original pixels' extent
    return [(min(lo + pad_y, hi), max(hi - pad_y, lo), min(x0 + pad_x, x1), max(x1 - pad_x, x0)) for lo, hi, x0, x1 in ext.values()]


def _bands(m, pad_x, pad_y, thin_rows, wide_px=12):
    """The mask for one size, from the union `m` of differing pixels: the differing pixels themselves, and, for every cluster of
    them at most `thin_rows` rows high and at least `wide_px` wide, the cluster's rows across the FRAME'S WHOLE WIDTH (a narrower
    cluster, such as a blinking caret 5 px wide, only gets its own bounding box grown by the padding).
    Why: a status line prints different digits each run.  Two runs only show the glyph pixels that happened to differ, and a
    third run differs at other pixels of the same text.  Measured on R0 (lane D, third runs): the raw two-run mask left 3 140 px of
    `exportdialog` and 122 042 px of `factionhub` outside it, nearly all in the same rows; a text line differed 200 px to the left of
    the span two runs covered; a clock digit that changes only when the hour does (phone, x 59..64) showed in one run of three.
    A cluster at most `thin_rows` rows high is a line of text (a status line is 7 rows, the phone's clock 19).  A taller cluster (a
    block of map tiles that landed at capture time) is NOT widened: bounding boxes of those swallowed 59 to 89 % of the frame, and
    full-width rows for a 5 px caret took `llmpanel` from 0.3 % to 13 %."""
    out = m.copy()
    for y0, y1, x0, x1 in _clusters(m, pad_x, pad_y):
        if y1 - y0 + 1 <= thin_rows:
            if x1 - x0 + 1 >= wide_px:
                out[max(y0 - pad_y, 0):y1 + pad_y + 1, :] = True
            else:
                out[max(y0 - pad_y, 0):y1 + pad_y + 1, max(x0 - pad_x, 0):x1 + pad_x + 1] = True
    return out


def derive_masks(dirs, probe, form, dilate=1, pixels_only=False, thin_rows=24, pad_y=2, pad_x=24):
    """Masks for (probe, form) from two or more runs of it: {(w, h): (mask, raw differing px)}, or a string saying why not.
    Union, over every pair of runs and every MASKED-mode frame of the same size, of the pixels that differ; then `_dilate`
    and (unless `pixels_only`) `_bands`.  Used by `mkmask` and by the lane-D leave-one-out check, so both see one rule."""
    dirs = [pathlib.Path(d) for d in dirs]
    if len(dirs) < 2 or any(not d.is_dir() for d in dirs):
        return "mkmask needs two or more existing frame folders"
    names = sorted(p.name for p in dirs[0].glob("*.png") if frame_mode(probe, form, p.name) in (MASKED, INFO) and not moving(probe, form, p.name))
    if not names:
        return f"{probe} {form} has no masked-mode frames"
    acc = {}
    for name in names:
        imgs = []
        for d in dirs:
            if not (d / name).is_file():
                return f"{name} is missing from {d}"
            im = _decode(d / name)
            if im is None:
                imgs = []  # not an image (the 5-byte placeholder): compared by bytes at gate time, no mask needed
                break
            imgs.append(im)
        if not imgs:
            continue
        if any(i.shape != imgs[0].shape for i in imgs):
            return f"{name} has different sizes across the runs"
        h, w = imgs[0].shape[:2]
        m = acc.setdefault((w, h), np.zeros((h, w), bool))
        for i in range(len(imgs)):
            for j in range(i + 1, len(imgs)):
                m |= (imgs[i] != imgs[j]).any(axis=2)
    out = {}
    for size, m in acc.items():
        raw = int(m.sum())
        m = _dilate(m, dilate)
        if not pixels_only:
            m = _bands(m, pad_x, pad_y, thin_rows)
        out[size] = (m, raw)
    return out


def cmd_mkmask(a):
    """Write one mask per image size for (probe, form) from `derive_masks`.  A mask is written even when empty (a measured-stable
    frame set); a size with no masked frame writes nothing, so a missing mask means 'never measured' and the compare refuses it."""
    r = derive_masks(a.dirs, a.probe, a.form, a.dilate, a.pixels_only, a.thin_rows, a.pad_y, a.pad_x)
    if isinstance(r, str):
        print("REFUSED: " + r)
        return 2
    out = pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    idx_path = out / "INDEX.json"
    idx = json.loads(idx_path.read_text(encoding="utf-8")) if idx_path.is_file() else {}
    for (w, h), (m, raw) in sorted(r.items()):
        Image.fromarray((m * 255).astype("uint8"), "L").convert("1").save(_mask_path(out, a.probe, a.form, w, h), optimize=True)
        idx[f"{a.probe}__{a.form}__{w}x{h}"] = dict(size=[w, h], diff_px=raw, masked_px=int(m.sum()), fraction=round(float(m.sum()) / (w * h), 5),
                                                      dilate=a.dilate, bands=not a.pixels_only, runs=len(a.dirs))
        print(f"{a.probe} {a.form} {w}x{h}: {raw} differing px, mask {int(m.sum())} px ({100.0 * m.sum() / (w * h):.2f}% of the frame), from {len(a.dirs)} runs")
    idx_path.write_text(json.dumps(idx, indent=1, sort_keys=True), encoding="utf-8")
    return 0


def main(argv):
    """Entry point: `mkmask ...` builds masks, anything else is the compare.  Returns the process exit status."""
    if argv and argv[0] == "mkmask":
        p = argparse.ArgumentParser(prog="frame_gate.py mkmask")
        p.add_argument("--out", required=True)
        p.add_argument("--probe", required=True)
        p.add_argument("--form", required=True)
        p.add_argument("--dilate", type=int, default=1, help="grow the differing pixels by N px (anti-aliasing neighbours)")
        p.add_argument("--pixels-only", action="store_true", help="the raw union of differing pixels, no row-band expansion")
        p.add_argument("--thin-rows", type=int, default=24)
        p.add_argument("--pad-y", type=int, default=2)
        p.add_argument("--pad-x", type=int, default=24)
        p.add_argument("dirs", nargs="+")
        return cmd_mkmask(p.parse_args(argv[1:]))
    p = argparse.ArgumentParser(prog="frame_gate.py")
    p.add_argument("--ref", required=True, action="append", help="repeat: a later root's cell stands for an earlier root's")
    p.add_argument("--run", required=True)
    p.add_argument("--masks")
    p.add_argument("--probe", action="append")
    p.add_argument("--form", action="append")
    p.add_argument("--ref-tag", default=None, help="reference folder suffix; default: the untagged run, else `_a` (R0's viewerframe)")
    p.add_argument("--run-tag", default="")
    p.add_argument("--self-pairs", action="store_true")
    p.add_argument("--rust-step", action="store_true", help="the reference and the run must have loaded different libraries")
    p.add_argument("--report")
    p.add_argument("--diff-out")
    return cmd_compare(p.parse_args(argv))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
