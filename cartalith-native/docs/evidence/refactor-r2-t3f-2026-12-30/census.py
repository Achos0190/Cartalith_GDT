"""Which test names run in more than one program, and where the 124 of the consolidation of 2026-12-28 run now.

    python -I census.py <names.txt> <out.tsv>

<names.txt> is what `tools/rr_gates.py <out> names` writes (`cargo test --workspace -- --list`, one `Running` line a
program). The names of 2026-12-28 are read from `refactor-r1.5-test-consolidation-2026-12-28/tests_final.tsv.gz`.
A name is "in two programs" as `dups.py` counts it: the same crate and the same full test path. <out.tsv> gets one
row for each name doubled then or now. Exit 1 if a name doubled then no longer runs anywhere.

It must never match by the last part of a path: two tests of one function name in two files are two tests.
"""
import collections
import gzip
import pathlib
import re
import sys

OLD = pathlib.Path(__file__).resolve().parents[1] / "refactor-r1.5-test-consolidation-2026-12-28/tests_final.tsv.gz"


def now_tests(path):
    """{test path: [crate__program, ...]} from a names list; doctests are left out, as `dups.py` never saw them."""
    found, prog, crate = collections.defaultdict(list), None, None
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        m = re.match(r"Running (unittests )?\S+ \((\S+?)-[0-9a-f]{16}(?:\.exe)?\)", line)
        if m:
            if m.group(1):  # cargo lists a crate's unit tests first, then its integration programs
                crate = m.group(2).replace("_", "-")
            prog = f"{crate}__{'lib' if m.group(1) else m.group(2)}"
        elif line.startswith("Doc-tests"):
            prog = None
        elif line.endswith(": test") and prog:
            found[line[:-6]].append(prog)
    return found


def old_tests():
    """The same map from the consolidation's last run; its program names say `lib_cartalith_x` for a library."""
    found = collections.defaultdict(list)
    with gzip.open(OLD, "rt", encoding="utf-8") as f:
        for line in f:
            prog, test = line.split("\t")[:2]
            found[test].append(re.sub(r"__lib_.*", "__lib", prog))
    return found


def doubled(tests):
    """The test paths that stand in two programs of one crate."""
    return {t for t, v in tests.items() if any(n > 1 for n in collections.Counter(p.split("__")[0] for p in v).values())}


old, now = old_tests(), now_tests(sys.argv[1])
rows = [(t, " ".join(old.get(t, [])), " ".join(now.get(t, []))) for t in sorted(doubled(old) | doubled(now))]
with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as f:
    f.write("test\tprograms 2026-12-28\tprograms now\n" + "".join("\t".join(r) + "\n" for r in rows))
lost = [r[0] for r in rows if not r[2]]
print(f"listed now {sum(map(len, now.values()))}; in two programs: {len(doubled(old))} then, {len(doubled(now))} now; "
      f"doubled then, running once now: {sum(1 for t in doubled(old) if len(now.get(t, [])) == 1)}; lost: {len(lost)}")
for key, n in sorted(collections.Counter((t.split("::")[0], p) for t, _, p in rows).items()):
    print(f"  {n:3}  {key[0]:18} {key[1]}")
sys.exit(1 if lost else 0)
