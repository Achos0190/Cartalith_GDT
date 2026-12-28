"""Are the owner's sheets what their labels say? Each panel against the frames the checker drew again: the left one must be nearest `off`, the right one `on`.  sheets_v.py <frames> <sheets>"""
import glob, os, sys
import numpy as np
from PIL import Image
I, S = sys.argv[1] + '/', sys.argv[2] + '/'; W = 860; bad = 0
for p in sorted(glob.glob(S + '*_sat.jpg') + glob.glob(S + '*_nat.jpg')):
    tag, look = os.path.basename(p)[:-4].rsplit('_', 1); sh = Image.open(p).convert('RGB'); y = 76; out = []
    for k in range(9):
        f = [f'{I}{tag}_{look}_{k}_{a}.png' for a in ('off', 'on')]
        if not all(map(os.path.exists, f)): break
        q = [Image.open(x).convert('RGBA') for x in f]; box = q[0].getchannel('A').getbbox(); q = [x.crop(box).convert('RGB') for x in q]; h = round(q[0].height * W / q[0].width)
        q = [np.asarray(x.resize((W, h), Image.LANCZOS)).astype(float) for x in q]; pan = [np.asarray(sh.crop((c * (W + 10), y + 30, c * (W + 10) + W, y + 30 + h))).astype(float) for c in (0, 1)]
        same = np.abs(q[0] - q[1]).max(2) <= 12; d = [[np.abs(a - b)[~same].mean() if (~same).any() else 0 for b in q] for a in pan]; all_ = [np.abs(a - b).mean() for a, b in zip(pan, q)]
        ok = max(all_) < 6 and min(a.std() for a in pan) > 1 and (same.all() or (d[0][0] < d[0][1] and d[1][1] < d[1][0])); bad += not ok
        out.append(f'{k}: left {all_[0]:.1f} from off, right {all_[1]:.1f} from on' + ('; the two frames are alike' if same.all() else f'; where they differ ({(~same).sum()} px) left {d[0][0]:.0f} from off {d[0][1]:.0f} from on, right {d[1][1]:.0f} from on {d[1][0]:.0f} from off') + f', spread {pan[0].std():.0f} {pan[1].std():.0f} {"ok" if ok else "BAD"}'); y += h + 32
    print(tag, look, 'height fits' if y == sh.height else f'HEIGHT {y} {sh.height}', '|', ' | '.join(out)); bad += y != sh.height
print('bad', bad)
