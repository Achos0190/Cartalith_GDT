"""RR-2: from the recorded passes, make the screen gate's masks, its report-only list, its check-line sets and the manifest.

WHAT IT DOES
    `build REF PASS [PASS ...] [--dry ROOT ...]`
        REF is the reference run (C:/cw/rr_ref/gui); each PASS a further recorded pass; each --dry root a rehearsal run made
        on an earlier tree.  For every cell with screenshots compared by pixels:
          * a rehearsal run counts as a run of the cell only if it is the SAME PICTURE: under the masks of the recorded
            passes alone, every frame matches REF outside the mask;
          * `masks/<probe>__<form>__<W>x<H>.png` from all runs that count (`frame_gate.py mkmask`, its defaults);
          * leave-one-out over those runs; a cell is pixel-gated only with 4 or more runs and no fold over its mask.
            Every other cell goes into `masks/info_cells.json` with the reason (`frame_gate.py::info_cells`).
        Then `logs/<probe>_<form>.log`: REF's check lines and engine error lines only (the gate reads them as REF's own log,
        which this proves cell by cell), and `manifest.sha256` over every file of REF.  Prints one row per cell.
    `verify REF`   REF's files against `manifest.sha256`.
WHAT IT MUST NEVER DO
    Write outside this folder; take a mask from a run that does not count; call a cell pixel-gated on fewer than 4 runs.
"""
import hashlib
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "tools"))
import frame_gate as g  # noqa: E402

NEEDED = 4  # held-out runs a cell needs before its pixels gate (frame_gate.py, INFO_CELLS)


def frames(d, probe, form):
    """The names of the frames in folder `d` that are compared by pixels (masked or report-only mode, and a real image)."""
    return sorted(p.name for p in d.glob("*.png") if g.frame_mode(probe, form, p.name, ()) == g.MASKED and g._decode(p) is not None)


def over(mask_from, probe, form, a, b):
    """Frames of folder `b` that would fail against folder `a` under the masks of `mask_from`: (count of frames, worst px).
    A difference the gate calls ROUNDING is not a failure; a missing frame or another size is."""
    m = g.derive_masks(mask_from, probe, form)
    if isinstance(m, str):
        return len(frames(a, probe, form)) or 1, -1
    bad = worst = 0
    if frames(a, probe, form) != frames(b, probe, form):
        return 1, -1
    for name in frames(a, probe, form):
        x, y = g._decode(a / name), g._decode(b / name)
        if x.shape != y.shape or x.shape[1::-1] not in m:
            return bad + 1, -1
        out = (x != y).any(axis=2) & ~m[x.shape[1::-1]][0]
        n = int(out.sum())
        if n and g.rounding_places(x, y, out) is None:
            bad, worst = bad + 1, max(worst, n)
    return bad, worst


# Causes seen by hand, added to a cell's report-only reason.  A cell named here is report-only even if its held-out runs
# would prove it: each of these differs between runs of one shell in a way five runs need not show.
NOTES = {
    "view3d_quadtree desktop": "frames c_path_* and a_entry differ between runs of one shell (c_path_12 has two pictures, both seen over "
                               "15 runs, lane S1-a1), and so does any frame that shows the WORLD dock's stage times",
    "plateframe desktop": "the x4 captures race the map's marker redraw: without the markers (7315 ink px) or with them (39547); "
                          "a 2 s wait before the capture gave 39547 in 3 of 3 runs",
    "regenflow_shots phone": "deep-zoom tiles are still streaming when the probe takes its frames",
}


