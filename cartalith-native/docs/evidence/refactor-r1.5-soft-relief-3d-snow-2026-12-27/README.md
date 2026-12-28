# The softer relief in the 3D view: snow, light and fine relief mended (2026-12-27)

Branch `r1.5-soft-relief`, after `83f7b65ad`. Only the 3D view's drawing changes (Standard and Full tier). Steep snow in 2D, the camera and leg S were mended later: `../refactor-r1.5-soft-relief-mend-2026-12-27/`.
Two rounds: sections 1 and 2 are `dd5062c32`, section 3 came after it. Sheet: `sheets/summit_3d_four_steps.jpg` (before the softer relief,
with it, snow mended, fine relief mended). Where a figure of section 1 or 2 changed in the second round, section 3 says so.

## 1. Snow burnt out

**Cause.** The 2D tile multiplies snow (0.96 to 0.99 of white) by a light of up to 1.5 and clips at 255. Flat ground's light is 1.2, so
snow is pure white unless it is well in shadow. The earlier, too steep light put much of it in shadow; the softer one does not. The 3D view
draws the tile's own colour, so the clip is in the tile, not in the 3D light's division.

**Mend.** `view3d_quadtree.gdshader`, `snow_shoulder`: for land brighter than 0.84 of white the shader works out from the map sun's light
what the clip took, and rolls it off below white. Darker ground keeps its bytes (checked). Off when the hillshade layer is hidden or changed.

| Highest summit, near white | before the softer relief | with it | mended |
|---|---|---|---|
| Natural Vibrant, 4 / 16 / 64 times | 0.8 / 3.8 / 19.7 % | 1.3 / 9.2 / 57.8 % | 0.6 / 2.7 / 2.3 % |
| Satellite relief, 64 times | 8.5 % | 16.2 % | 1.0 % |

Three worlds, two looks, two places, three zooms (36 frames, `logs/three_worlds.txt`): none is whiter than before the softer relief.
Where the snow was burnt out it shows ten times the form (0.21 L* for 0.02 at 64 times).
**Cost:** bright snow that was not burnt out loses up to 6 % of its contrast, and 3D snow is a little darker than on the 2D map.
The whole summit frame's roughness is 0.44, against 1.51 before the softer relief: the softer light itself, as chosen.

## 2. The two red checks of the light probe

The earlier explanation ("the error to halve became smaller") was only half of it. Two faults:

1. **The probe.** Its truth is the map drawn again for the new sun, but it did not refresh the 2D picture, and the tiles measure their local
   contrast on that. So the truth had no local contrast and the relit view did. With the earlier relief both sides lacked it.
2. **The light.** The factor was applied through a conversion to linear and back that this renderer does not need, which raises it to the
   power 2.4. The fitted strength 0.4 made up for that (0.4 x 2.4 = 0.96). Now the light's own ratio is used, strength 1.

Mean L* error over all ground, desktop, at 4 / 16 / 64 times and 16 times from above (corrected truth):

| | light off | light on |
|---|---|---|
| before the softer relief | 3.69 / 18.71 / 6.70 / 16.23 | 1.00 / 1.73 / 0.62 / 1.74 |
| now (corrected after the check: with the second round of section 3) | 1.59 / 7.68 / 4.12 / 6.80 | 0.66 / 1.16 / 0.35 / 1.06 |

The halving rule stays and is green. Beside it stands an absolute bar: no worse than the "before" row (`R_ABS_MAX`; the phone has its own,
measured the same way: 0.64 / 1.99 / 1.14 / 2.14, now 0.29 / 1.58 / 0.77 / 1.50). One rule was widened: on the phone, Satellite relief may
instead be within 4.50 L*, its value before; it is at about 4.0 of 6.9, so it no longer halves.
Quality tier's light on the phone is 1.4 L* off, 1.0 before: snow that was white under both suns now shows its form, and so its error.

## 3. Fine relief close up (second round)

The probe's detail measure (mean brightness step between neighbouring pixels, highest summit from above, 64 times) fell from 1.66 to 0.09;
its bar is 0.4 of the 2D map's 1.58, so 0.63.

**Why**, one setting at a time (`logs/split.txt`; plain snow, the same place):

| before | hold only | middle band only | weaker light only | both lights | all (softer relief) |
|---|---|---|---|---|---|
| 1.85 | 1.94 | 0.47 | 1.31 | 0.18 | 0.18 |

- **The hold: nothing.** From level 7 the 3D view faded all added relief out (owner finding F20), so there was none to hold.
- **The light: all of it.** The middle band's right step takes three quarters, the weaker exaggeration most of the rest. The old, four times too
  steep light had drawn a structure out of ground that is smooth there.
- **The snow: half of what was left**, 0.18 for 0.36 with the snow tone mended.

**Undone the same day by the owner** (Ruling LC item 66, `../refactor-r1.5-soft-relief-bumps-off-2026-12-27/`); what follows is as it was.

