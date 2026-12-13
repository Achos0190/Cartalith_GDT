"""Draw the port's rock column as maps (MOUNTAIN_BELT_REALISM_STUDY.md section 10): the column's top unit in one
colour per rock type, shaded by the finished relief, with plate boundaries (thin dark lines) and collision margins
(red), for one 800 km region and one 40 075 km world. A study figure; the colours are this study's, not the app's.

Usage: python -I rock_maps.py <out_png> <stem_region> <stem_world>   (MBS_FIELDS names the dump folder)
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # `-I` leaves the script's own folder off the path
import belt_lith as bl  # noqa: E402

# One colour per rock (§2.2's order); chosen to be told apart, ordered loosely crystalline -> volcanic -> sedimentary.
COL = np.array([[214, 120, 120], [150, 60, 90], [190, 140, 200], [70, 70, 70], [60, 90, 150], [140, 90, 60],
                [205, 170, 110], [110, 180, 210], [235, 210, 120], [130, 150, 100], [230, 230, 210], [0, 0, 0]], np.float64)
SEA = np.array([28, 48, 80], np.float64)


def panel(stem, width_px):
    h, meta = bl.dem.port(stem)
    top = bl.load(stem, "top.u8", np.uint8).astype(int)
    plate = bl.load(stem, "plate.u16", "<u2")
    res = meta["km"] / meta["gw"]
    gy, gx = np.gradient(np.where(h > 0, h, 0) / 1000.0, res)
    az, alt = np.radians(315), np.radians(40)
    sh = np.clip(np.sin(alt) + np.cos(alt) * (-gx * np.sin(az) + gy * np.cos(az)) / np.sqrt(1 + gx ** 2 + gy ** 2) * 3.0, 0.35, 1.2)
    rgb = COL[np.where(top < 11, top, 11)] * sh[..., None]
    rgb[h <= 0] = SEA
    b = np.zeros(plate.shape, bool)
    b[:, 1:] |= plate[:, 1:] != plate[:, :-1]
    b[1:, :] |= plate[1:, :] != plate[:-1, :]
    rgb[b] = [20, 20, 20]
    col = np.zeros(plate.shape, bool)
    for pl in meta["collision"]:
        for x, y in pl:
            col[y, x] = True
    col = ndi.binary_dilation(col, iterations=2)
    rgb[col] = [230, 30, 30]
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8))
    hh = int(round(width_px * img.height / img.width))
    return img.resize((width_px, hh), Image.LANCZOS), meta


def main():
    out, stems = sys.argv[1], sys.argv[2:4]
    w = 1000
    panels = [panel(s, w) for s in stems]
    legend_h = 70
    title_h = 26
    H = sum(p.height + title_h for p, _ in panels) + legend_h
    sheet = Image.new("RGB", (w, H), (245, 245, 240))
    d = ImageDraw.Draw(sheet)
    y = 0
    for (p, meta), s in zip(panels, stems):
        d.text((6, y + 6), f"{s}: column top unit; {meta['km']:.0f} km wide; red = collision margins, dark = plate boundaries", fill=(0, 0, 0))
        y += title_h
        sheet.paste(p, (0, y))
        y += p.height
    x0, y0 = 6, y + 8
    for i, name in enumerate(bl.ROCKS):
        cx = x0 + (i % 6) * 165
        cy = y0 + (i // 6) * 28
        d.rectangle([cx, cy, cx + 18, cy + 18], fill=tuple(int(v) for v in COL[i]))
        d.text((cx + 24, cy + 4), name, fill=(0, 0, 0))
    sheet.save(out)


if __name__ == "__main__":
    main()
