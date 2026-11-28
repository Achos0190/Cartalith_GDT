"""Named literal mutants for the 2026-11-28 vault rows (OUTSTANDING_WORK.md "Vault and save format").

Each mutant is an exact-literal replace (occurs exactly once, BUILD_ERROR separate from SURVIVED) applied to the
SCRATCH copies of the shell files, never the worktree; the file is restored from the worktree in `finally`.
Probe verdicts: RED = the named check went red (the mutant is caught), SURVIVED = the probe stayed green.

  python -I mutants.py GODOT_EXE WORKTREE_NATIVE DLL [only_name ...]

Needs: C:/cw/vlt_scratch (a full copy of godot-project, imported; headless probes) and C:/cw/vlt_drive (the drive
launcher's scratch root). Windowed drives hold C:/cw/.win_lock via fennara_drive.py.
"""
import pathlib, shutil, subprocess, sys, os

GODOT, NATIVE, DLL = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
ONLY = set(sys.argv[4:])
SCR = pathlib.Path("C:/cw/vlt_scratch/godot-project")
DRV = pathlib.Path("C:/cw/vlt_drive/godot-project")
SRC = NATIVE / "godot-project"
ENV = dict(os.environ, APPDATA="C:/cw/vlt_scratch/appdata", LOCALAPPDATA="C:/cw/vlt_scratch/appdata")

# name: (file, [(old, new)], probe)   probe = "write" (headless _vesafwrite_probe), "refusal:desktop", "focus:desktop"
MUTANTS = {
    "refusal_not_drawn": ("shell/vault_window.gd", [("\n\t_build_refusal()", "\n\tpass")], "refusal"),
    "address_leak": ("shell/vault_saf_connect.gd", [
        ('text = rx.sub(text, "the folder", true)', "pass"),
        ('text = text.replace(String(addr), "the folder")', "pass")], "refusal"),
    "status_line_quotes_error": ("shell/vault_window.gd", [(
        'app.set_status("hint", "Vault: could not connect. The reason is in the vault window.", "accent")\n	else:\n		if r.has("warning"):',
        'app.set_status("hint", "Vault: %s" % String(r.get("error", "")), "accent")\n	else:\n		if r.has("warning"):')], "refusal"),
    "write_in_place_only": ("shell/vault_saf_handler.gd", [(
        'if not bool(tmp.get("ok", false)):\n		return _write_verified(id, text, rel)', 'if true:\n		return _write_verified(id, text, rel)')], "write"),
    "readonly_not_checked": ("shell/vault_saf_handler.gd", [(
        'return _read_only_refusal() if _is_read_only() else _op_write(', 'return _op_write(')], "write"),
    "swap_not_undone": ("shell/vault_saf_handler.gd", [(
        'var back: Dictionary = driver.rename(String(bak.get("id", id)), name)   ## put the original back', 'var back: Dictionary = {"ok": true}')], "write"),
    "stale_temp_kept": ("shell/vault_saf_handler.gd", [(
        'driver.delete(String(stale["id"]))   ## a temp left', 'pass   ## a temp left')], "write"),
    "missing_flag_dropped": ("shell/vault_saf_handler.gd", [('		gone["missing"] = true   ## the Rust provider', '		pass   ## the Rust provider')], "write"),
    "friendly_name_off": ("shell/vault_saf_connect.gd", [('	if not s.begins_with("content://"):\n		return s', '	if true:\n		return s')], "refusal"),
    "focus_hook_removed": ("shell/app.gd", [("vault_window.check_outside_change()", "pass")], "focus"),
    "focus_dirty_reloads": ("shell/vault_window.gd", [(
        '	if not _is_dirty():\n		_take_theirs()\n		_editor.set_status("updated', '	if true:\n		_take_theirs()\n		_editor.set_status("updated')], "focus"),
}


def run(probe):
    if probe == "write":
        r = subprocess.run([GODOT, "--headless", "--path", str(SCR), "--script", "res://_vesafwrite_probe.gd"], capture_output=True, text=True, timeout=300, env=ENV, errors="replace")
        out = r.stdout + r.stderr
        return ("Parse Error" in out or "Failed to load" in out), r.returncode, out
    script = {"refusal": "res://tools/vault_refusal_drive.gd", "focus": "res://tools/vault_focus_drive.gd"}[probe]
    r = subprocess.run([sys.executable, "-I", str(NATIVE / "tools/fennara_drive.py"), GODOT, "--shell", "desktop", script,
                        "--dll", DLL, "--out", "C:/cw/vlt_out/" + probe, "--root", "C:/cw/vlt_drive"], capture_output=True, text=True, timeout=600, errors="replace")
    out = r.stdout + r.stderr
    return ("Parse Error" in out or "Failed to load" in out), r.returncode, out


for name, (rel, edits, probe) in MUTANTS.items():
    if ONLY and name not in ONLY:
        continue
    roots = [SCR] if probe == "write" else [DRV]
    orig = (SRC / rel).read_text(encoding="utf-8")
    text = orig
    ok = True
    for old, new in edits:
        if text.count(old) != 1:
            print(f"{name}: BUILD_ERROR (literal occurs {text.count(old)}x): {old[:60]!r}"); ok = False; break
        text = text.replace(old, new)
    if not ok:
        continue
    try:
        for r in roots:
            (r / rel).write_text(text, encoding="utf-8")
        broken, code, out = run(probe)
        fails = [l.strip() for l in out.splitlines() if "FAIL" in l]
        if broken:
            print(f"{name}: BUILD_ERROR (script did not parse)")
        elif code != 0 or fails:
            print(f"{name}: RED (exit {code}) first: {fails[0][:150] if fails else '(no FAIL line)'}")
        else:
            print(f"{name}: SURVIVED")
    finally:
        for r in roots:
            shutil.copy(SRC / rel, r / rel)
