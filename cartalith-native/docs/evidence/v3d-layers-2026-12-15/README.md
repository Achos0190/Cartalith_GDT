# 3D view: enough tile layers for a large view (2026-12-15)

Closes the `OUTSTANDING_WORK.md` row "`_view3d_quadtree_probe` at the tablet composition, what is left". Seed 483920, 512 x 384;
windowed runs on a scratch project copy with a scratch APPDATA, real touch and mouse events. The before and after figures and
the mutants M1 to M7 ran on Godot 4.7.1; after the move to 4.8 (Ruling KT) the rebased tree ran again on 4.8. No device was used.
`tools/` names this lane's scratch paths; `logs/` holds each run's result lines; `frames/` the frames opened.

Forms: desktop 1600 x 900; tablet 1700 x 1000 `--force-touch --density 1.0`; phone 432 x 936 `--force-touch`; landscape phone
1700 x 1000 `--force-touch`. **The row's "tablet" was the last one**: with no `--density` that window is the phone shell turned
sideways, whose 3D view spans the window under its sheet. The real tablet form has docks beside the map and a 996 x 755 view.

## (a) The app fault

A quadtree node splits only when all four children are resident, so a view needs 1 + 4 x (split nodes) layers. Top-down at
x4 / x16 / x64, Standard:

| Form | 3D view | Layers needed | Held before | B1 before | Held after | B1 after |
|---|---|---|---|---|---|---|
| landscape phone | 1684 x 1000 | 381 / 473 / 393 | 256 | 0.9785 / 0.4931 / 0.5322 | 512 | 1.0000 x3 |
| desktop | 950 x 734 | 161 / 185 / 181 | 256 | 1.0000 x3 | 256 | 1.0000 x3 |
| desktop, docks closed | 1560 x 734 | 265 | 256 | 0.9924 after a pan (mutant M2) | 512 | 1.0000 |
| tablet | 996 x 755 | 165 / 185 / 181 | 256 | 1.0000 x3 | 256 | 1.0000 x3 |
| phone | 432 x 936 | 101 / 97 / 129 | 256 | 1.0000 x3 | 256 | 1.0000 x3 |

(B1 is the share of pixels drawn at 2D's level, on the probe's new chrome-free crop; the row's 0.2476 and 0.2928 came from the
old crop. The x16 count varies a little with where the crop aims: 405 in the final runs. The desktop with its docks closed had
the fault too, unreported.)

**Not refining ground under opaque docks: tried, rejected.** Only 52 / 24 / 24 of the needed layers exist for ground wholly under
chrome, because a layer is shared by a whole tile and the docks cover few whole tiles. Needed would still be 329 / 449 / 369, over
256; the prototype at 256 layers reached B1 0.7511 / 0.0 / 0.4663 (`tools/cover_prototype.patch`).

**Built: a budget by view area.** `View3DGate.layers_for(key, view_px, full_stored)`: Standard off a phone takes Full's 512 layers
when 281 per million px (473 / 1.684) exceeds its 256, so above about 0.91 million px, and only where this device's own gate test
stored and read back 512 layers. `View3DGate.run` therefore also tests that memory when Full was too slow (`PROBE_VERSION` 2: the
3D test runs once more on first entry). `View3D._process_quad` rebinds when the view outgrows its layers, which reloads the tiles
once, and keeps them when it shrinks; `entered()` chooses again. Selection, eviction, tile contents and 2D are untouched.

**Cost: 137 MB of graphics memory**, only for those large views (same view size, 512 against 256 layers: 347.5 -> 210.4 MB).

**Android is unchanged:** its Standard row is 64 layers at any view size. Run on the PC with that row forced, even the small test
views (996 x 755 and 432 x 936) drew 0.74 and 0.61 of the pixels at 2D's level at x4 and **none at x16 and x64** (a level or more
coarser; `logs/d64_*.txt`). A device's full-resolution view needs more layers still. That is the standing memory bar, not this fault, and is the owner's call.

## (b), (c) The probe faults

`_view3d_probe_util.gd` is shared by the three probes: the largest rectangle free of chrome, a wait for 2D to stop rebuilding, a
wait for the coach mark to go.

- **B6 x16, x64** (quadtree): the aimed cell now sits in the middle of the chrome-free crop, in 2D and 3D alike. The 0.4 floor is
  unchanged; it was set at the desktop's ground scale (950 px over 512 cells), and F20 removes 3D's finest octaves, so the ratio
  falls as a form magnifies the ground more. B6 is now compared at that ground scale on every form. At each form's own scale x64
  reads 0.34 to 0.40 off the desktop.
