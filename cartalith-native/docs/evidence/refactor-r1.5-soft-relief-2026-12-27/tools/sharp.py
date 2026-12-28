"""Does the sheet tool sharpen? For each place: as the screen draws it (tiles scaled bilinearly, `fr_bil`), and as C-7's sheets did it (tiles by Lanczos, the frame then 950 -> 860 px by Lanczos, JPEG 88: `sheets.py`).
Local contrast (median spread of L in 8x8 blocks) and edges (95th percentile of the L step between neighbours), all pixels. sharp.py <bilinear dir> <lanczos dir>"""
import glob, io, os, sys
import numpy as np
from PIL import Image
def L(im):
    v = np.asarray(im.convert('RGB')).astype(float) / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4); Y = v @ [.2126, .7152, .0722]; return np.where(Y > .008856, 116 * np.cbrt(Y) - 16, 903.3 * Y)
def m(im):
    q = L(im); H, W = q.shape[0]//8*8, q.shape[1]//8*8; b = q[:H, :W].reshape(H//8, 8, W//8, 8).std((1, 3)); b = b[b > .3]
    return float(np.median(b)), float(np.percentile(np.abs(np.diff(q, axis=1)), 95))
T = []
for f in sorted(glob.glob(sys.argv[1] + '/*_today.png')):
    a = Image.open(f); b = Image.open(sys.argv[2] + '/' + os.path.basename(f)).convert('RGB'); c = b.resize((860, round(b.height * 860 / b.width)), Image.LANCZOS); o = io.BytesIO(); c.save(o, 'JPEG', quality=88); r = [*m(a), *m(b), *m(Image.open(o))]; T.append(r)
    print(os.path.basename(f)[:-10], 'screen %.2f/%.2f  lanczos tiles %.2f/%.2f  sheet %.2f/%.2f' % tuple(r))
t = np.mean(T, 0); print('mean: lanczos tiles x%.2f/x%.2f, whole sheet x%.2f/x%.2f of the screen' % (t[2]/t[0], t[3]/t[1], t[4]/t[0], t[5]/t[1]))
