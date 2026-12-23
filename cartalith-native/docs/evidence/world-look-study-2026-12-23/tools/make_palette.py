"""World-look study: the proposed Natural Vibrant ramps, made from the shipped ones by one shift per ramp in lightness, chroma and hue
(CIELAB), so every ramp keeps its own low-to-high progression.  make_palette.py [variant]  ->  proposed_palette[_variant].json
SHIFT: ramp -> (dL, chroma factor, dHue degrees, and optionally how far the outer stops stay from the middle one, 1 = as shipped). The reasons are in the README's colour table."""
import sys, json, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
from palette_table import NV
SHIFT = json.load(open(os.path.dirname(os.path.abspath(__file__)) + '/palette_shift' + (('_' + sys.argv[1]) if len(sys.argv) > 1 else '') + '.json'))
out = {}
for k, v in SHIFT.items():
    if k[0] == '_': continue
    dL, kC, dh = v[:3]; spread = v[3] if len(v) > 3 else 1.0
    q = W.lab(np.array(NV[k]) / 255.0); q = q[1] + (q - q[1]) * spread; L = q[:, 0] + dL; C = np.hypot(q[:, 1], q[:, 2]) * kC; h = np.arctan2(q[:, 2], q[:, 1]) + np.radians(dh)
    rgb = W.unlab(np.stack([L, C * np.cos(h), C * np.sin(h)], -1)); out[k] = [[int(round(v * 255)) for v in s] for s in rgb]
    L2, C2, H2 = W.lch(np.array(out[k]) / 255.0); L1, C1, H1 = W.lch(np.array(NV[k]) / 255.0)
    print(f'{k:16s} {NV[k][1]} {L1[1]:3.0f}/{C1[1]:2.0f}/{H1[1]:3.0f}  ->  {out[k][1]} {L2[1]:3.0f}/{C2[1]:2.0f}/{H2[1]:3.0f}')
json.dump(out, open(os.path.dirname(os.path.abspath(__file__)) + '/proposed_palette' + (('_' + sys.argv[1]) if len(sys.argv) > 1 else '') + '.json', 'w'))