def build(ref, passes, dry):
    """See the module's `build`.  Returns 1 if a filtered log does not read like the full one."""
    masks, logs = HERE / "masks", HERE / "logs"
    for d in (masks, logs):
        d.mkdir(exist_ok=True)
        for f in d.iterdir():
            f.unlink()
    info, table, rc = {}, [], 0
    for log in sorted((ref / "logs").glob("*.log")):
        probe, form = log.stem.rsplit("_", 1)
        keep = [l for l in log.read_text(encoding="utf-8", errors="replace").splitlines() if g.classify(l) or g._ERRLINE.search(l)]
        (logs / log.name).write_text("\n".join(keep) + "\n", encoding="utf-8", newline="\n")
        if g.check_lines(logs / log.name, probe) != g.check_lines(log, probe):
            print(f"{log.name}: the filtered log does not read like the full one")
            rc = 1
        cell = lambda root: root / "frames" / probe / form
        if not frames(cell(ref), probe, form):
            continue
        runs = [cell(ref)] + [cell(r) for r in passes if cell(r).is_dir()]
        names = ["ref"] + [r.name for r in passes if cell(r).is_dir()]
        recorded = list(runs)
        refused = []
        for r in dry:
            if not cell(r).is_dir():
                continue
            bad, worst = over(recorded, probe, form, cell(ref), cell(r))
            if bad:
                refused.append(f"{r.name} ({bad} frame(s), worst {worst} px)")
            else:
                runs.append(cell(r))
                names.append(r.name)
        if g.main(["mkmask", "--out", str(masks), "--probe", probe, "--form", form] + [str(d) for d in runs]):
            sys.exit(f"mkmask refused {probe} {form}")
        leaks = []
        if len(runs) >= NEEDED:
            for k in range(len(runs)):
                rest = runs[:k] + runs[k + 1:]
                bad, worst = over(rest, probe, form, rest[0], runs[k])
                if bad:
                    leaks.append(f"{names[k]} {worst} px in {bad} frame(s)")
            if leaks:
                info[f"{probe} {form}"] = f"leaked in {len(leaks)} of {len(runs)} held-out runs: " + "; ".join(leaks)
        else:
            info[f"{probe} {form}"] = f"{len(runs)} runs of this picture, {NEEDED} held-out runs are needed to prove its pixels"
        note = NOTES.get(f"{probe} {form}")
        if note:
            info[f"{probe} {form}"] = "; ".join(x for x in (info.get(f"{probe} {form}"), note) if x)
        table.append((probe, form, names, refused, leaks))
    (masks / "info_cells.json").write_text(json.dumps(info, indent=1, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
    index = json.loads((masks / "INDEX.json").read_text(encoding="utf-8"))
    for probe, form, names, refused, leaks in table:
        shares = [f"{v['fraction'] * 100:.2f}%@{k.split('__')[2]}" for k, v in index.items() if k.startswith(f"{probe}__{form}__")]
        print(f"{probe + ' ' + form:<26}{'INFO ' if f'{probe} {form}' in info else 'GATES'} runs={','.join(names)}"
              + (f" refused={';'.join(refused)}" if refused else "") + f" masked={' '.join(shares)}"
              + (f" leaks={len(leaks)}" if leaks else ""))
    lines = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.relative_to(ref).as_posix()}" for p in sorted(ref.rglob("*")) if p.is_file()]
    (HERE / "manifest.sha256").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(table)} cells with pixel frames, {len(info)} report only; {len(lines)} files in the manifest")
    return rc


def verify(ref):
    """Every file of the manifest is under `ref` with its hash, and nothing else is."""
    want = dict(reversed(l.split("  ", 1)) for l in (HERE / "manifest.sha256").read_text(encoding="utf-8").splitlines())
    got = {p.relative_to(ref).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in ref.rglob("*") if p.is_file()}
    bad = sorted(k for k in set(want) | set(got) if want.get(k) != got.get(k))
    for k in bad[:20]:
        print(("missing " if k not in got else "extra " if k not in want else "changed ") + k)
    print(f"{len(want)} files in the manifest, {len(bad)} wrong")
    return 1 if bad or not want else 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["verify"]:
        sys.exit(verify(pathlib.Path(a[1])))
    if a[:1] == ["build"]:
        cut = a.index("--dry") if "--dry" in a else len(a)
        sys.exit(build(pathlib.Path(a[1]), [pathlib.Path(x) for x in a[2:cut]], [pathlib.Path(x) for x in a[cut + 1:]]))
    sys.exit(__doc__)
