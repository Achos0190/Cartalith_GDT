"""C-4's sheets for the owner: before and after side by side, whole, 4 and 16 times closer, and the rock beside: C-10's `sheet.py` with other words.
sheet.py <frames dir> <out dir> <tag=title> ..."""
import os
f = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'refactor-r1.5-c10-2026-12-23', 'tools', 'sheet.py')
t = open(f, encoding='utf-8').read()
def sub(a, b):
    global t; assert t.count(a) == 1, (t.count(a), a); t = t.replace(a, b)
sub("'The rock of the world: before, granite almost everywhere; after, the beds', 'column'", "'The rock at the surface. Where hills wore through a bed, the next one shows', 'before'")
sub("'After: the continents wear their sediments, and the towns read the rock'", "'After: hills outside the mountain belts wear by their rock'")
exec(compile(t, f, 'exec'))
