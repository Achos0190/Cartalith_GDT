# Scratch instrumentation (no print in the timed path): MapOverlay counts layer swaps by name in `zb_swaps`;
# the probe records, for each notch frame over the bar, the swaps that landed since the previous frame.
import sys
def sub(path, out, pairs):
    t = open(path, newline='', encoding='utf-8').read()
    for a, b in pairs:
        a = a.replace('\n', '\r\n'); b = b.replace('\n', '\r\n')
        assert t.count(a) == 1, a[:70]
        t = t.replace(a, b)
    open(out, 'w', newline='', encoding='utf-8').write(t)
W = '/c/cw/wt_zb/cartalith-native/godot-project/'.replace('/c/', 'C:/')
sub(W + 'map_overlay.gd', sys.argv[1], [
 ("\t\tvar old: int = L[\"front\"]\n\t\tL[\"front\"] = slot\n",
  "\t\tvar old: int = L[\"front\"]\n\t\tzb_swaps.append(name)\n\t\tL[\"front\"] = slot\n"),
 ("var _layers: Dictionary = {}\n", "var _layers: Dictionary = {}\nvar zb_swaps: Array = []\n"),
])
sub(W + '_zoomcost_probe.gd', sys.argv[2], [
 ("\t\tvar frames := PackedFloat64Array()\n\t\tvar procs := PackedFloat64Array()\n",
  "\t\tvar frames := PackedFloat64Array()\n\t\tvar procs := PackedFloat64Array()\n\t\tvar sw := []\n"),
 ("\t\t\tframes.append(fr[\"ms\"]); procs.append(fr[\"process_ms\"])\n",
  "\t\t\tframes.append(fr[\"ms\"]); procs.append(fr[\"process_ms\"])\n\t\t\tsw.append(_vh.overlay.zb_swaps.duplicate()); _vh.overlay.zb_swaps.clear()\n"),
 ("\"process_ms\": procs[j], \"zoom\": row[\"zoom\"]})",
  "\"process_ms\": procs[j], \"zoom\": row[\"zoom\"], \"swaps\": sw[j], \"swaps_prev\": sw[j - 1] if j > 0 else [], \"call_ms\": call_ms if j == 0 else 0.0})"),
])
