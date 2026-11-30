"""IA-6 bar (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 8): user-visible strings in shell/ naming an old path.

    python -I tools/ia6_string_scan.py shell        (from godot-project/)     python -I tools/ia6_string_scan.py --self-test

Comment lines and trailing `##` comments are skipped; every double-quoted literal left on a code line is matched
against the T table's "Today" column (6.7) plus P-12's old names ("Point of interest", "POI", "Find on map"). The
search aliases that keep an old title findable are the one allowed carrier (`ALLOW`). "World ▸ Generate world" is
allowed: it is the short tablet bar's real row. Prints each hit and `HITS n`; exit 1 on any hit. A string built
from pieces across lines can hide from it, so it is a floor, not a proof.
"""
import re, sys, pathlib

PATS = [r"Point of interest", r"[Pp]oints? of interest", r"\bPOIs?\b", r"Find on map", r"File ▸ Import asset pack",
        r"Assets ▸ Import pack", r"Data ▸", r"Data >", r"Render ▸ Display", r"World ▸ Generate(?! world)", r"⇧L\)"]
STR = re.compile(r'"(?:[^"\\\n]|\\.)*"')
# Literals that are allowed to carry an old name: search aliases (their whole point) and internal keys.
ALLOW = re.compile(r'"title": "(Find on map|Point of interest|POI)"')


def scan_text(name, text, out):
    hits = 0
    for n, line in enumerate(text.splitlines(), 1):
        s = line.strip()
        if s.startswith("#") or ALLOW.search(line):
            continue
        code = re.sub(r"\s##.*$", "", line)  # a trailing doc comment is not user-visible
        for lit in STR.findall(code):
            for p in PATS:
                if re.search(p, lit):
                    hits += 1
                    out.append(f"{name}:{n}: [{p}] {lit[:170]}")
    return hits


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1] == "--self-test":
        o = []
        assert scan_text("t", 'x = "see Data ▸ Markdown vault"\n## "Data ▸ x"\n', o) == 1, o
        print("SELF-TEST PASS")
        sys.exit(0)
    root = pathlib.Path(sys.argv[1])
    out, hits = [], 0
    for f in sorted(root.rglob("*.gd")):
        hits += scan_text(str(f.relative_to(root)), f.read_text(encoding="utf-8"), out)
    print("\n".join(out))
    print("HITS", hits)
    sys.exit(1 if hits else 0)