- **`_view3d_probe` A, `_view3d_terrain_probe` H**: a coach mark in one of the two frames, or 2D's deep tiles still filling.
  They now wait for both. Still byte-identical, no tolerance added.
- **terrain G, B**: the finger and the detail crop were on the 3D card; both now use chrome-free ground.
- **New leg K** (quadtree): `layers_for` against literals, then the docks closed with real input (the phone's sheet dragged open and
  shut with its Close button, `Window` rows elsewhere): the whole view is at 2D's level after closing and after a pan, the layer
  count follows the view, re-entry gives the layers back, and the borrowed layers cost no more than 136 MB + 10 %.

None of the three reds was an app fault. **Found, not fixed:** quadtree F's memory check cannot fail (-15 to -56 MB on every form):
the arrays already stand in its "2D steady state". In `OUTSTANDING_WORK.md`.

## Results

| Probe | desktop | tablet | phone | landscape phone |
|---|---|---|---|---|
| `_view3d_quadtree_probe`, all legs, **Godot 4.8** | 47 checks, 0 red | 47 checks, 0 red | 46 checks, 0 red | 46 checks, 0 red |
| `_view3d_terrain_probe`, 4.8 | not run | 52 checks, 0 red | 47 checks, 0 red | not run |
| `_view3d_probe`, 4.8 | not run | 63 checks, 0 red | 66 checks, 0 red | not run |
| `_view3d_terrain_probe`, 4.7.1 | 51 checks, 0 red | 52 checks, 0 red | 47 checks, 0 red | 47 checks, 0 red |
| `_view3d_probe`, 4.7.1 | 61 checks, 0 red | 63 checks, 0 red | 66 checks, 0 red | 66 checks, 0 red |
| `_view3d_light_probe` (B7, not edited), 4.7.1 | 71 checks, 0 red | not run | 64 checks, 0 red | 64 checks, 0 red |

Mutants, each a literal change to one line of the scratch copy, restored after:

| Mutant | Change | Red |
|---|---|---|
| M1 | `layers_for` never grows | B1 x4: level index per pixel equals 2D's on >= 99.9 % away from rounding ti; B1 x16: level index per pixel equals 2D's on >= 99.9 % away from rounding t; B1 x64: level index per pixel equals 2D's on >= 99.9 % away from rounding t; K: layers for standard_desktop at 1.68 million px, 512 held: true; K: the whole view is at 2D's level after the docks close; K: the layers follow the view's size; K: the whole view is at 2D's level after a pan |
| M2 | no rebind when the view outgrows its layers | K: the layers follow the view's size; K: the whole view is at 2D's level after a pan |
| M3 | layers not chosen again on entry | K: re-entering 3D with the docks back gives their layers back |
| M4 | Full's layers not tested when Full is slow | K: with Full too slow the gate says Standard and has stored and read back F; K: the layers follow the view's size; K: the whole view is at 2D's level after a pan |
| M5 | leaving 3D does not refill 2D | A: 2D map byte-identical after a 3D round trip; H: leaving 3D gives back the 2D map byte-identical |
| M6 | one finger does not pan | G: one finger pans (the ground follows) |
| M7 | Basic two levels coarser | B: x4: the window is one level below 2D's, 4 tiles a side; B: x4: the drawn level carries more detail than two levels coarser; B: x16: the window is one level below 2D's, 4 tiles a side; B: x16: the drawn level carries more detail than two levels coarser; B: x64: the window is one level below 2D's, 4 tiles a side; B: x64: the drawn level carries more detail than two levels coarser |
| M9 | the second size is twice Full's (4.8) | K: layers for standard_desktop at 1.68 million px, 512 held: true; K: the layers follow the view's size; K: the 256 borrowed layers cost no more than §3.12's 136 MB + 10 % |
| M10 | top-down draws a coarse mip (4.8) | B6 x16: 3D detail >= 0.4 x 2D detail (F20 fade); B6 x64: 3D detail >= 0.4 x 2D detail (F20 fade) |

M8 (the drape's mip bias raised) survived: top-down samples mip 0 and never reads that bias. M10 replaces it.

## Frames

- `crops_2d_before_after_x4_x16_x64_land.jpg`: 2D, 3D before, 3D after, at x4, x16 and x64. At x16 and x64 before and after look
  nearly alike: the missing levels are finer than F20 leaves visible on this snowfield. 3D is much smoother than 2D there, as ruled.
- `levels_x16_before.png`, `levels_x16_after.png`: the level drawn per pixel (lighter is finer). Before, the finer level
  covers only the part the layers reached, cut at tile edges; after, everywhere 2D draws it (2D's own level varies by place, so
  its boundary curves).
- `docks_open_closed_phone_land_tablet.jpg`: docks open and closed; no coarse band where the dock was.
