"""Literal mutants of shell/new_world_dialog.gd in the scratch copy; each must turn its case red. Source restored in finally."""
import pathlib, subprocess, sys
S = pathlib.Path("C:/cw/fx08c_s"); f = S / "godot-project/shell/new_world_dialog.gd"; src = f.read_bytes().decode("utf-8")
MUTS = [("never_stack", "_set_stacked(stacked)", "_set_stacked(false)", "tab200s", "1180x720", ["--ui", "2", "--force-touch"]),
    ("no_refit", "\t\tcol.size.x = room", "\t\tpass", "ph100", "393x852", ["--force-touch"]),
    ("seed_label_phone_only", "\tif DccTheme.is_touch():\r\n\t\tvar seed_label", "\tif _phone:\r\n\t\tvar seed_label", "port200", "800x1280", ["--ui", "2", "--force-touch"])]
try:
    for name, old, new, case, res, extra in MUTS:
        if "\r\n" not in src: old, new = old.replace("\r\n", "\n"), new.replace("\r\n", "\n")
        assert src.count(old) == 1, (name, src.count(old))
        f.write_bytes(src.replace(old, new).encode("utf-8"))
        r = subprocess.run([sys.executable, "-I", str(S / "run.py"), "mut_" + name, "res://_nwlook_probe.tscn", res, "--", "--wleg", "fit"] + extra, capture_output=True, text=True)
        log = (S / "logs" / ("mut_" + name + ".log")).read_text("utf-8", "replace")
        print(name, case, "RED" if "RESULT FAIL" in log else ("GREEN (survived)" if "RESULT PASS" in log else "NO RESULT"), [l[:220] for l in log.splitlines() if l.startswith("FIT")][:1])
finally:
    f.write_bytes(src.encode("utf-8"))
