"""The app's frames judged by numbers, never by eye.  app_read.py <tag> [<other tag>]
Each frame: how many colours and how wide a spread the map part holds (a map that did not draw is one flat tone), and how far it is from the frame before it (a style that did not
apply is none). With a second tag, the same view of the same project from another library: the pixels that differ by more than 8 of 255 in any channel, and where they lie."""
import os, re, sys, numpy as np
from PIL import Image
S = ['Satellite relief', 'Default', 'Natural Vibrant', 'Antique', 'Ink', 'Atlas', 'Night', 'Nautical', 'Tanaka relief', '3D Natural Vibrant', '3D Satellite relief']; F = 'C:/cw/golive_run/frames/'
def read(tag):
    x, y, w, h = (float(v) for v in re.search(r'RECT \(([-\d.]+), ([-\d.]+)\) \(([-\d.]+), ([-\d.]+)\)', open(f'{F}{tag}/log.txt', encoding='utf-8').read()).groups())
    return {s: np.asarray(Image.open(f"{F}{tag}/{s.replace(' ', '_')}.png").convert('RGB')).astype(int)[int(y) + 8:int(y + h) - 8, int(x) + 8:int(x + w) - 8] for s in S if os.path.exists(f"{F}{tag}/{s.replace(' ', '_')}.png")}
a = read(sys.argv[1]); before = None; bad = 0
for s, m in a.items():
    c = len(np.unique(m.reshape(-1, 3) @ [65536, 256, 1])); far = 100.0 if before is None else (np.abs(m - before).max(2) > 8).mean() * 100; before = m
    ok = c > 2000 and m.std() > 12 and far > 5; bad += not ok
    print(f"{'ok  ' if ok else 'FAIL'} {s}: {m.shape[1]} x {m.shape[0]}, {c} colours, spread {m.std():.0f}, {far:.0f} % other than the frame before")
if len(sys.argv) > 2:
    for (s, m), n in zip(a.items(), read(sys.argv[2]).values()):
        d = np.abs(m - n).max(2) > 8; y, x = np.nonzero(d)
        print(f'{s}: {d.sum()} px ({d.mean() * 100:.2f} %) differ from {sys.argv[2]}' + (f', in x {x.min()}..{x.max()} y {y.min()}..{y.max()}, mean colour {m[d].mean(0).round().astype(int)} against {n[d].mean(0).round().astype(int)}' if d.any() else ''))
print('frames', 'FAIL' if bad else 'PASS')
