"""Turns move_check's "NOT LISTED" lines into list lines, each with the reason of the first rule that matches; refuses a line no rule matches."""
import sys, re, subprocess, os, pathlib
n, rules_file, head = sys.argv[1], sys.argv[2], sys.argv[3]
rules = [l.split('\t') for l in open(rules_file, encoding='utf-8').read().splitlines() if l and l[0] != '#']
run = pathlib.Path(os.environ['RUN']); out = run / f'move-{n}.list'
maps = [f'{p}  # {r}' for p, r in rules if p.startswith('map ')]
rules = [(p, r) for p, r in rules if not p.startswith('map ')]
os.chdir(os.environ['TREE'] + '/cartalith-native/tools/move_check'); env = {k: v for k, v in os.environ.items() if k != 'CARGO_TARGET_DIR'}
def check():
    r = subprocess.run(['cargo', 'run', '-q', '--', 'commits', sys.argv[4], sys.argv[5], '--list', str(out)], capture_output=True, text=True, encoding='utf-8', env=env); return r.stdout + r.stderr
out.write_bytes((f'# {head}\n' + '\n'.join(maps) + '\n').encode())
o = check(); need = [l[len('NOT LISTED'):].strip() for l in o.splitlines() if l.startswith('NOT LISTED')]; bad = []; got = []
for e in sorted(need):
    why = next((r for p, r in rules if re.search(p, e)), None)
    (got.append(f'{e}  # {why}') if why else bad.append(e))
out.write_bytes((f'# {head}\n' + '\n'.join(maps + got) + '\n').encode())
print(len(got), 'listed;', len(bad), 'without a reason'); print('\n'.join(b[:260] for b in bad)); print('\n'.join(l[:200] for l in o.splitlines() if l.startswith('note') and 'edited' not in l[:12]))
if not bad: print('\n'.join(check().splitlines()[-3:]))
