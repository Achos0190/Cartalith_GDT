# R1.5, gui-small3: a change of drawing keeps the view (2026-12-28)

GDScript only. Branch `r1.5-gui-small3`, cut from `2a7e6b9ae`; no Rust had changed since the library was built at
`cc049c270`.

## The fault and its cause

Choosing a map style put the view back to the whole map (seen by the volcano lane, seed 71077345, desktop). Reproduced
with a real press on the style tile at 16 times the fit: z 14.907 at cell (76.48, 66.19) became z 0.932 at the centre.

`ViewportHost.refresh()` is the one repaint behind the style tiles and variant chips, the base look list, every look,
Painter and ramp control, undo and redo of a look, a saved look, colour paint and a recompute. It ended in
`_reset_view_2d()`, the framing meant for a new world.

## The fix, at that one call

`refresh()` frames only a world it has not framed (`EngineBridge.world_epoch`, which a generate, an open, an import and
a resampled region raise). Otherwise `_redraw_at_view()` drops the deep-zoom tiles and asks for them again at the view
as it stands. The other callers were not touched. An asset pack applied, a fjord carve and a centring of the landmasses
also keep the view now (same epoch; before, they framed too).

The 3D camera was never reset by these (`View3D.world_changed()` frames only when the map's extent differs). What was
lost in 3D was the hidden 2D view under it, which is now kept.

Comments that gave the camera reset as the reason for writing `map_view.texture` directly were reworded.

## Probe

`_viewkeep_probe.gd` (windowed, one run per form): zooms to 16 times off centre and walks the routes; after each, zoom
and the grid point at the view's centre must be unchanged, with a control that the route changed something. Then a style
in 3D, the zoomed picture against a forced rebuild of its tiles, and a new world, an opened project and a new map size,
which must frame. Before = `2a7e6b9ae`'s shell with the same probe (run before the tile check was added).

| Form | Before | After |
|---|---|---|
| desktop 1600 x 900 | 12 red of 58 | 62 of 62 |
| tablet 1280 x 800, touch | 12 red of 58 | 62 of 62 |
| phone 393 x 852, touch | 12 red of 58 | 62 of 62 |

Red before: the style tile, variant chip, base look list, a Painter slider, a ramp, a terrain layer's dot, a style
press, undo, redo, a saved look, a recompute repaint and the 2D view under 3D. The overlay layer switch and the light
and dark themes held before as well (they never repaint this way). On the phone, undo is the chip and redo the
Edit ▸ Redo row; on the others Ctrl+Z and Ctrl+Shift+Z. The first before-run of the phone, with keys, showed the phone
has no such accelerators; that was the probe's fault, not the app's.

Mutants on a scratch copy:

- `refresh()` never frames after the first world: new world, opened project and new map size red (desktop, 3).
- `_redraw_at_view()` keeps the old tiles: the zoomed picture differs from its rebuild in 0.898 of pixels (desktop) and
  0.170 (phone); unchanged code 0.000.

## Existing probes, desktop unless said

Green: `_lookstate`, `_presetgal`, `_themeflip --leg flip`, `_zoompivot`, `_repaintbracket`, `_paintwire`,
`_paintundo`, `_colourpaint`, `_volcanolook`, `_view3d_light`, `_view3d_quadtree`.

Red with the same lines on the old shell, so not from this change and not mended:

| Probe | Lines |
|---|---|
| `_zoomhud` (desktop, tablet) | "rest zoom is reset_view()'s cover, >= the fit rect". By reading, stale: with the plate frame the cover can be under 1 (Ruling LA (a), `_reset_view_2d`) |
| `_stylepresets` | "Cel deep-zoom tile shows 2..4 light levels (got 5)", not triaged |
| `_plateframe` | "a settlement stands at (8, 49)", not triaged |
| `_ap5` | two painted-pin bars, not triaged |

Not run: `_lookreset` (needs a project saved by an earlier build), `_view3d_terrain`, the `_layer*` probes (no scene
file), the other zoom probes (`_zoomcost`, `_zoomdetail`, `_zoomfan`, `_flowzoom`, `_lmzoom`), and the tablet and
phone forms of the existing probes other than `_zoomhud`.

Rust: the two crates whose tests read the shell's scripts (`cartalith-godot`, `cartalith-llm`), 2967 passed, 0 failed.
The rest of the workspace was not run (no Rust changed).

## Second pass (same day): centring, the four red probes, the two not run

GDScript only, on `f4a10280f`. The library is the one built after the last Rust commit (`8d19358da`). Two temporary
mutant builds were made and undone (below). Triangulation aside, no frame was judged by eye: pixel claims are scripts.

### Center landmasses frames the map again

It turns the map sideways, so the kept view showed other land. `app.gd::_do_center_landmasses` now calls
`viewport._reset_view_2d()` after a turn: the 2D fit, also while 3D shows; the 3D camera is left alone. An asset pack
apply and a fjord carve keep the view, as before.

`_viewkeep_probe.gd` answers the command's own question, in Whole-world mode (Region refuses it). Before: 2 red of 68
(desktop), both "frames the whole map". After: 68 of 68 on desktop, tablet and phone. Mutant `reset_view()` for
`_reset_view_2d()`: the 3D leg alone is red.

### The four red probes

| Probe | Verdict | Cause, and how it was shown | Mend | Mutant, red |
|---|---|---|---|---|
| `_zoomhud` | stale | `b211ff46f` (plate frame) lowered the rest zoom's floor from 1.0 to `ZOOM_MIN`; rest reads 0.9275 | the plate, as the camera places it, covers the view and is tight on one axis | floor back to 1.0 (tight); `maxf` to `minf` (covers) |
| `_stylepresets` | stale | `443bc3b4b` added `river_wet_bank`, a darker strip beside rivers. With the light flattened the Cel tile still had 2 levels, and the second was 1 px lines; they went with that setting at 0 | the grey image switches it off too | engine `TOON_BANDS` 4 to 8: 7 levels (scratch build) |
| `_plateframe` | stale | the town left (8, 49). With the 11 switches turned on since 2026-12-21 off it is back; alone among them `crater.own_age` (`805a023f6`) brings it back | the westernmost town, which must be inside the old frame's band (`plate_margin_cells`) | `_interior_rect` inset by 10 cells (the old frame): 7 red |
| `_ap5` x64 edge | stale | Ruling CS item 1 (`7025fdba1`): painted art is not sharpened. Red already when AP-5 landed (4.71 px) | x16 stays at 2 px; x64 is at most 2 texels of the art (5.52 px against 7.3) | painted path at mip 3: 11 and 46 px |
| `_ap5` fit diff | stale | of 1 388 big differences, 1 275 had sprite ink in both frames (the two filterings of the art's inner edge), none was a sprite on one side only except 22 on the map's top row. Shader unchanged since AP-5 | both-frames-ink pixels are not counted (0.208 to 0.026 %) | overlay quads 3 px aside: 0.117 % (the bar is 0.1) |

`_ap5` on the phone: x16 and x64 pass; **the fit diff is still red**, 0.86 % (2.42 % when AP-5 landed). No sprite is on
one side only. The phone's fit magnifies the baked raster 2.86 times, so the baked side is the blurred one. Not changed;
`OUTSTANDING_WORK.md` has the row.

### A real fault found through the mended `_plateframe`: pins without a body

Reaching its deep zoom again, the probe printed 24 "triangulation failed" errors from `shell/pin_marker.gd::draw`. The
teardrop's fill was triangulated in map coordinates, too small there for float32; the pictogram parts had been moved to
a unit frame for this on 2026-11-23 and the body had not. It now is.

- `_zoomfan_probe.gd` section 3 runs `draw` in a real draw pass and counts the engine's error: 26 of 400 pins before, 0
  after. Its control (map coordinates) fails.
- Framebuffer, old against new: identical at normal zoom; a tilted pin at zoom 400 painted 0 fill pixels before and 596
  after.
- This was the open row on `_existonly_probe`'s triangulation error: 24 lines on the old drawing (desktop), 0 now on
  desktop, tablet and phone, 17 of 17 checks on each.

### The two not run before

- `_lookreset` (desktop, headless by design): 1 red, stale: `0cac4b6cc` (Ruling IC item 6) opens an archive with no
  appearance file at `ramp_strength` 0.0. The check now expects exactly that; 31 of 31. Mutant (that pin removed,
  scratch build): red. The `--head` archive was **reconstructed**: `_biomesave_probe --capture` with this build, then
  `biome_cols` removed from `appearance.json`; it is not one an old binary wrote.
- `_view3d_terrain` (desktop): green, 51 of 51.

### Seen and not changed

- Pack feature sprites at the map's top edge draw over the plate frame; the baked path stops at the map. Row in
  `OUTSTANDING_WORK.md`.
- Cel / Toon keeps the wet bank beside rivers (its bundle does not set `river_wet_bank` 0).
