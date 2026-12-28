"""The pixels of Satellite relief that the acid rule's mend changes on old projects: how many, their colour before and after, and how many change by any other colour pair. acid_px.py <out dir> <names...>"""
import sys
R = sys.argv[1]
for n in sys.argv[2:]:
    p, q = (open(f'{R}/{n}.{s}.34.raw', 'rb').read() for s in ('prev', 'mend')); d = [k for k in range(0, len(p), 4) if p[k:k+4] != q[k:k+4]]
    f = lambda b, k: tuple(b[k:k+3])
    acid = [k for k in d if p[k+1] - q[k+1] > 0 and p[k+1] >= p[k+2] - 5]; big = max(max(abs(a-b) for a, b in zip(f(p, k), f(q, k))) for k in d)
    mean = lambda b: tuple(round(sum(b[k+c] for k in d) / len(d)) for c in range(3))
    odd = [(f(p, k), f(q, k)) for k in d if k not in set(acid)][:3]
    print(f'{n}: {len(d)} px of {len(p)//4}; mean before {mean(p)}, after {mean(q)}; from green to water {len(acid)}; largest step {big}; others {odd}')
