# 3D close up without the added bumps, and a camera that keeps what it is asked (2026-12-27)

Branch `r1.5-soft-relief`, after the second check (`../refactor-r1.5-soft-relief-verify2-2026-12-27/`). Drawing and camera only: no world, no height, no
saved file and no 2D pixel moves. Windows desktop, windowed, scratch APPDATA; pictures were judged by script.

## 1. The added bumps are off again (Ruling LC item 66: "3D up close: No, turn them off")

A 3D tile's added fine relief fades from level 4 and is gone from level 7 (`lod_bridge::view3d_detail_scale`), as in `4b90dad85`. The half that
`b86d91941` kept, its constant and the furrows' own curve are removed.

**One line of `b86d91941` stays:** the limit of the bumps fades together with their strength. Measured on steep ground, what is left of the bumps:

| Tile level | 4 | 5 | 6 | 7 |
|---|---|---|---|---|
| strength and limit (now) | 100 % | 74 % | 26 % | 0 |
| strength alone (`4b90dad85`) | 100 % | 99.9 % | 95 % | 0 |

With the strength alone they would all vanish in one step from level 6 to 7. The snow tone's start in the 3D shader stays at 0.76 too, because the 2D
curve starts there as well.

## 2. What the detail checks ask now (`_view3d_quadtree_probe.gd`, leg B)

B6 at 64 times asked for 0.4 of the 2D picture's detail (0.63 on the summit). The 2D picture has the bumps and 3D must not, so only bringing them back
could pass it. It has to protect that 3D shows **the ground itself**. So the same view is drawn in 2D with the bumps and furrows taken out, on the
summit and on the steepest low slope, and the 3D frame (without its own snow tone, which leg N of the light probe holds) must:

- have at least 0.98 of that picture's detail (4, 16, 64 times; not the summit at 64 times, which is one white in both);
- have no block of 32 x 32 pixels in one colour where the 2D picture shows something;
- at 64 times, where no level it draws has bumps left, **be** that picture: mean 1.0 and p99 4.0 L* at most, B1's own bars.

| Desktop, 64 times | 3D | 2D without bumps | apart, mean / p99 L* | blank blocks |
|---|---|---|---|---|
| steepest low slope | 3.007 | 3.011 | 0.042 / 0.374 | 0 of 285 |
| highest summit (snow, one white) | 0.091 | 0.091 | 0.001 / 0.024 | 0 of 13 |

Tablet and phone: 3.277 of 3.284 and 3.193 of 3.199 on the slope, 0.057 and 0.049 L* apart. As drawn, with the 3D snow tone, the summit has 0.36 of detail
(desktop; 0.30 tablet and phone), for 0.82 with the half and 1.58 in 2D: that is what the owner's choice costs.

Faults that must turn it red, and do (slope, 64 times): every fourth deep tile painted flat, 10 blocks in one colour, 1.99 L* apart, detail 2.24; deep tiles
eight times too coarse, 2.93 L* apart, detail 1.42; the half bumps of before, 3.32 L* apart.

**Found on the way, not mended:** at 4 times a stretch of a thin stream near the highest summit is in the 2D map and not in 3D (126 pixels, the same ones with the library before this change; row in `OUTSTANDING_WORK.md`).

A trap for the next measurement: go back to 2D **before** changing a setting, then redraw. Tiles drawn in between have no local contrast, which read
as 1.1 L* of difference that was not there.

## 3. The camera

The second check's reading holds. Entering 3D stands the camera straight above its aim. The aim stood on the drawn valley floor, but the camera was
tested against the highest vertex nearby on three tile levels, thousands of metres higher; so it backed off three steps of 15 % (5 361 x 1.15^3 = 8 154 m) and
nothing ever took that back. Mended in `View3DCamera.clamp_to_ground` and `View3D._ground_at`:

- the camera is tested against the same drawn ground its aim stands on (the highest vertex only where nothing is drawn);
- pitch and distance forced by the ground are lent: the camera goes back to what was asked once the way is clear;
- it is raised no more than needed, where it used to jump by 2.5 degrees.

| | before | now |
|---|---|---|
| entering 3D at zoom 512 over the deepest valley, asked 5 361 m | 8 154 m | 5 361 m |
| jump to the closest distance there, pitch 8 / 35 | 90 / 90 degrees, 8 154 m | 8 / 35 degrees, 5 361 m |
| the same on the steepest ground, pitch 8 / 35 | 45.5 / 47.5 | 11.5 / 35 |
| largest step of the aim in 63 dollies | 42 m | 34 m |
| largest step of the aim in a jump | 156 m | 156 m |
| frames below the drawn ground | 0 | 0 |

The lowest frame of any jump is 372 m over the ground, for a moment while finer tiles arrive; the clamp's own limit is 469 m. The check's camera probes were run again (63 dollies, jumps,
orbits, edges, wheel, "show on map", 36 entries): `logs/camera.txt`. Two waits time out there, at the map's corner where nothing is drawn, as with every earlier camera.
New checks (leg D): the entry, the jump, a camera held by a slope rests, and it goes back when turned away.
Faults: the old camera, 8 154 m of 5 361 at the entry and 90 degrees of 5 at the last check (the jump check stays green on it, only the second check's own probe shows that
one); no way back, 23.4 degrees of 5; a way back that does not look, the held camera swings by 0.04 degrees; the aim on the bound, 1 070 m in one step (bar 40).

## 4. A saved look and the form in steep snow

`project_bridge.rs`, `steep_snow_keeps_its_form_as_a_look_or_a_project_saved_it`: a look file without the key loads 0, a project saved before takes its
look's 1.0, a value of the user's own comes back from both. Red with 1.0 as the default, and with the key left out of the file.

## 5. Runs (`logs/`)

- 3D, final library: quadtree probe desktop 72 of 72, tablet 71 (leg H, old, 759 pixels), phone 71 (leg K, old). Light probe `--full` desktop 115, tablet 116, phone 108, all green;
  near white on the summit at 64 times 0.0 % (2.9 % with the half). Basic tier `_view3d_terrain_probe` 51 of 51: its two old red checks of leg D are green, because the bumps had
  raised the ground under that flight's aim.
- Frame times, desktop, static / orbiting / zooming, median: 3.4 / 5.9 / 5.5 ms (3.1 / 5.5 / 5.3 in the round before; one run each).
- Tests of `cartalith-godot` and `cartalith-engine`: 3 062 passed, and the 2 that hold line counts green after their pins were set; `std_maths_ban` green.
- Gates, none moved: GT-lod `10126c6758f89c33`, GT-export `82f074e56500130f`, GT-info `6a1dcb2133c099f2`, GT-bench `14dcc0aee843d283/45f30fd714504dc8`, planet
  `0365cfb0ff33d1c1/bc358b9650623306` (one process each).

**Not run:** the full suite (it runs at the merge), a device.