**Mend.** From level 7 a 3D tile now keeps half of the added relief (`lod_bridge::VIEW3D_DETAIL_LEAST`), where it kept none. Bumps are the 2D
map's own at half the height, exactly (test `a_deep_3d_tile_carries_the_2d_bumps_at_half_height`), so none is cut flat that the 2D map does
not cut. Volcano furrows still fade out in full. Bumps facing the sun are the brightest snow, so the snow curve now starts at 0.76 of white
(0.84 before); with 0.84 the summit would be 13 % near white.

| Kept share | none | 0.25 | 0.4 | **0.5** | a quarter of the strength only |
|---|---|---|---|---|---|
| Detail, 64 times (old snow curve) | 0.31 | 0.45 | 0.61 | **0.75** | 0.97 |
| Ground roughness, level 7, m | 4.69 | 4.94 | not read | **5.60** | 7.08 (all of it: 7.70) |

**Result.** Detail at 4 / 16 / 64 times: desktop 1.90 / 2.87 / **0.82**, at 64 times tablet 0.74, phone 0.77.
- No maze: over 36 frames (`logs/three_worlds.txt`, last column) every frame is smoother than before the softer relief (summit at 64 times 0.73
  for 1.51, Satellite 1.91 for 2.35). Pixels far darker than their surroundings, Satellite summit at 64 times: 0.2 %, as in D (1.1 % before).
- No frame is whiter than before the softer relief: summit 0.2 / 0.6 / 2.9 %, Satellite at 64 times 1.5 %.
- Light on, L* off at 4 / 16 / 64 times and from above: desktop 0.66 / 1.16 / 0.35 / 1.06, phone 0.29 / 1.58 / 0.77 / 1.50, all inside the bars.
- No holes between levels, skirts at most 0.001 % of pixels on the phone and none on the desktop.
- Camera from 4 to 64 times, two places, two angles (`logs/camera_move.txt`): the picture changes less from frame to frame than before (5.9 to 6.7
  for 8.7 to 10.6). **One jump stayed, and it was the camera's, in every build** (268 m before the softer relief, 455 m with it; mended since, `../refactor-r1.5-soft-relief-mend-2026-12-27/`): over the steep slope it dropped in one frame when the
  coarser ground below it leaves the count (`View3DQuadtree.surface_bound`, which sets the pivot's height). 1.6 times its neighbours' change now, 1.3 before,
  because the frames around it are calmer. Two smaller drops on the way do the same (1.26 and 1.12). 
  Apart from them no frame of that move passes 1.02; on the three other moves the most is 1.20 (1.18 before).
- Cost: at 4 times zoom the 3D snow is a little further from the 2D map (0.46 L* in the mean, 0.28 before), because of the snow curve.

## 4. Runs (`logs/runs.txt` first round, `logs/runs2.txt` second)

- `_view3d_quadtree_probe.gd`: desktop 51 of 51, tablet 50 of 51, phone 50 of 51.
- `_view3d_light_probe.gd --full`: desktop 115 of 115, tablet 116 of 116, phone 107 of 108.
- The phone's two red ones are the checks' own faults and were red before the softer relief or this round. **Leg S** (0.964 for 0.98; 0.979 before the softer relief): it
  compares the ground beside a tile edge with other ground further in, at two places. At the places with any slope (16 tried) the ratio runs from 0.95 to 1.04 on the
  phone and 0.92 to 1.05 on the PC, both sides of 1, so it reads the ground, not a flattening; with the edge rule taken out it falls at every one of them (`logs/leg_s.txt`).
  **Leg K** measures the cost of 256 extra tile layers, which the phone window never holds on this PC's screen.
- The tablet's red one (leg H: the 2D map after a visit to 3D differs in 759 pixels, two small spots) gives the same 759 on `dd5062c32`; that form had
  not been run before. Line in `OUTSTANDING_WORK.md`.
- Mutants: without `km.cap *= detail_scale` 2 tests red, `VIEW3D_DETAIL_LEAST` 0.0 2 tests red (and the probe's 64 times check, 0.31), furrows on the
  detail's share 1 test red. First round: `nomirror` 7 checks on the desktop and 9 on the phone, `noshoulder` 2, `nodiv` 1.
- The menu "Relief exaggeration for new worlds", pressed with real mouse events: "2x" is stored, "Use the app's own 2.4x" forgets it.
- 2D unchanged: GT-lod `26ba9baab98ad9c5`, GT-export `82f074e56500130f`, GT-info `6a1dcb2133c099f2`, GT-bench
  `14dcc0aee843d283/45f30fd714504dc8` and planet `0365cfb0ff33d1c1/bc358b9650623306`; the 14 sheets redraw equal.
- Workspace suite on the final commit: `logs/suite.txt`.

## Not run

A device. The Basic tier draws the 2D tile as it is, so its snow is still as white as the map's.
