"""Literal mutants for the 2026-12-12 timeline pass (the comparison against the owner's mockup, and Undo after a
duplicate import).

Each mutant is an exact literal replace that must occur exactly once, in a SCRATCH copy of the shell (a `fennara_drive.py`
root's `godot-project`), never in the repository: the scratch files are overwritten from the repository's first, mutated,
the drive is run, and they are overwritten from the repository again in a `finally` (their hashes then equal the
repository's). The mutants of one group are aimed at different checks of one drive on one form, so they are applied
together and the run must print one FAIL per mutant (`MISTAKES.md` "Mutation-test"; the method of `ladder_mutants.py`).
A named check that stays `ok` is reported SURVIVED and the script exits 1.

  python -I cartalith-native/tools/timeline_visual_mutants.py GODOT_EXE DLL SCRATCH_ROOT [group ...]

Groups: prompt (ladder_fix_drive, desktop), ladder (ladder_drive, desktop), tablet (ladder_drive, tablet),
undo (vault_copy_import_drive, desktop). With no group named, all four run.
"""
import hashlib, pathlib, subprocess, sys

REPO = pathlib.Path(__file__).resolve().parents[1]
SHELL = "godot-project/shell/"

# group -> (drive, form, [(file, exact old text, new text, the check that must turn red)])
GROUPS = {
    "prompt": ("ladder_fix_drive", "desktop", [
        ("chronos_prompt.gd", "verdict.custom_minimum_size.x = maxf(120.0, minf(ceilf(one_line) + 2.0, vrow.size.x))",
         "verdict.custom_minimum_size.x = 120.0", "the verdict sentence is one line"),
        ("chronos_prompt.gd", 'res.visible = stl.text != "" or undo.visible', "res.visible = true",
         "before any choice the result line is empty and takes no room"),
    ]),
    "ladder": ("ladder_drive", "desktop", [
        ("chronos_prompt.gd", 'verdict.visible = verdict.text != ""', "verdict.visible = true",
         "an empty sentence takes no room"),
        ("chronos_items.gd", '_table.add_theme_constant_override("item_margin", 0)', '_table.add_theme_constant_override("item_margin", 16)',
         "L2: rows carry no tree indent"),
        ("chronos_items.gd", "mb.size_flags_vertical = Control.SIZE_SHRINK_CENTER", "mb.size_flags_vertical = Control.SIZE_FILL",
         "L2: the Kind pill is no taller than the Source pill"),
        ("chronos_lanes.gd", " and placed >= prev_end + 2.0:", ":",
         "L1: no point's label lies under another mark of its sub-row"),
    ]),
    "tablet": ("ladder_drive", "tablet", [
        ("chronos_lanes.gd", "return maxf(EMPTY_LANE_H, float(_fs()) + 4.0)", "return EMPTY_LANE_H",
         "L1: an empty lane keeps its title clear of the next"),
        ("chronos_items.gd", '_doc_btn.add_theme_font_size_override("font_size", maxi(10, _fs()))', '_doc_btn.add_theme_font_size_override("font_size", 10)',
         "tablet L2: 'Open as document' is lettered at the bar's 13 px"),
    ]),
    "undo": ("vault_copy_import_drive", "desktop", [
        ("chronos_prompt.gd", 'if not (word == "import" and (got["added"] as PackedInt64Array).is_empty() and _undo.has(key)):', "if true:",
         "one Undo takes every imported row back, even after a duplicate import"),
    ]),
}


def sha(p):
    return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()


def main():
    godot, dll, root = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
    names = sys.argv[4:] or list(GROUPS)
    scratch = root / "godot-project" / "shell"
    assert scratch.is_dir(), f"{scratch} is not a drive root's shell (run a drive with --root {root} first)"
    bad = 0
    for g in names:
        drive, form, muts = GROUPS[g]
        files = sorted({m[0] for m in muts})
        try:
            for f in files:  # the repository's text first, so a mutant is a mutant of the code under test
                (scratch / f).write_bytes((REPO / SHELL / f).read_bytes())
            for f, old, new, _check in muts:
                raw = (scratch / f).read_bytes()
                assert raw.count(old.encode()) == 1, f"{f}: {old!r} occurs {raw.count(old.encode())} times"
                (scratch / f).write_bytes(raw.replace(old.encode(), new.encode()))
            out = root.parent / f"mut_{g}"
            r = subprocess.run([sys.executable, "-I", str(REPO / "tools" / "fennara_drive.py"), godot, "--shell", form, f"res://tools/{drive}.gd",
                                "--dll", dll, "--out", str(out), "--root", str(root), "--timeout", "900", "--fresh"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace")
            lines = r.stdout.splitlines()
            if any("Parse Error" in l or "SCRIPT ERROR" in l for l in lines) or not any(l.startswith("ok") for l in lines):
                print(f"BUILD_ERROR  group {g}: the mutated shell did not run"); print(*lines[-8:], sep="\n"); bad += 1
                continue
            for _f, old, _new, check in muts:
                hit = [l for l in lines if check in l]
                verdict = "KILLED" if any(l.startswith("FAIL") for l in hit) else ("SURVIVED" if hit else "NOT_REACHED")
                bad += verdict != "KILLED"
                print(f"{verdict:12} {g}/{form}: {check}  <- {old[:70]!r}", flush=True)
            other = [l for l in lines if l.startswith("FAIL") and "ctx.error" not in l and not any(m[3] in l for m in muts)]
            for l in other:  # collateral reds are listed, not hidden: a mutant may break a later step too
                print(f"  also red: {l[:160]}")
        finally:
            for f in files:
                (scratch / f).write_bytes((REPO / SHELL / f).read_bytes())
                assert sha(scratch / f) == sha(REPO / SHELL / f)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    main()
