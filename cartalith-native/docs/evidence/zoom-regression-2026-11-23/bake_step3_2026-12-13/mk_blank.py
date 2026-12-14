# Scratch ablation: the overlay draws nothing (every cached chunk, both per-move layers, every river chunk),
# the upper bound of what baking the vector layers could save. Exact literals, each asserted to occur once.
import sys
src, dst = sys.argv[1], sys.argv[2]
t = open(src, newline='', encoding='utf-8').read()
subs = [
 ("func _draw_chunk(item: _LayerItem) -> void:\n\tvar L: Dictionary = _layers[item.layer]\n",
  "func _draw_chunk(item: _LayerItem) -> void:\n\tvar L: Dictionary = _layers[item.layer]\n\tif true:\n\t\t_chunk_done(item.layer, item.slot, item.idx, 1.0)\n\t\treturn\n"),
 ("func _draw_dyn(item: _LayerItem) -> void:\n", "func _draw_dyn(item: _LayerItem) -> void:\n\treturn\n"),
 ("\tvar t0 := Time.get_ticks_usec()\n\t_draw_rivers_into(ci, key, slot, idx, int(L[\"count\"]))\n",
  "\tvar t0 := Time.get_ticks_usec()\n\tif false: _draw_rivers_into(ci, key, slot, idx, int(L[\"count\"]))\n"),
]
subs = [(a.replace('\n','\r\n'), b.replace('\n','\r\n')) for a, b in subs]
for a, b in subs:
    assert t.count(a) == 1, a[:60]
    t = t.replace(a, b)
open(dst, 'w', newline='', encoding='utf-8').write(t)
