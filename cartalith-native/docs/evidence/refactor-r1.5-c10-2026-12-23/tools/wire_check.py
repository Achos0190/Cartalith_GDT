"""The checker's reader (`refactor-r1.5-c10-verify-2026-12-23/tools/wire.py`, `v_c10.rs`, both as they are) on the code after his faults 1 and 3 were mended: his script is run with the
two lines it looks for given in their new form, and without his own repair of fault 1, which is in the code now.  wire_check.py <workspace> <exe out>"""
import os, sys
V = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../refactor-r1.5-c10-verify-2026-12-23/tools/wire.py')).replace('\\', '/')
s = open(V, encoding='utf-8').read(); old = 'frame.cell_km, (gw, gh, world), Some(zone));\\n'; new = 'lift_m: &env_m,\\n            });\\n'
assert s.count(old) == 2, s.count(old); s = s.replace(old, new)
s = '\n'.join(l for l in s.split('\n') if not l.startswith("sub(GEO, 'let deep"))
exec(compile(s, V, 'exec'), {'__name__': '__main__', '__file__': V})
