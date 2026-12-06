# Pilgrimage-site pin icon: options for the owner (Ruling IW Q9, 2026-12-06)

Ruling IW Q9: *pilgrimage-site icon options drawn in code for the owner to choose, the plain pin until then.*
`pilgrimage_site` has no file in either set and no `PinMarker.KIND_ICON` row, so the map draws the plain pin.
**Update 2026-12-06: the owner picked option A and it is installed** (`icons/pins/{glyph,painted}/pilgrimage_site.png`; frames in `../pilgrim-icon-installed-2026-12-06/`, where the pins are tilted 45 degrees by the Ruling FA fan, so the picture reads rotated). The text below is the original hand-off.

~~Nothing here is installed.~~ `icons/pins/` and `KIND_ICON` are unchanged; the owner picks first.

## The four options

| Option | Glyph set (flat, violet) | Painted set (dark disc, bronze frame) |
|---|---|---|
| **A, path to a hill shrine** | a road winding up a hill to a small gabled shrine with a lit door, a sparkle above | a dirt path up a green hill to a stone shrine with a lit doorway, a light above |
| **B, staff and gourd** | a pilgrim's staff with a knob and a water gourd hung on a cord | the same, wooden staff and a gourd, with a blue ribbon tied on (dropped in the glyph: at flat weight it read as an arm) |
| **C, walking pilgrim** | a hooded walker in a cloak, mid-stride, staff ahead, bundle on the back, a sparkle ahead | the same in a brown cloak on a dirt track |
| **D, converging paths** | three roads from the edge meeting at a waystone, a sparkle above it | three dirt roads across grass meeting at a stone waystone, a light above |

No option uses a real religion's emblem (no scallop shell, which is the Way of St James's, no cross, crescent, wheel,
star of David, torii or lotus). The light is the plain four-point sparkle the sets already use for the sacred kinds.

## Files

- `glyph_<A-D>_<name>.png` (110 x 128) and `painted_<A-D>_<name>.png` (107 x 128): each option, the sets' file contract
  (tip at the bottom-centre pixel, the set's own body, rim, alpha and disc).
- `sheet_128.png`: the options at source size, then the Sacred neighbours they must be told apart from (temple, shrine,
  tomb, monument, sacred_mountain), both sets.
- **`sheet_1x2x.png`: the contact sheet** at the map's pin heights, 1x (28 / 36 / 48 px) and 2x (56 / 72 / 96 px), options
  and neighbours, on lowland ground. 28 px is the smallest map pin: the icon is `(STEM_RATIO + 1) x` the head radius tall
  (`PinMarker.shape`), and the head is floored at `PIN_HEAD_MIN_PX` = 9 px per UI unit (`map_overlay.gd`), so 3.1 x 9.
- `terrain.png`: each option at 28 / 36 / 48 px on light (steppe, sand), mid (lowland) and dark (forest, dark theme)
  ground, both sets, the temple beside them as the reference.
- `measures.txt`: ink coverage inside the disc and the WCAG contrast of the mean pictogram colour against the disc.
- `pilgrim_icons.py`: the generator. It imports the sets' own generators
  (`design/pin-icons-2026-11-15/glyph-drawn/fable_glyphs.py`, `painted-drawn/painted_A.py`), as `notice.py` did, so only
  the picture is new. The glyph body is the per-pixel median of the installed Sacred & historic glyph pins (one violet rim
  since the recolour), with that recolour's violet `#844DD5` and disc tint. Run `python pilgrim_icons.py` here; it writes
  only into this folder.

## Readings (`measures.txt`)

- **Glyph:** the options' pictogram-on-disc contrast is 3.0 to 3.4:1, the neighbours' 3.0 to 3.3:1 (sacred_mountain 4.3:1,
  its white snow): the same violet on the same disc, so the same contrast, which is above the 3:1 floor for graphics. Ink
  coverage: A 48 %, B 24 %, C 33 %, D 29 %; the neighbours 28 to 37 %. **B is the lightest** (a thin staff) and A the
  heaviest (the hill fills the lower disc).
- **Painted:** coverage 38 to 56 % against the neighbours' 47 to 55 %. The crude mean-ink contrast reads 2.5 to 3.2:1 for
  the options against 4.0 to 5.7:1 for the neighbours, because the options carry more grass and dirt (darker materials)
  where the neighbours are pale stone buildings. On the terrain sheet all four still read at 28 px; if the owner picks a
  painted option, its main subject can be lightened before install.
- By eye at 28 px: A and D read as places (a hill shrine, a crossroads), C as a figure, B is the thinnest. D at 28 px is
  closest to the monument's upright silhouette; A is the most distinct from every neighbour.

## To install the pick (after the owner chooses)

Copy the chosen pair to `icons/pins/glyph/pilgrimage_site.png` and `icons/pins/painted/pilgrimage_site.png` (a set's own
file named like the kind wins in `PinMarker.icon_name_for`; no `KIND_ICON` row needed), add the kind to
`shell/pin_palette.gd`'s Sacred & historic row if the palette should offer it, note it in `icons/pins/README.md`, and run
`_pinicons_probe.gd`.
