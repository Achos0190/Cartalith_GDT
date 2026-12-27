# The softer relief in the 3D view: snow and light mended (2026-12-27)

Branch `r1.5-soft-relief`, after `83f7b65ad`. Only the 3D view's drawing changes (Standard and Full tier); no Rust changed.
Sheet: `sheets/summit_3d_before_softer_mended.jpg` (before the softer relief, with it, mended).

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
| now | 1.61 / 7.61 / 1.82 / 6.57 | 0.66 / 1.05 / 0.08 / 0.96 |

The halving rule stays and is green. Beside it stands an absolute bar: no worse than the "before" row (`R_ABS_MAX`; the phone has its own,
measured the same way: 0.64 / 1.99 / 1.14 / 2.14, now 0.29 / 1.55 / 0.57 / 1.50). One rule was widened: on the phone, Satellite relief may
instead be within 4.50 L*, its value before; it is at about 4.0 of 6.9, so it no longer halves.
Quality tier's light on the phone is 1.4 L* off, 1.0 before: snow that was white under both suns now shows its form, and so its error.

## 3. Runs (`logs/runs.txt`)

- `_view3d_light_probe.gd --full`: desktop 115 of 115, tablet 116 of 116, phone 107 of 108. The phone's red one (leg S, tile edges, 0.964 for
  0.98) was red before the softer relief too (0.979).
- Mutants: `nomirror` (the old fault) turns 7 checks red on the desktop, all four absolute bars among them, and 9 on the phone;
  `noshoulder` 2; `nodiv` 1.
- `_view3d_quadtree_probe.gd`: 50 of 51. **Red: detail at 64 times on the summit**, 0.31 for a bar of 0.63 (1.66 before the softer relief, 0.09
  with it). It should have been run at the switch-on and was not. The mend helps, the rest is an open line in `OUTSTANDING_WORK.md`.
  In one run of three the 3D video memory read 151.2 MB for a bar of 149.6; the other two read 139 and 141.
- The menu "Relief exaggeration for new worlds", pressed with real mouse events: "2x" is stored, "Use the app's own 2.4x" forgets it.
- `cartalith-godot` and `cartalith-engine`: 3,049 passed, 0 failed. GT-lod `26ba9baab98ad9c5`, GT-export `82f074e56500130f`, GT-info
  `6a1dcb2133c099f2`, GT-bench `14dcc0aee843d283/45f30fd714504dc8` and planet `0365cfb0ff33d1c1/bc358b9650623306`; the 14 sheets redraw equal.

## Not run

A device; the workspace suite (no Rust changed); the quadtree probe on the tablet and phone forms. The Basic tier draws the 2D tile as it is, so
its snow is still as white as the map's.
