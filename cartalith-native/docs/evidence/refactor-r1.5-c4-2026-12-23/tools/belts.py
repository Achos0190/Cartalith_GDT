"""The belt study's bars with C-4 off and on: C-10's `belts.py` with other arms (the cover on in both).  Use as there; never writes into an evidence folder but its own."""
import os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); f = os.path.join(HERE, '..', '..', 'refactor-r1.5-c10-2026-12-23', 'tools', 'belts.py')
t = open(f, encoding='utf-8').read(); a = "OFF, ON = 'c0+sh+rk', 'c0+sh+rk+cv'"; assert t.count(a) == 1
t = t.replace(a, "OFF, ON = 'c0+sh+rk+cv', 'c0+sh+rk+cv+rr'")
__file__ = os.path.abspath(f)
exec(compile(t, f, 'exec'))
