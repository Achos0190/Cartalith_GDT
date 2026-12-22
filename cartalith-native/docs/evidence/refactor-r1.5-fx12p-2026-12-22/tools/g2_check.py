"""Does the stale slot still change the map a new world gets? (`refactor-r1.5-fx12-probes-2026-12-21/tools/g2.py`'s experiment, on the
fixed status bar.) The slot is forced shown, then hidden, across the generate in a PROJECT COPY's `_factionhub_probe.gd`, with the poll
stopped; `map=` at `after_generate` must be equal, form by form.
  python -I g2_check.py --proj COPY --out-root DIR --scratch DIR        exit 0 = equal on both forms"""
import pathlib, re, subprocess, sys

a = sys.argv[1:]
arg = lambda k: a[a.index(k) + 1]
p = pathlib.Path(arg("--proj")) / "_factionhub_probe.gd"
raw = p.read_bytes()
s = raw.decode("utf-8").replace("\r\n", "\n")
old = '\t_bridge.generate({\n\t\t"seed": 71123,'
info = '\tprint("FACTIONHUB info SHOT %s arriving'
assert s.count(old) == 1 and s.count(info) == 1
got = {}
try:
    for name, text, vis in (("shown", "stale: forced", "true"), ("hidden", "", "false")):
        force = f'\t_app._stale_timer.stop()\n\t_app.set_status("stale", "{text}", "stale")\n\t_app._stale_recompute.visible = {vis}\n\tawait _frames(6)\n\tprint("G2 slot at generate: visible=", _app._stale_recompute.is_visible_in_tree(), " bar=", _app.status_row.get_parent().get_parent().size.y, " area=", _app.viewport.size)\n'
        p.write_bytes(s.replace(old, force + old).encode("utf-8"))
        for form in ("desktop", "tablet"):
            subprocess.run([sys.executable, "-I", str(pathlib.Path(__file__).with_name("run_fx12p.py")), f"factionhub:{form}", "--proj", arg("--proj"),
                            "--out-root", arg("--out-root"), "--scratch", arg("--scratch"), "--tag", "g2_" + name])
            log = (pathlib.Path(arg("--out-root")) / "logs" / f"factionhub_{form}_g2_{name}.log").read_text(encoding="utf-8", errors="replace")
            m = re.search(r"SHOT \S*after_generate .*?map=(.*)", log)
            g = re.search(r"G2 slot.*", log)
            r = re.findall(r"FACTIONHUB RESULT.*", log)
            got[form, name] = m and m.group(1)
            print(form, name, "| map", m and m.group(1), "|", g and g.group(0), "|", r[-1:], flush=True)
finally:
    p.write_bytes(raw)
ok = all(got[f, "shown"] and got[f, "shown"] == got[f, "hidden"] for f in ("desktop", "tablet"))
print("G2 CHECK", "PASS" if ok else "FAIL")
sys.exit(0 if ok else 1)
