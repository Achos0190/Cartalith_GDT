"""Diff test names of a `cargo test --workspace -- --list` raw log against R0's 1b_test_names_by_binary.tsv, keyed by
(binary stem without hash, test name). Output is ASCII-safe."""
import re, sys
def key_tsv(b):
    m = re.search(r"\[([A-Za-z0-9_]+)-[0-9a-f]{16}\.exe\]", b)
    return m.group(1) if m else b.replace("doctests ", "doc:")
base = set()
for l in open(sys.argv[1], encoding="utf-8").read().replace("\r", "").splitlines()[1:]:
    b, t = l.split("\t", 1); base.add((key_tsv(b), t))
cur = set(); binary = None
for l in open(sys.argv[2], encoding="utf-8", errors="replace").read().replace("\r", "").splitlines():
    m = re.search(r"Running .*deps[\\/]([A-Za-z0-9_]+)-[0-9a-f]{16}\.exe", l)
    if m: binary = m.group(1); continue
    m = re.match(r"\s*Doc-tests (\S+)", l)
    if m: binary = "doc:" + m.group(1); continue
    m = re.match(r"(.*): (test|bench)$", l)
    if m and binary: cur.add((binary, m.group(1)))
gone = sorted(base - cur); added = sorted(cur - base)
print(f"base {len(base)} now {len(cur)} added {len(added)} gone {len(gone)}")
for x in added: print("ADDED", ascii(x))
for x in gone[:40]: print("GONE", ascii(x))
