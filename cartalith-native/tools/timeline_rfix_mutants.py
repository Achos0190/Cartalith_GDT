"""Literal mutants for the timeline findings R2, R3, R4, R6, R8 to R11 and the Pad's two timeline findings (2026-12-13).

Same method as `timeline_visual_mutants.py` (whose runner this copies): each mutant is an exact literal replace that must
occur exactly once, applied to a SCRATCH copy of the shell (a `fennara_drive.py` root's `godot-project`), never to the
repository; the scratch files are rewritten from the repository before and after (`finally`, hashes compared). The mutants
of one group aim at different checks of `timeline_rfix_drive.gd` on one form, so a run must print one FAIL per mutant
(`MISTAKES.md` "Mutation-test"). A named check that stays `ok` is SURVIVED and the script exits 1.

  python -I cartalith-native/tools/timeline_rfix_mutants.py GODOT_EXE DLL SCRATCH_ROOT [group ...]

Groups: prompt (desktop), ladder (desktop), document (desktop), phone (phone_393). With no group named, all run.
"""
import hashlib, pathlib, subprocess, sys

REPO = pathlib.Path(__file__).resolve().parents[1]
SHELL = "godot-project/shell/"

# group -> (drive, form, [(file, exact old text, new text, the check that must turn red)])
GROUPS = {
    "prompt": ("timeline_rfix_drive", "desktop", [
        ("chronos_prompt.gd", "title = _summary.text # R8", 'title = "Timelines in your vault" # R8',
         "R8: the title bar carries the count"),
        ("chronos_prompt.gd", '_summary.visible = shell != null and shell.has_method("is_phone") and shell.is_phone()', "_summary.visible = true",
         "R8: and no header repeats it"),
        ("chronos_prompt.gd", "_scroll.custom_minimum_size.y = minf(_cards.get_combined_minimum_size().y, cap)", "_scroll.custom_minimum_size.y = cap",
         "R8 as it opens: the window is as tall as its list"),
        ("chronos_prompt.gd", 'gutter.add_theme_constant_override("margin_right", 10)', 'gutter.add_theme_constant_override("margin_right", 0)',
         "R9 one line open: every line's last control stands 16 px or more clear"),
        ("chronos_prompt.gd", "off.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN", "off.size_flags_horizontal = Control.SIZE_FILL",
         "R10: the epoch offset field is at most half its card's width"),
        ("chronos_prompt.gd", 'if String(c.get("standing", "")) in ["decided", "changed"] and prev in', "if false and prev in",
         "Pad: the reopened line lights Import..., the choice it carries"),
    ]),
    "ladder": ("timeline_rfix_drive", "desktop", [
        ("chronos_items.gd", "for tier in [markers, conflicts, founds, others]:", "for tier in [markers, conflicts, founds]:",
         "Pad: L0 ticks an imported event that is not a marker"),
        ("chronos_items.gd", "\t\tmove_child(_filters, 2)", "\t\tpass",
         "R11: right under the Filter button"),
        ("chronos_items.gd", '"imported": "diamond"', '"imported": "dot"',
         "R2: an imported point is hollow"),
        ("chronos_items.gd", "_search.custom_minimum_size.y = 0.0", "_search.custom_minimum_size.y = 36.0",
         "R3: the search field is the pills' height"),
    ]),
    "document": ("timeline_rfix_drive", "desktop", [
        ("chronos_items.gd", "row.set_icon(1, mark_icon(mark_shape(d), maxi(8, _fs())))", "row.set_icon(1, null)",
         "R2: every L2 row draws a mark"),
        ("markdown_editor.gd", 'text_edit.add_theme_font_override("font", DccTheme.mono())', "pass",
         "R4: the document is in the mono face"),
        ("markdown_editor.gd", "_hl.plain = true", "_hl.plain = false",
         "R4: a Chronos line is in the body's ink"),
    ]),
    "phone": ("timeline_rfix_drive", "phone_393", [
        ("chronos_prompt.gd", '_summary.visible = shell != null and shell.has_method("is_phone") and shell.is_phone()', "_summary.visible = false",
         "R8: the phone says the count once"),
        ("markdown_editor.gd", "return FILL_TEXT_MIN_PX if fill_host else PAGE_TEXT_MIN_PX", "return PAGE_TEXT_MIN_PX",
         "R6: Close does not lie over the document's text"),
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
            out = root.parent / f"tlr_mut_{g}"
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
