"""GT-switch for a step that adds one switch key: the dump with that key's lines taken out must hash to lane A's record, and the
lines taken out are printed.
  switch_key.py <switch_dump log> <lane A's final_gt_switch.sha256> <key>"""
import hashlib, re, sys
log, want, key = open(sys.argv[1], encoding='utf-8', errors='replace').read(), open(sys.argv[2]).read().split(), sys.argv[3]
bad = 0
for tag in 'AENK':
    v = re.findall(rf'DUMP{tag}\|(.*)', log); v = [x.rstrip('\r') for x in v]; own = [x for x in v if key in x]
    h = hashlib.sha256(('\n'.join(x for x in v if key not in x) + '\n').encode()).hexdigest(); ok = h in want; bad += not ok
    print(f'DUMP{tag}: {len(v)} lines, {len(own)} of {key} {own}; the rest {h[:10]} {"equal to lane A" if ok else "NOT EQUAL"}')
sys.exit(bad > 0)
