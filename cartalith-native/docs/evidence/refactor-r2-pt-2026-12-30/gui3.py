"""PT-1: the re-recorded `regenflow` cells of the screen gate (`C:/cw/rr_ref/gui3`), and the proof of what they differ from
the old record (`gui2`) in.

WHY THREE RECORDS
    `gui2` was recorded on `f057cf090`, before two merged changes to the app (RR-5, the older-land warning) and one to the
    probe itself (`_probe_kit.gd::steady`, which rewrites timings and waits for the picture). So the difference old to new
    is split in two with a middle record, MID: the f057cf090 shell and gui2's own library (its sha256 checked against
    gui2's run records), walked by today's probe. OLD to MID is then the probe's doing, MID to NEW the app's.

WHAT IT DOES
    `prove OLD MID NEW INSTRUMENTED_LOGS [A B]...`
        each pair A B: two records of one build and probe. A pixel that differs between them is run noise.
        INSTRUMENTED_LOGS: the `logs/` of a second pass of NEW by a probe that also printed the rectangle of every open
        dialog after each frame (`FRAME name`, `CARD x y w h`). For each of the four cells:
          * the same files;
          * OLD to MID: every saved project is the same member for member (one library wrote both);
          * MID to NEW: every saved project differs only in `params.json`, which must be the old one less keys of
            `resave_gate.rs`'s `REMOVED_KEYS` (read from that file, not copied), and every one of those keys must be gone
            somewhere; the check lines and error lines are the same; `cards.json` differs only in the older-land frame,
            whose card holds the same texts in the same order plus one; every frame's differing pixel is one the gate
            never compares (its mask for that cell and size), or is run noise, or, in the older-land frame alone, lies inside
            the dialog.
        OLD to MID pixels are counted and printed, not judged: these cells are INFO in the gate (their pixels never fail).
    `record NEW`  writes `manifest.sha256` (every file of NEW) and `logs/` (each cell's check and error lines) beside itself.
    `verify NEW`  NEW's files against `manifest.sha256`.
WHAT IT MUST NEVER DO
    Write outside its own folder; call a frame explained on a rectangle of another frame; pass on zero cells, zero saves or
    zero frames.
"""
import hashlib
import json
import pathlib
import re
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
NATIVE = HERE.parents[2]
sys.path.insert(0, str(NATIVE / "tools"))
import frame_gate as g  # noqa: E402

MASKS = NATIVE / "docs/evidence/refactor-rr-2026-12-28/gui/masks"
CELLS = (("regenflow", "desktop"), ("regenflow", "tablet"), ("regenflow", "phone"), ("regenflow_shots", "phone"))
# Pixels allowed round a dialog's own rectangle (its border and shadow). A labelled judgement, small beside the card.
PAD = 24


def removed_keys():
    text = (NATIVE / "crates/cartalith-godot/tests/resave_gate.rs").read_text(encoding="utf-8")
    block = re.search(r"const REMOVED_KEYS: \[&str; (\d+)\] = \[(.*?)\];", text, re.S)
    keys = set(re.findall(r'"([^"]+)"', block.group(2)))
    assert len(keys) == int(block.group(1)), "REMOVED_KEYS read wrongly"
    return keys


def save_differences(a, b, gone):
    """The differences of two saves; the keys of `gone` that `a`'s `params.json` held and `b`'s does not are added to
    `seen` and are no difference."""
    out, seen = [], set()
    with zipfile.ZipFile(a) as x, zipfile.ZipFile(b) as y:
        if x.namelist() != y.namelist():
            return [f"members differ: {sorted(set(x.namelist()) ^ set(y.namelist()))}"], seen
        for n in x.namelist():
            i, j = x.getinfo(n), y.getinfo(n)
            if (i.compress_type, i.file_size, i.CRC) == (j.compress_type, j.file_size, j.CRC):
                continue
            if n != "params.json":
                out.append(f"member {n} differs")
                continue
            p, q = json.loads(x.read(n)), json.loads(y.read(n))
            old, new = p.pop("cartalith", {}), q.pop("cartalith", {})
            dropped = set(old) - set(new)
            seen |= dropped
            if p != q:
                out.append("params.json differs outside its cartalith block")
            if dropped - gone:
                out.append(f"params.json lost keys that were not removed: {sorted(dropped - gone)}")
            if set(new) - set(old):
                out.append(f"params.json gained keys: {sorted(set(new) - set(old))}")
            changed = [k for k in set(old) & set(new) if old[k] != new[k]]
            if changed:
                out.append(f"params.json changed values: {sorted(changed)}")
    return out, seen


def card_rects(log):
    """`{frame name: [dialog rects]}` from the instrumented pass's log: the `CARD` lines after each `FRAME` belong to it."""
    frames, last = {}, None
    for line in pathlib.Path(log).read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith("FRAME "):
            last = line[6:].strip()
            frames[last] = []
        elif line.startswith("CARD ") and last:
            frames[last].append(tuple(int(v) for v in line.split()[1:5]))
    return frames


def card_differences(a, b):
    """`cards.json` of two cells: equal but for the older-land frame, whose card gained exactly one text."""
    x, y = (json.loads(p.read_text(encoding="utf-8")) for p in (a, b))
    out = []
    for frame in sorted(set(x) | set(y)):
        if x.get(frame) == y.get(frame):
            continue
        old, new = [[t[0] for t in c.get(frame, [])] for c in (x, y)]
        added = [t for t in new if t not in old]
        kept = [t for t in new if added and t != added[0]]
        # The record holds the texts on screen: on a phone the added paragraph pushes the last ones of the scroll below the
        # fold, above the card's last text (its footer), which stays.
        same = bool(kept) and kept[-1] == old[-1] and kept[:-1] == old[:len(kept) - 1]
        if "older_project" not in frame or len(added) != 1 or not same:
            out.append(f"cards.json {frame}: {old} against {new}"[:600])
        else:
            print(f"    cards.json {frame}: one text added: {added[0]!r}; {len(old) - len(kept)} pushed below the fold")
    return out


