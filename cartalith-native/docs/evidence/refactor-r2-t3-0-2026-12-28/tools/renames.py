"""T3-0, the callers' commit: the Rust code of <parent> and <commit> is equal token for token once the two file names and human_bytes's path
are read the same. Prints what else differs, the `use` lines of the files whose imports changed included. usage: renames.py <parent> <commit>"""
import re, subprocess, sys
def git(*a): return subprocess.run(['git', *a], capture_output=True, check=True, cwd='C:/cw/fx08c').stdout.decode('utf-8')
def norm(s):
    # line comments go (a string holding `//` keeps its line whole: it is equal or it is printed)
    ls = [l if '"' in l else re.sub(r'//.*', '', l) for l in s.replace('\r\n', '\n').split('\n')]
    s = '\n'.join(ls)
    s = s.replace('river_stroke_core', 'river_stroke').replace('export_raster_core', 'export_raster')
    s = re.sub(r'(crate::)?(bake_bridge|export_raster)::human_bytes\(', 'human_bytes(', s)
    return re.findall(r'"(?:\\.|[^"\\])*"|\w+|[^\w\s]', s)
import difflib
a, b = sys.argv[1:3]
n = 0
for f in git('diff', '--name-only', a, b).split():
    if not f.endswith('.rs') or f.endswith('layering.rs'): continue
    n += 1
    x, y = norm(git('show', f'{a}:{f}')), norm(git('show', f'{b}:{f}'))
    if x == y: continue
    for t, i, j, k, l in difflib.SequenceMatcher(None, x, y, autojunk=False).get_opcodes():
        if t != 'equal': print(f'{f}: `{" ".join(x[max(0,i-4):j+2])}` => `{" ".join(y[max(0,k-4):l+2])}`')
print(n, 'Rust files read (layering.rs left out)')
for f in git('diff', '--name-only', a, b).split():
    if f.endswith(('.gd', '.gdshader')):
        lines = [l[1:].strip() for l in git('diff', '-U0', a, b, '--', f).splitlines() if re.match(r'[-+](?![-+] ?[ab]?/?)', l)]
        code = [l for l in lines if not l.startswith(('#', '//'))]
        print(f'{f}: {len(lines) // 2} comment lines renamed, {len(code)} lines of code changed', *code)
