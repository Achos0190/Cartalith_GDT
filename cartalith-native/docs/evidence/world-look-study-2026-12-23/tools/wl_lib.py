"""World-look study (2026-12-23): image statistics shared by the study's scripts. Reads pictures and raw grids; writes nothing."""
import numpy as np
from PIL import Image
from scipy import ndimage as ndi
Image.MAX_IMAGE_PIXELS = None

def load(path, width=None):
    """An sRGB picture as float RGB in 0..1, reduced to `width` pixels when given."""
    im = Image.open(path).convert('RGB')
    if width:
        im = im.resize((width, round(im.size[1] * width / im.size[0])), Image.LANCZOS)
    return np.asarray(im, dtype=np.float64) / 255.0

def lab(rgb):
    """CIELAB (D65) of sRGB in 0..1: L 0..100, a, b."""
    c = np.where(rgb <= 0.04045, rgb / 12.92, ((rgb + 0.055) / 1.055) ** 2.4)
    m = np.array([[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.0721750], [0.0193339, 0.1191920, 0.9503041]])
    xyz = c @ m.T / np.array([0.95047, 1.0, 1.08883])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)

def unlab(q):
    """sRGB 0..1 (clipped) of CIELAB."""
    fy = (q[..., 0] + 16) / 116
    f = np.stack([fy + q[..., 1] / 500, fy, fy - q[..., 2] / 200], -1)
    xyz = np.where(f ** 3 > 0.008856, f ** 3, (f - 16 / 116) / 7.787) * np.array([0.95047, 1.0, 1.08883])
    m = np.linalg.inv(np.array([[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.0721750], [0.0193339, 0.1191920, 0.9503041]]))
    c = np.clip(xyz @ m.T, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)

def lch(rgb):
    """Lightness, chroma, hue in degrees."""
    q = lab(np.asarray(rgb, dtype=np.float64))
    return q[..., 0], np.hypot(q[..., 1], q[..., 2]), np.degrees(np.arctan2(q[..., 2], q[..., 1])) % 360

def grid(path, gw=2048):
    """A raw float32 grid written by `wl_tiles.gd`."""
    return np.fromfile(path, dtype=np.float32).reshape(-1, gw)

def window(g, mid, ppc, view, order=1):
    """A grid resampled onto the picture of `view` (w, h) pixels around `mid` (cells) at `ppc` pixels a cell."""
    w, h = view
    xs = mid[0] + (np.arange(w) + 0.5 - w / 2) / ppc - 0.5
    ys = mid[1] + (np.arange(h) + 0.5 - h / 2) / ppc - 0.5
    yy, xx = np.meshgrid(ys, xs, indexing='ij')
    return ndi.map_coordinates(g, [yy, xx], order=order, mode='nearest')

def smooth(L, mask, s):
    """The Gaussian mean of `s` pixels over the masked pixels only."""
    m = mask.astype(float)
    return ndi.gaussian_filter(L * m, s) / np.maximum(ndi.gaussian_filter(m, s), 1e-6)

def band_rms(L, mask, bands=((2, 4), (4, 8), (8, 16), (16, 32), (32, 64))):
    """RMS of L inside each band of picture wavelengths (pixels), as differences of Gaussians over the masked pixels.
    A band a..b is the mean over sigma a/4 minus the mean over sigma b/4 (a labelled approximation of an octave band)."""
    out = []
    for a, b in bands:
        d = (smooth(L, mask, a / 4) if a > 2 else L) - smooth(L, mask, b / 4)
        inner = ndi.binary_erosion(mask, iterations=int(b / 2))
        out.append(float(np.sqrt(np.mean(d[inner] ** 2))) if inner.sum() > 200 else float('nan'))
    return out

def blocks(a, n=32, mask=None, fn=np.mean, need=0.9):
    """Per n x n block statistic over masked pixels; NaN where under `need` of the block is masked in."""
    h, w = a.shape[0] // n, a.shape[1] // n
    out = np.full((h, w), np.nan)
    for j in range(h):
        for i in range(w):
            s = (slice(j * n, j * n + n), slice(i * n, i * n + n))
            mk = np.ones((n, n), bool) if mask is None else mask[s]
            if mk.mean() >= need:
                out[j, i] = fn(a[s][mk])
    return out

def corr(x, y):
    """Pearson r over the finite pairs (NaN with under 8)."""
    k = np.isfinite(x) & np.isfinite(y)
    return float(np.corrcoef(x[k], y[k])[0, 1]) if k.sum() >= 8 and x[k].std() > 0 and y[k].std() > 0 else float('nan')
