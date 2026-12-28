# R1.5, gui-small4: the Journeys door scrolls, pack symbols stop at the map's edge (2026-12-28)

Branch `r1.5-gui-small4`, cut from `db34aa796`. Two changes the owner approved on 2026-12-28. Windowed runs under the
shared lock with a scratch `APPDATA`, on a scratch copy of `godot-project`; "before" is `db34aa796`'s shell and library
with the new checks. All pixel claims are measured by the probes; no frame was opened.

## 1. The phone's CIVIL sheet

`dcc_shell.gd::_ensure_dom_rows` puts the Journeys door at the front of `left_dock_body`, so it is the first row inside
the dock's scroller. It stood above the scroller, fixed. The sheet's height did not change.

Measured at 1080 x 2340, density 2.8125 (`_ms3_probe`, `METRIC` lines):

| | before | after |
|---|---|---|
| CIVIL sheet / category scroller | 325 / 108 dp | 325 / 160 dp |
| CARTO sheet / scroller | 347 / 230 dp | 347 / 230 dp |
| WORLD sheet / scroller | 347 / 183 dp | 347 / 183 dp |

At density 2.625 the CIVIL scroller reads 171 dp.

- With the list at its top the door is whole in view, 4 dp under the list's top edge: nothing to scroll.
- **The scroll position is one for all domains**, as it was for the categories before. After scrolling a list and
  changing to CIVIL, it can open scrolled down and the door is then above the view; scrolling back up by the same amount
  shows it. Measured on a scratch run: after scrolling WORLD to its end, CIVIL opened at 1741 px (619 dp) down. Not
  changed.
- The door is 126 px high (45 dp), the category headers 115 px. A swipe starting on it scrolls and opens nothing; a tap
  opens STORY > Journeys.
- Desktop (1600 x 900) and tablet (1280 x 800): every visible control's rect in the CIVIL dock is identical before and
  after (69 and 70 rows), and there is no door.

`_ms3_probe`, phone: 4 red of 42 before (the 120 dp floor and three door checks), 42 of 42 after. `tools/sixt3_drive.gd`
phase (5) asserted the fixed door and was rewritten for the scrolling one.

## 2. Pack symbols at the map's edges

`map_overlay.gd::_rebuild_feature_icons` clips the feature layer's own canvas item to the map's rect
(`canvas_item_set_clip`, nested inside the plate scissor). Labels, pins and the frame are untouched.

On a Whole-world map nothing drew the part of a symbol past the date line on the other side, before this change either:
it only hung over the frame. The layer now draws a second quad one map width away. That needs the loaded world's wrap
flag, which no binding gave (`param_get("world")` follows the New World dialog's extent pick even when nothing is
generated), so `feature_icon_draw_list` now also returns `wrap_x` (one line, `lib.rs`).

`_packclip_probe.gd` (new): counts the pixels that change when only the symbol layer is hidden. Symbols are placed on
all four edges and two corners, at the fit, contained, x4 and x16 views; each contained and zoomed view has a control
with the clip switched off, which must draw outside.

| Form | Before | After |
|---|---|---|
| desktop 1600 x 900 | 17 red of 33 | 33 of 33 |
| tablet 1280 x 800, touch | 17 red of 33 | 33 of 33 |
| phone 1080 x 2340 at 2.8125 | 17 red of 33 | 33 of 33 |

Before, on the desktop: 991 px of the engine's own symbols over the frame at the north edge (20 of 236 placements cross
it, none another edge), up to 346 433 px of the placed ones at x16, and nothing on the other side of the date line.

**The exported picture did not have the overlap**, before or after: its overlay is drawn on a map-sized image and the
frame is written around it in Rust. 0 px of symbol on the 53 px margin in both runs. A Whole-world export now carries the
other side's part at both edges (it follows the screen's layer).

The baked path (`PACK_FEATURE_ICONS` off, and `export_image` without the overlay session) still stops at the raster and
does not wrap.

Not changed: the pack art of single placed icons (settlement, POI, sea-mark, custom: `_marker_art`), which are marks like
pins and may still reach onto the frame.

## Mutants

On the scratch copy, exact literal, occurs once, restored:

| Mutant | Probe | Red |
|---|---|---|
| `canvas_item_set_clip(_feature_item, true)` removed | `_packclip`, desktop | 15 of 33 |
| `if wraps and (` to `if false and (` (no second quad) | `_packclip`, desktop | 4 of 33 |
| `if wraps and (` to `if (` (a Region map wraps too) | `_packclip`, desktop | 2 of 33 |
| the door added to `_phone_dom_host` again | `_ms3`, phone 2.8125 | 4 of 42 |

## Also run, on the new code

| Probe | Forms | Result |
|---|---|---|
| `_ms3b` | phone 1080 x 2340 | 28 of 28 |
| `tools/sixt3_drive.gd`, civil phase | phone 1080 x 2340 at 2.8125 | 10 of 10 |
| `_phonescroll` | 393 x 852, touch | 181 of 181 (needs more than 420 s here) |
| `_guitext` | desktop, tablet, phone | 35 of 35 each |
| `_viewkeep` | desktop, tablet, phone | 68 of 68 each |
| `_plateframe` | desktop, phone | 0 failed |
| `_plateframe` | tablet 1280 x 800 | 1 red, identical on the old shell |
| `_ap5` | desktop | 12 of 12 |
| `_ap5` | tablet, phone | 3 and 2 reds, the same lines and values on the old shell |

The reds that were there before have rows in `OUTSTANDING_WORK.md`.

Rust: `cargo test -p cartalith-godot -p cartalith-llm` on the final tree, 2967 passed, 0 failed, 209 ignored. The full
workspace suite and `clippy` were not run: PARTIAL, not green.

## Left

- No device run.
- The `_packclip` mutants ran on the desktop form only, the `_ms3` mutant on the phone at 2.8125.
