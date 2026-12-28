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

# Follow-up, gui-small5: each domain keeps its own dock scroll (2026-12-28)

Branch `r1.5-gui-small5`, cut from `a27f910a5`; GDScript only. It closes the scroll row filed above.

One ScrollContainer a dock serves WORLD, CIVIL and CARTO. `dcc_shell.gd` now keeps an offset per class, domain and side
(`_domain_scroll`): `_select_domain` puts the old domain's away and `_show_domain_scrolls` writes the new one's two
frames later. A domain not yet visited starts at the top. `forget_domain_scrolls` empties the memory for another world
(New World, an import, a region resample, an opened or a closed project); a regenerate of the same world, a new seed
included, keeps it. A class swap reads the same memory, so a domain changed on the phone does not put the desktop's
offset of another domain on it.

- **The right dock had the same fault** and has the same memory: scrolled down CARTO's Layers list, WORLD's and CIVIL's
  Inspect page opened scrolled to its end (146 px on the desktop, 645 on the tablet).
- **The write must not be in the frame of the change.** A first version also wrote at once; the scroller's range then
  stayed on the old content (CARTO could not be scrolled, CIVIL scrolled into blank). `_domscroll_probe` now compares
  each dock's range with its content after every step.

`_domscroll_probe.gd` (new), failures of checks, the old shell being `a27f910a5`'s:

| Form | Old shell | New |
|---|---|---|
| desktop 1600 x 700 | 26 of 41 | 0 of 41 |
| tablet 1280 x 800, touch | 26 of 41 | 0 of 41 |
| phone 1080 x 2340 at 2.8125 | 23 of 38 | 0 of 38 |

Mutants, desktop, exact literal, occurs once, restored:

| Mutant | Red |
|---|---|
| the call to `_show_domain_scrolls()` removed | 13 |
| `forget_domain_scrolls()` removed from `_begin_untitled_world` | 5 |
| the `_domain_scroll_due` answer removed from `_asked_scroll` | 2 |
| the write put back in the frame of the change | 2 |

Also run on the final code: `_ms1swap --leg carry` tablet 73 and desktop 50 checks, 0 failed; `_ms3` 42 of 42; `_ms3b`
28 of 28.

## The reds filed by gui-small4

Five of the six were faults of `_ap5_probe` and are mended; `_plateframe_probe`'s one is a real clip.

**AP-5 edge widths (tablet x16, x64, line art x64).** `_edge` measures along a horizontal row. A row that crosses
the sprite's rim at an angle reads the edge wider by 1 / cosine, and the walk's point sits at a different height on
its disc on each form: 40 degrees on the desktop (the frame's own rim slope reads the same), 55 on the tablet.
The probe now turns each row figure to the rim's normal, from the point's height on the disc (`_disc_at`). The
tablet's painted art is as sharp as the desktop's.

**AP-5 phone, painted x16 (3.37 px).** The walk's point is at the disc's side there (5 degrees), so this one is not
the angle. The art is magnified already at x16 (2.4 screen px a texel), and only x64 had the "2 texels" bar. Both
zooms have it now: 4.9 px.

**AP-5 phone, painted fit (0.68 % against 0.1 %).** The phone's fit magnifies the baked raster 2.94 times, so the
switch-off frame is that raster blurred. Wider edge bands do not remove the difference (0.10 % at a 12 px band),
nor does comparing at the raster's own size (0.22 %). Where the raster is magnified twice or more the check is now
placement only: every solid sprite pixel of either frame has sprite ink within one raster pixel (3 px) in the
other (0 without). **It no longer says anything about colour or edge shape on the phone**; the desktop and tablet
keep the 0.1 % bar.

**`_plateframe`, tablet: the first-row pin's head is cut.** The ink ends at the overlay's local y = 0. With the
overlay's clip off, or after one redraw, it reaches the head's top. `map_overlay.gd::_draw` lays the scissor, with
a top allowance that depends on the zoom (`_plate_scissor_rect`, `_pin_head_r`); a camera zoom does not run
`_draw` again, so after zooming out the pins are larger in local units than the allowance in force. The comment
there says a camera move need not lay it again, which is not so for the allowance. Not fixed here; the row is in
`OUTSTANDING_WORK.md`.

**Results and mutants.** `_ap5_probe` is 12 of 12 on desktop 1600 x 900, tablet 1280 x 800 (touch) and phone
1080 x 2340 (touch). On the tablet: painted 1.36 px at x16 and 3.07 at x64, line art 0.27 and 0.67. On the phone:
painted 3.37 and 12.97. Product mutants in a copy of `map_overlay.gd::_rebuild_feature_icons`, restored:

| Mutant | Red |
|---|---|
| every quad drawn again, half transparent, 1 local px to the left (tablet) | painted x16 11.54 px (bar 2.0), x64 44.89 (bar 5.1) |
| the same at 0.2 local px (phone) | painted x16 10.36 px (bar 4.9), x64 42.00 (bar 19.5) |
| the sprite layer shifted 6 local px (phone) | the placement check: 5660 sprite pixels without a partner |

The line art bars were not turned red by these mutants: what shows them is the figure before the angle correction
(1.18 px on the tablet). `_plateframe_probe` is unchanged.

# Second follow-up, gui-small6: a pin near the top edge keeps its head at every zoom (2026-12-28)

The scissor block of `map_overlay.gd::_draw` is now `_lay_plate_scissor()`, called from `_draw` and from
`view_changed` (custom rect and clip). The comment that said a camera move need not come there is replaced.

- **What else depends on that rect:** nothing. `_lay_plate_scissor` is the only reader of `_plate_scissor_rect`. `_into_plate`'s 3 px of halo room is
  screen-sized too, but it is worked out inside the layer draws, which rebuild on a zoom.
- **Feature icons:** their own item keeps its clip at the map's rect, which lies inside the plate scissor at every
  zoom, so the intersection is unchanged (`_packclip_probe`).
- **Zooming in**, the old pin layer stays on screen for the frames its rebuild takes, now under the new, smaller
  allowance; a first-row head can be cut for those frames. Not measured.

| `_zoomcost_probe` 1600 x 1000, vsync off | old | new |
|---|---|---|
| pan at x16, median frame (ms) | 2.50, 2.56, 2.63 | 2.59, 2.61 |
| zoom notch call, median (ms) | 0.86, 0.84, 0.85 | 0.86, 0.84 |

The call itself, timed 20 000 times in a copy of the plate probe: about 2 us.

`_plateframe_probe`: desktop 1600 x 900 (64 checks), tablet 1280 x 800 touch (63), phone 1080 x 2340 at 2.8125 (63),
0 failed. Mutant (the call removed from `view_changed`, tablet): the first-row pin check fails, 64 of 76 px of
ink. The timing lines must stay out of the graded run: they lay the scissor themselves, and the first pass, which
had them in, passed the mutant.

On the desktop, once each: `_zoomhud` 36 of 36 (headless), `_packclip` 33 of 33, `_viewkeep` 68 of 68.
