"""Exact-literal mutants in the SCRATCH shell copy (never the worktree); restore in finally; KILLED when the named check prints FAIL."""
import os, re, subprocess, sys
R = "C:/cw/cardfix_scratch/godot-project/shell/"
W = "label_manager_window.gd"; D = "dcc_widgets.gd"
M = [
 ("card never fitted", D, "\t\t_fit_card_height(dlg)\n", "\t\tpass\n", "jr", "desktop", "C9 the discard card"),
 ("card never fitted (tablet)", D, "\t\t_fit_card_height(dlg)\n", "\t\tpass\n", "jr", "tablet", "C9 the discard card"),
 ("bulk bar back at one row", W, "_bulk.get_parent().visible = n > (1 if _phone else 0)", "_bulk.get_parent().visible = n > 0", "lm", "phone", "P5 with a row"),
 ("filters strip back to 220", W, "const PHONE_FILTERS_H := 140.0", "const PHONE_FILTERS_H := 220.0", "lm", "phone", "P5 with a row"),
 ("bulk bar never shows on phone", W, "_bulk.get_parent().visible = n > (1 if _phone else 0)", "_bulk.get_parent().visible = n > 99", "lm", "phone", "T8 a real click"),
 ("press on the box reaches the row", W, "if box != null and box.is_visible_in_tree() and Rect2(", "if false and box != null and Rect2(", "lm", "phone", "T8 a real click"),
]
only = sys.argv[1:]
for name, f, old, new, which, form, check in M:
    if only and name not in only: continue
    p = R + f; raw = open(p, "rb").read(); crlf = b"\r\n" in raw
    o = old.replace("\n", "\r\n") if crlf else old; n = new.replace("\n", "\r\n") if crlf else new
    if raw.count(o.encode()) != 1:
        print("NOT_ONCE", name, raw.count(o.encode()), flush=True); continue
    try:
        open(p, "wb").write(raw.replace(o.encode(), n.encode()))
        env = dict(os.environ, NOSYNC="1", LM36_LEGS="touch,tick" if which == "lm" else "")
        log = f"C:/cw/cardfix_out/mut_{name.replace(' ', '_')}.log"
        with open(log, "w") as fh:
            subprocess.run([sys.executable, "-I", "run.py", which, form, "C:/cw/cardfix_out/mut_shots"], cwd="C:/cw/cardfix_tools", env=env, stdout=fh, stderr=subprocess.STDOUT)
        txt = open(log, encoding="utf-8", errors="replace").read()
        if "Parse Error" in txt or "Failed to load script" in txt: v = "BUILD_ERROR"
        elif re.search(r"^FAIL\s+" + re.escape(check), txt, re.M): v = "KILLED"
        elif re.search(r"^ok\s+" + re.escape(check), txt, re.M): v = "SURVIVED"
        else: v = "NOT_RUN"
        print(v, name, "|", [l for l in txt.splitlines() if l.startswith("FAIL")][:2], flush=True)
    finally:
        open(p, "wb").write(raw)
