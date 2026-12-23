"""Clippy of base and branch, compared per file by lint and text without line numbers. clip.py <base json> <branch json> <files changed, one per line>"""
import collections, json, sys
def load(f):
    c, at = collections.Counter(), collections.defaultdict(set); seen = set()
    for l in open(f, encoding='utf-8'):
        if not l.startswith('{'): continue
        m = json.loads(l)
        if m.get('reason') != 'compiler-message' or not m['message']['spans']: continue
        g = m['message']; s = next((x for x in g['spans'] if x['is_primary']), g['spans'][0]); k = (s['file_name'].replace('\\', '/'), (g['code'] or {}).get('code'), g['message'])
        if (k, s['line_start'], s['column_start']) in seen: continue
        seen.add((k, s['line_start'], s['column_start'])); c[k] += 1; at[k].add(s['line_start'])
    return c, at
(a, _), (b, at) = load(sys.argv[1]), load(sys.argv[2]); files = {l.strip().removeprefix('cartalith-native/') for l in open(sys.argv[3])}
t = lambda c: sum(n for k, n in c.items() if k[0] in files)
print('messages in the touched files: base', t(a), 'branch', t(b), '| all files: base', sum(a.values()), 'branch', sum(b.values()))
for k in sorted(set(a) | set(b), key=str):
    if a[k] != b[k]: print(a[k], '->', b[k], k, sorted(at[k])[:8])
