# The 6T's 2026-12-14 shell defects, fixed off-device (2026-12-14)

Source: `cartalith-native/docs/evidence/device-6t-2026-12-14/README.md` (the 6T pass, build v.26.12.14-001) and the rows
in `OUTSTANDING_WORK.md`. Nothing here was installed on a device: every number is from the PC, windowed, through the real
shell in `tools/drive_vp_host.tscn`'s SubViewport (phone 1080 x 2340 at 2.8125 px/dp with `--force-touch`; tablet 1700 x 1000
at density 1.0 with `--force-touch`; desktop 1600 x 900), real input events, scratch APPDATA. **Every fix needs a glass
re-check on the 6T.** The driver is `cartalith-native/godot-project/tools/sixt3_drive.gd` (one `SIX_PHASE` per defect:
`v3d`, `detail`, `mapsheet`, `civil`, `planner1`, `light`); each phase was run on the tree at `1dc5d820` (before) and on the
changed tree (after). Frames are the PNGs in this folder.

| Defect | Before (tree at `1dc5d820`) | After |
|---|---|---|
| (1) 3D two-finger gestures | pinch 1.3: camera distance 536 126.7 -> 536 126.7 (ratio 1.0000); spread, pan down, pan up and sideways pan: no change (6 of 8 gesture checks red) | pinch 1.3 -> ratio 0.7692; the same event pushed twice in one frame applies once (0.8333); spread 0.8 -> 1.25; two-finger drag down +10 deg pitch, up -20 deg, sideways +10 deg yaw; two touching fingers still pinch (0.333); a platform pinch while two touches are held adds nothing |
| (2) 3D draws every frame while still | 3 s window, phone form: 1 145 renders, SubViewport mode `UPDATE_WHEN_VISIBLE` in every frame | 3 s window: 2 renders, `UPDATE_DISABLED` in 1 287 of 1 289 frames; a tilt, a LIGHT change and a pinch after the idle each change the picture (mean channel step 19.19, 5.58, 29.80), so the policy wakes on change |
| (3) 3D detail page header | header `3D DETAIL   HIGH` after picking Ultra and after picking Standard | `3D DETAIL   ULTRA`, `3D DETAIL   STANDARD`, `3D DETAIL   HIGH` |
| (4) MAP sheet, blank lower part | after a finger drag from peek: tool-options strip 848 px tall at full (401 px at half), MAP body ends at 1 271 (1 718 at half) against a sheet end of 2 119 | strip 0 px, body reaches the sheet's foot at half and full, 2D and 3D, tab tap and drag |
| (4) undo chip over the top bar | chip (42, 83)-(126, 126) inside the app bar (0, 73)-(1 080, 147) with the sheet full (`a1_map_before_drag.png`, the 6T's frame `g02_3d_enter.jpg`) | chip hidden when the gap cannot clear the bar; shown at half, where it fits (positive control) |
| (4) MAP tab switches domain to CARTO | MAP selects CARTOGRAPHY | **left as shipped**: `_ms2_probe` leg 11 asserts "MAP still selects CARTOGRAPHY", `_pick_phone_tab` calls it interim "until MS-3 builds the MAP sheet", `MOBILE_SHELL_PROPOSAL.md` never says MAP keeps the domain; owner question |
| (5) CIVIL Journeys pill | layout rects: 0 px overlap with any dock control; the pill ran edge to edge (0 px inset, 0 px gap to the scroller) | inset 10 dp each side, 4 dp above and below like the palette; with the dock scrolled the scroller starts below the pill (`b1_civil_after_scrolled.png`). The row the 6T saw cut ("Relationships") is a row scrolled up under the scroller's top edge, which touched the pill |
| (6) first planner open | cannot be reproduced on the PC: first `open_journey_planner()` 474 ms against 730 ms for later opens on the phone form (88 ms against 0 on the desktop window form); the first `jp_compute` after a generate 67 ms against 3 ms, of which 15.9 ms the wildlife cache (empty request: 15.9 ms cold, 1.0 ms warm) | first open of a world from the Story row shows the busy card at once on phone and tablet (card at once true, planner open at once false); later opens no card, planner open at once; desktop (a window) unchanged |
| (7) 3D LIGHT row | track 157 px = 56 dp wide; no Map sun | 532 px = 189 dp wide (Height the same); a "Map sun" button, greyed until an azimuth is stored; a real press on the track stores an azimuth, a press on Map sun forgets it and the slider returns to the map's sun (`c1_light_after.png`) |

## Timing and the idle measure

Draw calls per frame did not move (158 to 159 before and after: the monitor is frame-global, not per viewport), so the
evidence is the SubViewport's own update mode and the count of frames the view asked for. With vsync off and the frame cap
lifted, frames per second on this PC's GPU: phone form 369.6 (drawing every frame) against 429.5 shipped; desktop form 1 338
against 1 394. One render of the 3D SubViewport measures a median 2.41 ms on the phone form (0.53 ms on the desktop form) by
`RenderingServer.viewport_get_measured_render_time_*`; the view's cost per second goes from 890 to 1.6 ms/s (phone) and
713 to 0.4 ms/s (desktop). A handset's figure is the glass re-check's to give.

## Found on the way, not fixed here

- At some wide oblique poses the quadtree never settles (distance about 143 km at pitch 45 and yaw 10 on a 400 km world:
  `tiles_uploaded` passed 10 000 and 24 000 in 150 s). It predates this change (the pose came from my gesture checks, which now
  restore a settled pose first). The idle policy correctly keeps drawing while it thrashes.
- `jp_compute` cannot be called on a worker: the call panics in `godot-ffi` ("attempted to access binding from different thread
  than main thread; this is UB"). I tried it as the cure for (6) and reverted it. A cure that removes the stall needs a
  pure-Rust `WorldGen` method that builds the planner's inputs on the worker (`cartalith-godot`); not done here.
- `_view3d_light_probe`, `_view3d_quadtree_probe` and `_view3d_terrain_probe` write shader parameters or the camera behind the
  view's back and read the frame; with render-on-change the light probe's `relight_k` sweep read the same stale frame for every
  value (1.95 for all eight). They set `render_always` now.

## Tablet and desktop forms

`v3d` on the tablet form (1700 x 1000, touch): before, 12 of 15 checks red (no gesture does anything, the view draws every
frame); after, 0 red: the same ratios and angles as the phone (0.7692, 0.8333, 1.25, +10, -20, +10 deg, 0.333), 2 renders in a 3 s
still window against 4 025 drawing every frame (0.52 ms per render), and a 0.3 degree nudge after the idle asks for 9 renders in 0.3 s.
The desktop form passes the same phase (2 renders in 3 s against 4 015). The first tablet run was red for a reason in the drive, not
the view: the welcome's "Open project" dialog stays open (exclusive, window-sized) under the generated world on that form and takes
every click, so the drive closes it as set-up. The phone-only phases (`detail`, `mapsheet`, `civil`, `light`) change nothing off the
phone: the edited functions are the phone sheet's (`_set_phone_detent` reaches `_refresh_phone_sheet_body`, which only acts on the
phone tab state; `_phone_undo_fits`, `_ensure_dom_rows`, the phone MAP body), and `planner1` passes on all three forms (no card on
the desktop's window form).

## Mutants (one literal replacement each, restored in a `finally`; killed = the named phase turns red)

| Mutant | Phase | Result |
|---|---|---|
| gesture zoom arm emptied (`_vcam.zoom(mg.factor)` -> `pass`) | v3d phone | killed (5 red) |
| pan's vertical sign flipped | v3d phone | killed (3) |
| repeat guard removed from the pinch arm | v3d phone | killed (2) |
| the `_touches.size() < 2` test removed (platform pinch while touching) | v3d phone | killed (2) |
| render policy never sleeps (`_render_mode(false)` -> `true`) | v3d phone | killed (4) |
| hold of 100 000 frames | v3d phone | killed (4) |
| light and relit state dropped from the render signature | v3d phone | killed (2) |
| camera transform dropped from the render signature | v3d phone | **survived: equivalent**. The quadtree's own `moved` flag (`View3DQuadtree.update`) already keeps the view drawing while the camera moves, so the camera term is a second guard, and the Basic tier, which has no quadtree, is not driven here |
| `render_always` default true | v3d phone | not a mutant of the shipped path (the drive sets the seam itself) |
| `_retitle_after_pick` removed | detail phone | killed (3) |
| `_refresh_phone_sheet_body()` removed from `_set_phone_detent` | mapsheet phone | killed (11) |
| `_phone_undo_fits()` removed from the chip's visibility | mapsheet phone | killed (4) |
| `PHONE_3D_TRACK_STRETCH` 4.0 -> 0.01 | light phone | killed (3) |
| Map sun button hidden | light phone | killed (5) |
| Journeys door's side margins 0 | civil phone | killed (2) |
| Journeys door's bottom margin 0 | civil phone | killed (2) |
| first-open busy card disabled | planner1 phone | killed (2) |

## Existing probes (windowed on the PC, changed tree against the tree at `1dc5d820`)

Green on the changed tree: `_ms3b_probe` (28 checks), `_ms2_probe` (52), `_p3dheight_probe` (25), `_phoneundo_probe` (5),
`_view3d_quadtree_probe` (31). Red on both trees with the same failures, so not from this change: `_detent_probe` (`hSheetClose`
exists in the header; S-FULL), `_quickbar_phone_probe` (14 of 83), `_view3d_probe` (F: every unavailable 3D row carries a reason),
`_view3d_terrain_probe` (D: control without the clamp). `_view3d_light_probe`: 62 checks pass and none fail on the changed tree,
then it is killed at the harness's 1 500 s limit in section L, and it is killed at the same limit on the unchanged tree, so
its length is not from this change either; the `relight_k` sweep reads eight different frames now (mean |dL*| 5.38 at relight_k 1.00 down to 1.97 at 0.45)
where, before `render_always` was set in it, all eight read the same stale frame. `python -I cartalith-native/tools/par_test.py`
(Rust only, no Rust change here): see STATUS for the run after the final rebase.

