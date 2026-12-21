"""Per-frame map-region statistics: mean, Laplacian energy (detail), and count of 8x8 blocks that are flat (blocky low-res tiles)."""
import sys, numpy as np
from PIL import Image
y0, y1, x0, x1 = [int(v) for v in sys.argv[1].split(",")]
for p in sys.argv[2:]:
    a = np.asarray(Image.open(p).convert("L")).astype(np.float32)[y0:y1, x0:x1]
    lap = np.abs(4*a[1:-1,1:-1]-a[:-2,1:-1]-a[2:,1:-1]-a[1:-1,:-2]-a[1:-1,2:])
    # within-2x2 constancy: fraction of 2x2 cells that are exactly flat (nearest-neighbour upscale signature)
    h, w = (a.shape[0]//2)*2, (a.shape[1]//2)*2
    q = a[:h,:w].reshape(h//2,2,w//2,2)
    flat = float(((q.max((1,3))-q.min((1,3)))==0).mean())
    print(f"{p[-60:]}: mean={a.mean():.2f} lap={lap.mean():.3f} flat2x2={flat:.3f}")
