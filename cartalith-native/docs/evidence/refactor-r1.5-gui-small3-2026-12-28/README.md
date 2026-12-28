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
