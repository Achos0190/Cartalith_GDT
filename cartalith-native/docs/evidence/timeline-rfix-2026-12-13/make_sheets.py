"""Side-by-side sheets for the timeline findings R2-R11 and the Pad's two timeline findings (2026-12-13).

Each sheet is three panels at their own pixels, top-aligned: the mockup (the left column of the 2026-12-12 comparison's
sheet for the same surface and form, which is the mockup's own drawing), the app BEFORE (main at the base commit) and the
app AFTER (this change), each cropped from the drive's full-size root-viewport frame (`DriveCtx.shot`) around the rect the
drive logged for that capture (`RECT <what> x y w h`), grown by a margin. Nothing is scaled.

  python -I make_sheets.py SHOTS_DIR LOGS_DIR COMPARE_SHEETS_DIR OUT_DIR
"""
import pathlib, re, sys
from PIL import Image, ImageDraw, ImageFont

FORMS = {"desktop": "desktop", "tablet": "tablet", "phone": "phone_393"}
# sheet name -> (capture label in the drive, the 2026-12-12 sheet whose left column is the mockup's drawing)
SHEETS = {
    "L0": ("L0", "L0"),
    "L1": ("L1", "L1"),
    "filters": ("L1_filter", "filters"),
    "L2": ("L2", "L2"),
    "L3": ("L3", "L3"),
    "prompt": ("prompt", "prompt"),
    "prompt_open": ("prompt_open", "prompt_open"),
    "prompt_more": ("prompt_more", "prompt_open"),
    "prompt_imported": ("prompt_imported", "prompt_imported"),
    "prompt_reopened": ("prompt_reopened", "prompt_open"),
}
MOCK_W = 1040  # the comparison sheets put the mockup in their left 1040 px (the app starts at about x 1045)


def rects(log):
    out = {}
    for line in pathlib.Path(log).read_text(encoding="utf-8", errors="replace").splitlines():
        m = re.match(r"RECT (\S+) (-?\d+) (-?\d+) (\d+) (\d+) of", line)
        if m:
            out[m.group(1)] = tuple(int(v) for v in m.groups()[1:])
    return out


def crop(png, r, top=44, pad=16, bottom=16):
    im = Image.open(png).convert("RGB")
    if r is None:
        return im
    x, y, w, h = r
    return im.crop((max(0, x - pad), max(0, y - top), min(im.width, x + w + pad), min(im.height, y + h + bottom)))


def main():
    shots, logs, compare, out = (pathlib.Path(a) for a in sys.argv[1:5])
    out.mkdir(parents=True, exist_ok=True)
    font = ImageFont.load_default(size=22)
    made = []
    for name, (cap, mock) in SHEETS.items():
        for form, logform in FORMS.items():
            panels = []
            mp = compare / f"{mock}_{form}.png"
            panels.append(("MOCKUP (timeline_designs.html, option C)", Image.open(mp).convert("RGB").crop((0, 0, MOCK_W, Image.open(mp).height)) if mp.exists() else None))
            for mode in ("before", "after"):
                png = shots / mode / f"tlr_{mode}_{cap}_{form}.png"
                log = logs / f"{mode}_tlr_{logform}.log"
                r = rects(log).get(cap) if log.exists() else None
                # L2's rect is the table: grow it upward to take in the search row and the pills (R3) above it
                top = 110 if cap == "L2" else 44
                # L3's rect is the vault window's page: grow it downward to take in the window's Close (R6)
                bottom = 70 if cap == "L3" else 16
                panels.append((f"{mode.upper()} ({'main' if mode == 'before' else 'this change'})", crop(png, r, top, 16, bottom) if png.exists() else None))
            if all(p is None for _, p in panels[1:]):
                continue
            w = sum((p.width if p else 400) for _, p in panels) + 20 * (len(panels) + 1)
            h = max((p.height if p else 100) for _, p in panels) + 60
            sheet = Image.new("RGB", (w, h), (14, 15, 17))
            d = ImageDraw.Draw(sheet)
            x = 20
            for title, p in panels:
                d.text((x, 14), title, fill=(224, 163, 74), font=font)
                if p is None:
                    d.text((x, 60), "(no frame: not drawn on this form)", fill=(150, 150, 150), font=font)
                    x += 400 + 20
                else:
                    sheet.paste(p, (x, 50))
                    x += p.width + 20
            f = out / f"{name}_{form}.png"
            sheet.save(f)
            made.append(f.name)
    print("\n".join(made))


if __name__ == "__main__":
    main()
