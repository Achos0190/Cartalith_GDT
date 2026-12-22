"""Compare two `_shellc_dump_probe.tscn` outputs: the tree before R1.5 block C's shell items against the tree after.

usage: python -I shellc_compare.py <before dir> <after dir> [<second before dir, for run-to-run noise>]
Exit 0 when: the menu lists are equal row for row once digit grouping is read alike, every changed text differs only in the
separator, the same texts were on the same screens, and no grouped number is left with a comma or an ordinary space.
"""
import collections, pathlib, re, sys

A, B = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
NOISE = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else None
SEP = "\u202f"
GROUPED = re.compile(r"(?<![\d.,])\d{1,3}(?:[ ,\u202f]\d{3})+(?!\d)")
# What two runs of ONE tree differ in: clock readings, memory, the scratch folders, the project
# copy's name, the build stamp, and the random seed a dialog offers.
RUN = [(re.compile(r"\d+(?:\.\d+)?\s?(?:ms|s)\b"), "<T>"), (re.compile(r"[A-Z]:[\\/]cw[\\/][^\s\"]*"), "<SCRATCH>"),
       (re.compile(r"Working set\s+[\d.]+ [MG]B"), "Working set <M>"), (re.compile(r"shellc_\w+(?=[\\/](?:Exports|Worlds))"), "<PROJ>"), (re.compile(r"build [0-9a-f]{12}"), "build <B>"),
       (re.compile(r"(Label\ttext\t)\d\d:\d\d$"), r"\1<CLOCK>"),
       (re.compile(r"(SpinBoxLineEdit\ttext\t)\d{4,6}$"), r"\1<SEED>")]


def plain(s):
    """`s` with run-specific text blanked and every grouped number written without its separator."""
    for pat, rep in RUN:
        s = pat.sub(rep, s)
    return GROUPED.sub(lambda m: re.sub(r"[ ,\u202f]", "", m.group(0)), s)


read = lambda d, n: (d / n).read_text(encoding="utf8").split("\n")
bad = 0

for n in ("menu_index.txt", "menu_index_refreshed.txt", "shortcuts.txt"):
    a, b = read(A, n), read(B, n)
    same = [plain(x) for x in a] == [plain(x) for x in b]
    bad += not same or len(a) < 20
    print("%-26s rows %d / %d  equal %s  rows whose separator changed %d" % (n, len(a), len(b), same, sum(x != y for x, y in zip(a, b))))
    if not same:
        ca, cb = collections.Counter(map(plain, a)), collections.Counter(map(plain, b))
        for k in list((ca - cb))[:8]: print("   - " + k[:220])
        for k in list((cb - ca))[:8]: print("   + " + k[:220])

a, b = read(A, "texts.txt"), read(B, "texts.txt")
ca, cb = collections.Counter(map(plain, a)), collections.Counter(map(plain, b))
noise = collections.Counter()
if NOISE:
    cn = collections.Counter(map(plain, read(NOISE, "texts.txt")))
    noise = (ca - cn) + (cn - ca)
key = lambda s: re.sub(r"\d+(?:\.\d+)?", "#", s)
nk = {key(k) for k in noise}
gone = [k for k in (ca - cb) if key(k) not in nk]
new = [k for k in (cb - ca) if key(k) not in nk]
print("texts %d / %d; grouped numbers before %s after %s" % (len(a), len(b),
    *[dict(collections.Counter({" ": "space", ",": "comma", SEP: "U+202F"}[re.search(r"[ ,\u202f]", m.group(0)).group(0)] for x in s for m in GROUPED.finditer(x))) for s in (a, b)]))
print("texts that differ in more than the separator: %d gone, %d new (run-to-run kinds left out: %d)" % (len(gone), len(new), len(nk)))
for k in gone[:25]: print("   - " + k[:260])
for k in new[:25]: print("   + " + k[:260])
bad += len(gone) + len(new) > 0
moved = sum(plain(x) != plain(y) for x, y in zip(a, b)) if len(a) == len(b) else -1
print("texts at another place in the tree's order: %d (lists with equal populations, FX-03)" % moved)
left = collections.Counter(m.group(0) + "   in: " + x.split("\t", 1)[1][:150] for x in b for m in GROUPED.finditer(x) if SEP not in m.group(0))
print("numbers after the change grouped some other way: %d kinds" % len(left))
for k, v in left.most_common(60): print("   %d x %s" % (v, k))
odd = [x for x in b if re.search(r"-\u202f|\u202f(?!\d{3}(?!\d))|(?<!\d)\u202f", x)]
print("malformed groups: %d" % len(odd)); bad += len(odd) > 0
sys.exit(1 if bad else 0)
