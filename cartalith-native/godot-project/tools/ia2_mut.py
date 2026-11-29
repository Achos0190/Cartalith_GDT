"""IA-2 mutants for `ia2_dock_drive.gd` (MISTAKES.md "Mutation-test": exact literal, occurs once, BUILD_ERROR apart from
SURVIVED, restored in `finally`, file hash checked after). Each mutant runs on the desktop form from a COPY of an
already-imported scratch root (`base_root`, made by the launcher from this tree); the mutation is written into that copy
only, so the tree itself is never edited.
Usage: python -I ia2_mut.py <godot exe> <launcher fd.py> <dll> <out dir> <base_root>   (IA0_SRC names this cartalith-native)
"""
import hashlib, os, pathlib, shutil, subprocess, sys

TAB, CRLF = chr(9), chr(13) + chr(10)
MUTANTS = [
    # the row is not registered: Generate roads' search and its pin checks go red
    ("not_registered", "shell/workspaces/infrastructure_workspace.gd",
     TAB + 'DccWidgets.as_command(_gen_roads_btn, "generate_roads", "Generate roads")' + CRLF, ""),
    # the row calls a different callable: both WORLD pill rows bound to mode "a", so SCULPT's side effect goes red
    ("other_callable", "shell/workspaces/world_workspace.gd",
     '"call": Callable(app, "_on_mode_switch_pressed").bind("world", mode)})',
     '"call": Callable(app, "_on_mode_switch_pressed").bind("world", "a")})'),
    # the desktop bar is not redrawn after a star press (the call becomes `pass`): the chip check goes red
    ("star_no_bar_refresh", "shell/dcc_shell.gd", TAB + TAB + "qb.refresh()" + CRLF, TAB + TAB + "pass" + CRLF),
]


def main(godot, fd, dll, out, base_root, only=""):
    for name, rel, old, new in MUTANTS:
        if only and name != only:
            continue
        root = pathlib.Path("C:/cw/ia2_mut_root_" + name)
        shutil.rmtree(root, ignore_errors=True)
        shutil.copytree(base_root, root, ignore=shutil.ignore_patterns("appdata", "localappdata"))
        p = root / "godot-project" / rel
        raw = p.read_bytes()
        before = hashlib.sha256(raw).hexdigest()
        text = raw.decode("utf-8")
        assert text.count(old) == 1, (name, text.count(old))
        try:
            p.write_bytes(text.replace(old, new).encode("utf-8"))
            r = subprocess.run([sys.executable, "-I", fd, godot, "--shell", "desktop", "res://tools/ia2_dock_drive.gd",
                                "--dll", dll, "--out", f"{out}/mut_{name}", "--root", str(root), "--timeout", "600"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace",
                               env=dict(os.environ, IA2_FORM="desktop"))
        finally:
            p.write_bytes(raw)
        assert hashlib.sha256(p.read_bytes()).hexdigest() == before, "restore failed: " + rel
        log = r.stdout + r.stderr
        pathlib.Path(out, f"mutant_{name}.txt").write_text(log, encoding="utf-8")
        fails = [l for l in log.splitlines() if "IA2|FAIL" in l]
        broke = "Parse Error" in log or "IA2|DONE" not in log
        verdict = "BUILD_ERROR" if broke else ("KILLED" if fails else "SURVIVED")
        print(name, verdict, *fails[:6], sep="\n  ")
        shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    main(*sys.argv[1:7])
