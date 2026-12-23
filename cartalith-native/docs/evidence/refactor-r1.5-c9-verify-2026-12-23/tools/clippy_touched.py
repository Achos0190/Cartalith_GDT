"""C-9 verifier, clippy on the touched files: runs `cargo clippy -p cartalith-terrain -p cartalith-engine --all-targets` (json) and keeps what falls on a line the branch added
(`git diff 212c0a06c..r1.5-c9` hunks) in the files it touched; also counts every warning of those files.   clippy_touched.py <workspace> <out file>"""
import json, re, subprocess, sys
W = sys.argv[1]
d = subprocess.run(['git', 'diff', '-U0', '212c0a06c', 'r1.5-c9', '--', 'crates/cartalith-terrain/src', 'crates/cartalith-engine/src', 'crates/cartalith-engine/tests'], cwd=W, capture_output=True, text=True, encoding='utf-8').stdout
added, cur = {}, None
for l in d.splitlines():
    if l.startswith('+++ b/'): cur = l[6:].replace('cartalith-native/', ''); added.setdefault(cur, [])
    m = re.match(r'@@ -\S+ \+(\d+)(?:,(\d+))? @@', l)
    if m and cur: s, n = int(m[1]), int(m[2] or 1); added[cur].append((s, s + n - 1))
r = subprocess.run(['cargo', 'clippy', '-j', '3', '-p', 'cartalith-terrain', '-p', 'cartalith-engine', '--all-targets', '--message-format', 'json'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
whole, mine, seen = 0, [], set()
for l in r.stdout.splitlines():
    try: m = json.loads(l)
    except Exception: continue
    if m.get('reason') != 'compiler-message' or m['message']['level'] not in ('warning', 'error'): continue
    for sp in m['message']['spans']:
        f = sp['file_name'].replace('\\', '/')
        if not sp['is_primary'] or f not in added: continue
        key = (f, sp['line_start'], m['message']['message'])
        if key in seen: continue
        seen.add(key); whole += 1
        if any(a <= sp['line_start'] <= b for a, b in added[f]): mine.append(key)
open(sys.argv[2], 'w').write(f'files touched: {sorted(added)}\nwarnings or errors in those files: {whole}\non a line the branch added: {len(mine)}\n' + '\n'.join(map(str, mine)) + '\nexit ' + str(r.returncode) + '\n')
print(open(sys.argv[2]).read()[:3000])
