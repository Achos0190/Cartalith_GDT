"""Which reference world reaches which stage, read off `stage_reference.txt` (argv[1]): for each stage, the worlds where it
ran and changed what it writes. A stage that rewrites the height field is compared with the line before it that prints
`field`; one that makes a new product counts where the product is not `none` or empty. Prints a Markdown table."""
import collections, sys
EMPTY = {'none', 'a2da50b5cf7b9717', 'a8c7f832281a39c5', '0'}   # absent, the text "None", an empty grid, a zero count
worlds, cur = collections.OrderedDict(), None
for l in open(sys.argv[1], encoding='utf-8'):
    l = l.rstrip('\n')
    if l.startswith('== '): cur = worlds.setdefault(l[3:], [])
    elif l.startswith('STAGE_TRACE|'):
        f, s, *kv = l.split('|')[1:]
        cur.append((f, s, dict(x.split('=', 1) for x in kv)))
reach, order = collections.defaultdict(list), []
for w, lines in worlds.items():
    last = {}
    for f, s, kv in lines:
        if (f, s) not in order: order.append((f, s))
        moved = [k for k, v in kv.items() if k != 'ran' and v not in EMPTY and last.get(k) != v]
        # inside the substrate and for one-off products `last` has no entry, so any present value counts
        if moved: reach[(f, s)].append(w)
        for k, v in kv.items(): last[k] = v
n = len(worlds)
print(f'| Stage | Worlds that reach it (of {n}) |\n|---|---|')
for f, s in order:
    r = reach[(f, s)]
    print(f'| {s} | ' + ('all' if len(r) == n else ', '.join(r) or '**none**') + ' |')
