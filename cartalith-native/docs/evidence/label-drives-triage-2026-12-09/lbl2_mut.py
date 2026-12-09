"""Exact-literal mutants for the 2026-12-09 label-drive triage. Restores in `finally`."""
import pathlib, subprocess, sys
T = pathlib.Path("C:/cw/wt_lbl2/cartalith-native/godot-project/tools")
M = {
  "M1_no_scratch_dir": (T / "drive_ctx.gd", "\t\t\t(d as DccBrowseDialog).navigate(OS.get_user_data_dir())\n\t\t\tn += 1\n", "\t\t\tpass\n",
                        ["--fresh", "tablet", "stale_cue_drive.gd", "m1", "STALE_SHOTS=C:/cw/lbl2_out/m1_s"]),
  "M2_undrawn_rows_back": (T / "labels_touch_drive.gd", ' or _ov._label_hidden(lb) or lb.has(_ov.LIVE_LINE_KEY)', ' or lb.has(_ov.LIVE_LINE_KEY)',
                        ["tablet", "labels_touch_drive.gd", "m2", "LBL_SHOTS=C:/cw/lbl2_out/m2_s"]),
}
for name in sys.argv[1:]:
    f, a, b, args = M[name]
    src = f.read_text(encoding="utf-8")
    assert src.count(a) == 1, name
    try:
        f.write_text(src.replace(a, b), encoding="utf-8", newline="\n")
        subprocess.run(["C:/Program Files/Git/usr/bin/bash.exe", "C:/cw/lbl2_run.sh", *args])
    finally:
        f.write_text(src, encoding="utf-8", newline="\n")
    log = pathlib.Path(f"C:/cw/lbl2_out/{args[3] if args[0] == '--fresh' else args[2]}.log").read_text(encoding="utf-8", errors="replace")
    fails = [l for l in log.splitlines() if l.startswith("FAIL") or "SCRIPT ERROR" in l or l.startswith("exit")]
    print(name, "KILLED" if any(l.startswith("FAIL") for l in fails) else "SURVIVED", *fails, sep="\n  ")
