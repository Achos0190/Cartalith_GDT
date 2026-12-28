"""Volcanoes above the sea in three arms, from sea.rs' lines: today, the height limit, the limit and the sea floor.   islands.py <today dir> <limit dir> <limit and floor dir>"""
import glob, os, re, sys
def rd(d):
    R = {}
    for f in glob.glob(d + '/*.txt'):
        w = {'E': []}
        for l in open(f, encoding='utf-8', errors='replace'):
            l = l.strip(); i = l.find('W|')
            if i >= 0 and l[i:].count('|') > 6: w['W'] = l[i:]
            elif l[:2] == 'E|' and 'stamped t' in l:
                g = lambda k: float(re.search(r'\|' + k + r' (-?[\d.]+|NaN)', l).group(1))
                w['E'].append((l.split('|')[3], g('h'), g('top'), g('foot'), g('stands')))
        if 'W' in w: R[int(w['W'].split('|')[1])] = w
    return R
A = [rd(d) for d in sys.argv[1:]]; S = sorted(set.intersection(*(set(a) for a in A))); K = {'Cinder', 'Strato', 'Shield'}
num = lambda w, k: re.search(r'\|' + k + r' ([\d. -]+)', w['W'])
high = [s for s in S if float(num(A[0][s], 'sea').group(1)) > .6]; vol = [s for s in S if '|volcanic|' in A[0][s]['W']]
up = lambda w: sum(e[2] > 0 for e in w['E'] if e[0] in K)
print('world | above the sea, of all | sea level | land share | islands')
for s in S: print(s, '|', ' > '.join(str(up(a[s])) for a in A), 'of', sum(e[0] in K for e in A[0][s]['E']), '|', ' > '.join(num(a[s], 'sea').group(1).strip() for a in A), '|', ' > '.join(num(a[s], 'land').group(1).strip() for a in A), '|', ' > '.join(num(a[s], 'islands').group(1).strip() for a in A))
for n, g in (('all', S), ('volcanic', vol), ('sea level over 0.6', high)):
    print(f'{n}: {len(g)} worlds, volcanoes above the sea', ' > '.join(str(sum(up(a[s]) for s in g)) for a in A), 'of', sum(sum(e[0] in K for e in A[0][s]['E']) for s in g))
    for k in sorted(K): print('  ', k, ' > '.join(str(sum(sum(e[0] == k and e[2] > 0 for e in a[s]['E']) for s in g)) for a in A), 'of', sum(sum(e[0] == k for e in A[0][s]['E']) for s in g), ' tallest over the ground, km', ' > '.join(f"{max([e[4] for s in g for e in a[s]['E'] if e[0] == k], default=0) / 1000:.2f}" for a in A))
