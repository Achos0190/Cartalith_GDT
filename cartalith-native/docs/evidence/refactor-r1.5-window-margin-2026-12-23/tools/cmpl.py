"""Neighbouring probes on the tree with the margin against the same probes as the shell-small lane kept them: which FAIL lines are new, figures left out."""
import re,glob,os
def fails(p):
    n=lambda l: re.sub(r'\([^)]*\)|[0-9a-f]{12,}|-?\d+(\.\d+)?','#',l).strip()
    return {n(l):l.strip() for l in open(p,encoding='utf-8',errors='replace') if 'FAIL' in l and 'RESULT' not in l and ' 0 FAIL' not in l}
for p in sorted(glob.glob('C:/cw/wm_lane/lane_new_*.log')):
    b='C:/cw/ssm_run/'+os.path.basename(p); a=fails(p)
    if not os.path.exists(b): print(os.path.basename(p),'no base',len(a)); continue
    q=fails(b); new=[v for k,v in a.items() if k not in q]
    print(os.path.basename(p),'red',len(a),'before',len(q),'NEW',len(new)); [print('    ',x[:260]) for x in new]
