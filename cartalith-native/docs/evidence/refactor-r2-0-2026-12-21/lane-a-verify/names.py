"""Compare `cargo test --workspace -- --list` names against R0's 1b_test_names_by_binary.tsv by (binary without hash, name).
Usage: python -I names.py <list_raw.txt> <r0 tsv> <out tsv>. Prints counts, removed and added."""
import re, sys

def strip(b):
    return re.sub(r'-[0-9a-f]{16}(\.exe)?', '', b)

raw, r0, out = sys.argv[1:4]
cur, rows = None, []
for line in open(raw, encoding='utf-8', errors='replace'):
    line = line.rstrip('\r\n')
    m = re.match(r'\s*Running (.+) \((.+)\)$', line)
    if m:
        cur = f"{m.group(1)} [{m.group(2).replace('/', chr(92)).split(chr(92))[-1]}]"
        continue
    m = re.match(r'\s*Doc-tests (\S+)', line)
    if m:
        cur = f"Doc-tests {m.group(1)}"
        continue
    m = re.match(r'(.+): test$', line)
    if m and cur:
        rows.append((cur, m.group(1)))
with open(out, 'w', newline='\n') as f:
    f.write('binary\ttest\n')
    for b, t in rows:
        f.write(f'{b}\t{t}\n')
now = {(strip(b), t) for b, t in rows}
base = set()
for line in list(open(r0, encoding='utf-8'))[1:]:
    b, t = line.rstrip('\r\n').split('\t')
    base.add((strip(b), t))
print('names now', len(now), 'r0', len(base))
print('removed', sorted(base - now))
print('added', sorted(now - base))
