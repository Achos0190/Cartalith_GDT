"""check_names.py LOG DIR: read each Chronos document's front matter with PyYAML and compare `world` to the stored name."""
import json, sys, pathlib, yaml
log, d = sys.argv[1], pathlib.Path(sys.argv[2])
bad = 0
for line in open(log, encoding="utf-8"):
    if not line.startswith("NAME "):
        continue
    r = json.loads(line[5:])
    if not r["ok"]:
        print("refused %-12s kept-old=%s" % (r["key"], r["unchanged"]))
        continue
    text = (d / (r["key"] + ".md")).read_text("utf-8")
    fm = text.split("\n---\n", 1)[0].removeprefix("---\n")
    try:
        got = yaml.safe_load(fm).get("world")
    except Exception as e:
        got = "PARSE ERROR " + str(e).split("\n")[0]
    ok = got == r["got"] and r.get("reopened") and "cartalith: generated-timeline" in fm
    bad += not ok
    print("%-4s %-12s stored=%a yaml=%a reopened=%s" % ("ok" if ok else "BAD", r["key"], r["got"], got if got != r["got"] else "=", r.get("reopened")))
print("bad", bad)
