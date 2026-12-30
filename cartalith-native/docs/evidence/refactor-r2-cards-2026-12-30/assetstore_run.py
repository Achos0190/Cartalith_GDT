"""Runs `_assetstore_probe`'s five phases as its header says, one process each, on a scratch user folder.

    python -I assetstore_run.py <project copy made by make_copy.sh> <scratch folder, emptied> <form>...

Forms: desktop, tablet, phone. The window lock `C:/cw/.win_lock` is held per process. Exit 0 when every phase passes."""
import os
import pathlib
import shutil
import subprocess
import sys
import time

GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"  # the pinned build
FORMS = {"desktop": ["--vp", "1600x900"], "tablet": ["--vp", "1700x1000", "--force-touch", "--density=1.0"],
         "phone": ["--vp", "1080x2340", "--force-touch", "--density", "2.625"]}  # the probe's header
LOCK = pathlib.Path("C:/cw/.win_lock")


def phase(copy, root, form, name):
    """One start of the probe; prints its count and its FAIL lines, and says whether it passed."""
    env = dict(os.environ, APPDATA=str(root / "a"), LOCALAPPDATA=str(root / "l"), CARTALITH_CONFIG_PATH=str(root / "a/settings.cfg"))
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            time.sleep(3)
    (LOCK / "owner").write_text(f"assetstore_run.py pid {os.getpid()} {root}")
    try:
        r = subprocess.run([GODOT, "--path", str(copy / "godot-project"), "res://_assetstore_probe.tscn", "--", *FORMS[form], "--phase", name],
                           env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300)
    finally:
        (LOCK / "owner").unlink(missing_ok=True)
        LOCK.rmdir()
    lines = [x for x in r.stdout.splitlines() if "ASTORE FAIL" in x or "checks," in x or "SCRIPT ERROR" in x]
    print(form, name, "exit", r.returncode, *lines, sep="\n  " if len(lines) > 1 else " ", flush=True)
    return r.returncode == 0


def main():
    copy, base, good = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), True
    for form in sys.argv[3:]:
        root = base / form
        user = root / "a/Godot/app_userdata/Cartalith gate"  # the name `make_copy.sh` gives the copy
        def wipe():
            shutil.rmtree(root, ignore_errors=True)
            (root / "a").mkdir(parents=True)
            (root / "l").mkdir()
        wipe()
        good &= phase(copy, root, form, "mkzip")
        shutil.rmtree(user / "asset_library")
        good &= phase(copy, root, form, "migrate")
        wipe()
        good &= phase(copy, root, form, "import")
        (user / "asset_library/index.json.tmp").write_text("{")
        good &= phase(copy, root, form, "restart")
        picture = sorted((user / "asset_library/img").glob("*.png"))[0]
        picture.write_bytes(picture.read_bytes()[:40])
        good &= phase(copy, root, form, "corrupt")
    sys.exit(not good)


main()
