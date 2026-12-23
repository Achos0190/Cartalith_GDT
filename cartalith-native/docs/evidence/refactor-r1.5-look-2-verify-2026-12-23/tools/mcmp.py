"""mcmp.py <mutant label>: hashes of the small spec's pictures: mutant against base and against new (the unmutated tip)."""
import re, sys
R = "C:/cw/lk2v/out/"
def H(path):
    d = {}
    for l in open(path, errors="replace"):
        m = re.match(r"H\|(raster|tiles)\|(\w+)\|(\S+)\|(\w+)", l)
        if m: d[(m[1], m[2])] = m[4]
    return d
mu = H(R + f"dlm_{sys.argv[1]}.log"); base = H(R + "dl_base.log"); new = H(R + "dl_new.log")
bad = 0
for k in sorted(mu):
    eqb, eqn = mu[k] == base[k], mu[k] == new[k]
    print(f"{k[0]:6} {k[1]:14} mutant==base {eqb!s:5} mutant==new {eqn!s:5}")