def prove(old, mid, new, inst, *noise):
    gone = removed_keys()
    bad, saves, pictures, all_dropped = [], 0, 0, set()
    for probe, form in CELLS:
        o, m, n = (r / "frames" / probe / form for r in (old, mid, new))
        names = lambda d: sorted(p.name for p in d.iterdir() if p.suffix in (".png", ".ctl") or p.name == "cards.json")
        if not names(o) == names(m) == names(n):
            bad.append(f"{probe} {form}: other files: {names(o)} / {names(m)} / {names(n)}"[:600])
            continue
        lines = [g.check_lines(r / "logs" / f"{probe}_{form}.log", probe) for r in (old, mid, new)]
        # MID was run with another layout of the scratch APPDATA; only that folder's name is set aside.
        for _, _, errs in lines:
            moved = {re.sub(r"<SCRATCH>/[^/]+/Godot", "<SCRATCH>/appdata/Godot", e) for e in errs}
            errs.clear()
            errs.update(moved)
        for what, i in (("old to middle", 0), ("middle to new", 1)):
            for kind, x, y in zip(("fail", "check", "error"), lines[i], lines[i + 1]):
                if x != y:
                    gained, lost = sorted(set(y) - set(x)), sorted(set(x) - set(y))
                    note = f"{probe} {form}: {what}: {kind} lines gained {gained[:5]}, lost {lost[:5]}"[:600]
                    if i:
                        bad.append(note)
                    else:
                        print(f"    (the probe's) {note}")
        print(f"  {probe} {form}: {sum(lines[2][1].values())} check lines, the same in all three")
        bad += [f"{probe} {form} {d}" for d in card_differences(m / "cards.json", n / "cards.json")]
        rects = card_rects(inst / f"{probe}_{form}.log")
        for name in names(n):
            if name.endswith(".ctl"):
                saves += 1
                if g.save_diff(o / name, m / name):
                    bad.append(f"{probe} {form} {name}: old to middle: {g.save_diff(o / name, m / name)}")
                diffs, dropped = save_differences(m / name, n / name, gone)
                all_dropped |= dropped
                bad += [f"{probe} {form} {name}: {d}" for d in diffs]
                continue
            if not name.endswith(".png"):
                continue
            pictures += 1
            x, y, z = (g._decode(d / name) for d in (o, m, n))
            if not x.shape == y.shape == z.shape:
                bad.append(f"{probe} {form} {name}: sizes {x.shape} / {y.shape} / {z.shape}")
                continue
            path = g._mask_path(MASKS, probe, form, z.shape[1], z.shape[0])
            seen = ~g._load_mask(path) if path.is_file() else True
            by_probe = int(((x != y).any(axis=2) & seen).sum())
            diff = (y != z).any(axis=2) & seen
            total = int(diff.sum())
            noisy = 0
            for a, b in zip(noise[::2], noise[1::2]):
                pa, pb = (r / "frames" / probe / form / name for r in (a, b))
                if pa.is_file() and pb.is_file():
                    u, v = g._decode(pa), g._decode(pb)
                    if u.shape == v.shape == z.shape:
                        moved = (u != v).any(axis=2) & diff
                        noisy += int(moved.sum())
                        diff &= ~moved
            if "older_project" in name:
                for cx, cy, w, h in rects.get(name[:-4], []):
                    diff[max(cy - PAD, 0):cy + h + PAD, max(cx - PAD, 0):cx + w + PAD] = False
            left = int(diff.sum())
            if by_probe or total:
                print(f"    {name}: the probe's {by_probe} px; the app's {total} px, {total - noisy - left} of them in the card, {noisy} run noise")
            if left:
                bad.append(f"{probe} {form} {name}: {left} unexplained px at {g._clusters(diff, 12, 4)[:6]}")
    print(f"{len(CELLS)} cells, {saves} saves, {pictures} frames; params.json keys gone: {len(all_dropped)} of the {len(gone)} removed")
    for b_ in bad:
        print("  UNEXPLAINED", b_)
    ok = not bad and saves and pictures and all_dropped == gone
    print("PROVEN" if ok else "NOT PROVEN")
    return 0 if ok else 1


def files(root):
    return sorted(p for p in root.rglob("*") if p.is_file())


def record(new):
    (HERE / "logs").mkdir(exist_ok=True)
    for probe, form in CELLS:
        log = new / "logs" / f"{probe}_{form}.log"
        keep = [l for l in log.read_text(encoding="utf-8", errors="replace").splitlines() if g.classify(l) or g._ERRLINE.search(l)]
        (HERE / "logs" / log.name).write_text("\n".join(keep) + "\n", encoding="utf-8", newline="\n")
        assert g.check_lines(HERE / "logs" / log.name, probe) == g.check_lines(log, probe), log.name
    lines = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.relative_to(new).as_posix()}" for p in files(new)]
    (HERE / "manifest.sha256").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(lines)} files in the manifest")
    return 0


def verify(new):
    want = dict(reversed(l.split("  ", 1)) for l in (HERE / "manifest.sha256").read_text(encoding="utf-8").splitlines())
    have = {p.relative_to(new).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in files(new)}
    wrong = sorted(k for k in set(want) | set(have) if want.get(k) != have.get(k))
    print(f"{len(want)} files recorded, {len(wrong)} differ {wrong[:8]}")
    return 1 if wrong or not want else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    cmd, *paths = sys.argv[1:]
    sys.exit({"prove": prove, "record": record, "verify": verify}[cmd](*map(pathlib.Path, paths)))
