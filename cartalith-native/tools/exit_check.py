"""Does a thread still have our library's code on its stack when Godot unmaps it? (The exit crash 0xC0000005, 2026-12-22,
`docs/evidence/refactor-r1.5-exit-crash-2026-12-22/`.) One headless run answers it; the crash itself is rare and needs dozens.

What: builds `exit_catcher.rs`, puts it as an extra extension into a project COPY, runs `_terrmissing_probe.gd` headless and reads
the catcher's log. PASS (exit 0): the probe passed, the process ended with 0 and `cartalith_godot.dll` stayed mapped to the end, or
went with none of its code on another thread. FAIL (1): it was unmapped under a live thread, or the process crashed. 2: could not run.
Windows only. Must never be pointed at the repository's own `godot-project`: it adds files to the copy (refused).

Usage: python -I exit_check.py --proj <copy root>/godot-project --scratch DIR
   The copy is laid out as for `run_probe.py`: the DLL under `<copy root>/target/debug/`, an imported `.godot`, and the fixture
   `<copy root>/crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip`.
"""
import os, pathlib, re, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"  # the pinned build, as in run_probe.py
MANIFEST = ('[configuration]\nentry_symbol = "exitc_entry"\ncompatibility_minimum = 4.2\nreloadable = false\n\n'
            '[libraries]\nwindows.x86_64 = "res://exitc/exit_catcher.dll"\n')


def install(proj):
    """Builds the catcher into `proj` and registers it before every other extension, so it sees them load. Safe to repeat."""
    d = proj / "exitc"
    d.mkdir(exist_ok=True)
    subprocess.run(["rustc", "-O", "--edition", "2021", "-Awarnings", "--crate-type", "cdylib", str(HERE / "exit_catcher.rs"), "-o", str(d / "exit_catcher.dll")], check=True)
    (d / "exit_catcher.gdextension").write_text(MANIFEST)
    lst = proj / ".godot" / "extension_list.cfg"
    me = "res://exitc/exit_catcher.gdextension"
    rest = [l for l in lst.read_text().splitlines() if l and l != me]
    lst.write_text("\n".join([me] + rest) + "\n")


def judge(rc, out, log):
    """(ok, one line why). Reads the catcher's log only; an absent library or a missing end line is a failure, not a pass."""
    if "RESULT PASS" not in out:
        return False, "the probe did not pass"
    if not re.search(r" LOAD \S+ \S+ .*cartalith_godot\.dll", log):
        return False, "the library was never loaded, or the catcher was not"
    live = re.search(r"UNLOAD \S+ \S+ .*cartalith_godot\.dll\n(?:.*\n)*?.*with_library_code=(\d+)", log)
    if rc != 0 or " CRASH " in log:
        return False, f"the process ended with 0x{rc & 0xffffffff:x}"
    if live and int(live[1]):
        return False, f"the library was unmapped with {live[1]} threads still inside its code"
    if " PROCESS EXIT" not in log:
        return False, "the catcher saw no process end"
    return True, "no thread was left in unmapped code" if live else "the library stayed mapped until the process ended"


if __name__ == "__main__":
    a = sys.argv[1:]
    if "--proj" not in a or "--scratch" not in a:
        sys.exit(__doc__)
    proj, scratch = (pathlib.Path(a[a.index(k) + 1]).resolve() for k in ("--proj", "--scratch"))
    if proj == HERE.parent / "godot-project" or not (proj / ".godot" / "extension_list.cfg").exists():
        print("exit_check: --proj must be an imported project COPY")
        sys.exit(2)
    install(proj)
    ap = scratch / "appdata"
    ap.mkdir(parents=True, exist_ok=True)
    logp = scratch / "catcher.log"
    logp.unlink(missing_ok=True)
    env = dict(os.environ, APPDATA=str(ap), LOCALAPPDATA=str(ap), CARTALITH_CONFIG_PATH=str(ap / "c.cfg"), EXITC_LOG=str(logp))
    p = subprocess.run([GODOT, "--headless", "--path", str(proj), "--script", "res://_terrmissing_probe.gd"], env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300)
    ok, why = judge(p.returncode, p.stdout, logp.read_text(errors="replace") if logp.exists() else "")
    print(f"exit_check {'PASS' if ok else 'FAIL'}: {why}")
    sys.exit(0 if ok else 1)
