"""Runs a drive script (`func run(ctx)`, `res://tools/...`) in the SubViewport host `tools/drive_vp_host.tscn`, at a handset's real pixels.

The phone forms `fennara_drive.py --shell phone` can open are real windows (450 x 975 at density 1.094); a unit near 1 hides a
double scale (44 x 1.09^2 is 52 px). This runs the same script with the shell inside a SubViewport of `--vp WxH` (default 1080 x 2340
at density 2.8125, unit 2.62, the OnePlus 6T class) in a window the monitor can hold. Used by `town_title_drive.gd`,
`vault_pins_drive.gd` and `phone_nav_drive.gd` (Ruling IN item 4).

  python -I vp_drive.py GODOT ROOT SCRIPT OUTDIR PHASE[,PHASE...] [VPSIZE [DENSITY]] [KEY=VALUE ...]

ROOT is a scratch copy of `godot-project` made by `fennara_drive.py`'s `scratch_shell` (its `godot-project/` already imported,
carrying the shell under test, `tools/` refreshed). Each PHASE is one launch (`TT_PHASE`: "edit" runs with it unset); the first
launch starts with an empty scratch APPDATA under `AD=<dir>` (default `ROOT`), never the user's, and later phases keep it, so a
phase that reopens what the one before saved works. `KEY=VALUE` words are put in the environment (`TT_SHOTS`, `NAV_SHOTS`,
`VP_SHOTS`). The window lock `C:/cw/.win_lock` is taken per launch (mkdir) and released only by the launch that made it. Prints each
phase's FAIL lines and summary line; exit 1 when a launch failed.
"""
import os, pathlib, shutil, subprocess, sys, time

LOCK = pathlib.Path("C:/cw/.win_lock")


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    godot, root, script, out, phases = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3], pathlib.Path(sys.argv[4]), sys.argv[5].split(",")
    rest = sys.argv[6:]
    plain = [a for a in rest if "=" not in a]
    vp = plain[0] if plain else "1080x2340"
    dens = plain[1] if len(plain) > 1 else "2.8125"
    extra = dict(a.split("=", 1) for a in rest if "=" in a)
    ad = pathlib.Path(extra.pop("AD")) if "AD" in extra else root
    proj = root / "godot-project"
    for d in ("appdata", "localappdata", "worlds"):
        shutil.rmtree(ad / d, ignore_errors=True)
        (ad / d).mkdir(parents=True)
    cfg = ad / "appdata" / "cartalith_settings.cfg"
    cfg.write_text('[storage_roots]\n\nprojects="%s"\n' % (ad / "worlds").as_posix())
    bad = 0
    for ph in phases:
        env = dict(os.environ, APPDATA=str(ad / "appdata"), LOCALAPPDATA=str(ad / "localappdata"), CARTALITH_CONFIG_PATH=str(cfg),
                   TT_PHASE="" if ph == "edit" else ph, TT_SHOTS=str(out / "shots"), **extra)
        while True:
            try:
                LOCK.mkdir()
                break
            except FileExistsError:
                time.sleep(5)
        (LOCK / "owner").write_text(f"vp_drive.py pid {os.getpid()} {script} {time.ctime()}")
        try:
            p = subprocess.run([godot, "--path", str(proj), "--resolution", "540x1000", "res://tools/drive_vp_host.tscn", "--", "--vp", vp,
                                "--force-touch", "--density", dens, "--drive", script, "--out", str(out / ph)],
                               env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        finally:
            (LOCK / "owner").unlink(missing_ok=True)
            LOCK.rmdir()
        out.mkdir(parents=True, exist_ok=True)
        (out / f"{ph}_stdout.txt").write_text(p.stdout + p.stderr, encoding="utf-8")
        lines = [l for l in p.stdout.splitlines() if l.startswith("FAIL") or "SCRIPT ERROR" in l or " drive (" in l or l.startswith(("VAULT", "PHONE NAV"))]
        print(ph, "rc", p.returncode)
        for l in lines:
            print("  ", l[:200])
        bad += 1 if p.returncode else 0
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
